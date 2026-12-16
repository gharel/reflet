//! Comptes oubliés (spec 014, ADR 0007) : existe-t-il un compte public à chaque pseudo du profil ?
//! Interfaces publiques et sans clé. Seule l'existence est gardée : le compte peut être celui d'un
//! homonyme.

use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::moi::Profil;
use crate::reseau::{Client, Reponse, SOURCE_COMPTES};
use crate::suivi::Suivi;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Compte {
    pub service: String,
    /// Pseudo ou adresse du profil.
    pub identifiant: String,
    pub adresse: String,
    pub vu_le: String,
    pub nouveau: bool,
}

struct Service {
    nom: &'static str,
    /// Adresse interrogée, où « {} » est le pseudo.
    question: &'static str,
    /// Adresse publique du profil.
    profil: &'static str,
    /// Vrai si la réponse 200 montre un compte.
    existe: fn(&Value) -> bool,
}

fn objet(v: &Value) -> bool {
    v.as_object().is_some_and(|o| !o.is_empty())
}
fn liste(v: &Value) -> bool {
    v.as_array().is_some_and(|l| !l.is_empty())
}
fn lichess(v: &Value) -> bool {
    objet(v) && v["disabled"] != Value::Bool(true)
}
fn wikipedia(v: &Value) -> bool {
    v["query"]["users"][0]["userid"].is_number()
}

const fn service(
    nom: &'static str,
    question: &'static str,
    profil: &'static str,
    existe: fn(&Value) -> bool,
) -> Service {
    Service { nom, question, profil, existe }
}

const BLUESKY: &str = "Bluesky";
const GRAVATAR: &str = "Gravatar";
const SERVICES: &[Service] = &[
    service("GitHub", "https://api.github.com/users/{}", "https://github.com/{}", objet),
    service("GitLab", "https://gitlab.com/api/v4/users?username={}", "https://gitlab.com/{}", liste),
    service("Codeberg", "https://codeberg.org/api/v1/users/{}", "https://codeberg.org/{}", objet),
    service("Docker Hub", "https://hub.docker.com/v2/users/{}/", "https://hub.docker.com/u/{}", objet),
    service(
        BLUESKY,
        "https://public.api.bsky.app/xrpc/app.bsky.actor.getProfile?actor={}.bsky.social",
        "https://bsky.app/profile/{}.bsky.social",
        objet,
    ),
    service("Mastodon", "https://mastodon.social/api/v1/accounts/lookup?acct={}", "https://mastodon.social/@{}", objet),
    service("Lichess", "https://lichess.org/api/user/{}", "https://lichess.org/@/{}", lichess),
    service("Chess.com", "https://api.chess.com/pub/player/{}", "https://www.chess.com/member/{}", objet),
    service("Scratch", "https://api.scratch.mit.edu/users/{}", "https://scratch.mit.edu/users/{}/", objet),
    service(
        "Wikipédia",
        "https://fr.wikipedia.org/w/api.php?action=query&list=users&ususers={}&format=json",
        "https://fr.wikipedia.org/wiki/Utilisateur:{}",
        wikipedia,
    ),
    service(
        "Hacker News",
        "https://hacker-news.firebaseio.com/v0/user/{}.json",
        "https://news.ycombinator.com/user?id={}",
        objet,
    ),
];

/// Un pseudo que ces services acceptent : lettres sans accent, chiffres, tiret, souligné.
fn pseudo_simple(p: &str) -> bool {
    (2..=39).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// `Some(vrai)` : compte trouvé ; `Some(faux)` : aucun ; `None` : pas de réponse utile.
fn verdict(s: &Service, r: &Reponse) -> Option<bool> {
    match r.statut {
        404 => Some(false),
        // Bluesky dit « Profile not found » avec un statut 400.
        400 if s.nom == BLUESKY => Some(false),
        200 => serde_json::from_str::<Value>(&r.corps).ok().map(|v| (s.existe)(&v)),
        _ => None,
    }
}

struct Demande {
    /// `None` : Gravatar, jugé sur le statut seul.
    service: Option<&'static Service>,
    question: String,
    compte: Compte,
}

fn demandes(p: &Profil) -> Vec<Demande> {
    let mut v = Vec::new();
    for pseudo in p.pseudos.iter().filter(|x| pseudo_simple(x)) {
        // Un nom Bluesky n'a pas de souligné.
        for s in SERVICES.iter().filter(|s| s.nom != BLUESKY || !pseudo.contains('_')) {
            v.push(Demande {
                service: Some(s),
                question: s.question.replace("{}", pseudo),
                compte: Compte {
                    service: s.nom.into(),
                    identifiant: pseudo.clone(),
                    adresse: s.profil.replace("{}", pseudo),
                    ..Default::default()
                },
            });
        }
    }
    for c in &p.courriels {
        let e = hex::encode(Sha256::digest(c.trim().to_lowercase().as_bytes()));
        v.push(Demande {
            service: None,
            question: format!("https://gravatar.com/avatar/{e}?d=404"),
            compte: Compte {
                service: GRAVATAR.into(),
                identifiant: c.clone(),
                adresse: format!("https://gravatar.com/{e}"),
                ..Default::default()
            },
        });
    }
    v
}

/// Cherche les comptes ; rend aussi les services qui n'ont pas répondu.
pub async fn chercher(client: &Client, p: &Profil, suivi: &Suivi) -> (Vec<Compte>, Vec<String>) {
    let demandes = demandes(p);
    let total = demandes.len();
    let mut flux = futures::stream::iter(demandes)
        .map(|d| async move {
            let r = client.get(SOURCE_COMPTES, &d.question, &[], &Default::default()).await.ok();
            let trouve = r.and_then(|r| match d.service {
                Some(s) => verdict(s, &r),
                None => matches!(r.statut, 200 | 404).then_some(r.statut == 200),
            });
            (trouve, d.compte)
        })
        .buffer_unordered(6);
    let (mut comptes, mut muets, mut fait) = (Vec::new(), Vec::<String>::new(), 0);
    loop {
        let suivant = tokio::select! {
            biased;
            () = suivi.arret.attendre() => {
                // Arrêt : tout service est tenu pour muet, les comptes connus restent.
                muets = SERVICES.iter().map(|s| s.nom).chain([GRAVATAR]).map(str::to_string).collect();
                break;
            }
            x = flux.next() => x,
        };
        let Some((trouve, compte)) = suivant else { break };
        fait += 1;
        match trouve {
            Some(true) => comptes.push(compte),
            None if !muets.contains(&compte.service) => muets.push(compte.service),
            _ => {}
        }
        suivi.avancer("comptes", fait, total, None);
    }
    comptes.sort_by(|a, b| (&a.identifiant, &a.service).cmp(&(&b.identifiant, &b.service)));
    (comptes, muets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reseau::HOTES_FIXES;

    fn v(nom: &str, statut: u16, corps: &str) -> Option<bool> {
        let s = SERVICES.iter().find(|s| s.nom == nom).unwrap();
        verdict(s, &Reponse { statut, corps: corps.into(), ..Default::default() })
    }

    #[test]
    fn verdicts() {
        assert_eq!(v("GitHub", 200, r#"{"login":"x"}"#), Some(true));
        assert_eq!(v("GitHub", 404, r#"{"message":"Not Found"}"#), Some(false));
        assert_eq!(v("GitHub", 403, "{}"), None, "limite atteinte : on ne sait pas");
        assert_eq!(v("GitLab", 200, "[]"), Some(false));
        assert_eq!(v("Bluesky", 400, r#"{"message":"Profile not found"}"#), Some(false));
        assert_eq!(v("Hacker News", 200, "null"), Some(false));
        assert_eq!(v("Wikipédia", 200, r#"{"query":{"users":[{"name":"X","missing":""}]}}"#), Some(false));
        assert_eq!(v("Wikipédia", 200, r#"{"query":{"users":[{"userid":12,"name":"X"}]}}"#), Some(true));
        assert_eq!(v("Lichess", 200, r#"{"id":"x","disabled":true}"#), Some(false));
    }

    #[test]
    fn demandes_du_profil_seul() {
        let p = Profil {
            nom: "Exemple".into(),
            pseudos: vec!["marie_98".into(), "marie 98".into(), "../admin".into()],
            courriels: vec!["Test@Example.com".into()],
            ..Default::default()
        };
        let d = demandes(&p);
        // Un pseudo valide sur dix services (pas Bluesky, à cause du souligné), plus Gravatar.
        assert_eq!(d.len(), SERVICES.len());
        assert!(d.iter().all(|x| !x.question.contains("Exemple") && !x.question.contains('@')));
        for x in &d {
            let h = url::Url::parse(&x.question).unwrap().host_str().unwrap().to_string();
            assert!(HOTES_FIXES.contains(&h.as_str()), "{h}");
        }
    }
}
