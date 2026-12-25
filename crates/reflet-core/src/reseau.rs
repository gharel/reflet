//! Tout ce qui sort de l'ordinateur passe par ici : liste blanche des hôtes, délais, journal des
//! requêtes (spec 008). Aucune clé ni aucun mot de passe n'entre dans le journal.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::Erreur;

/// Hôtes fixes joignables (`docs/PLAN.md` § 5). Le domaine analysé par la fiche domaine et les
/// serveurs RDAP de l'amorce de l'IANA s'y ajoutent au cas par cas ([`Autorisation`]).
pub const HOTES_FIXES: &[&str] = &[
    "api.xposedornot.com",
    "leakcheck.io",
    "api.firecrawl.dev",
    "api.pwnedpasswords.com",
    "data.gouv.nc",
    // Journal officiel de la Nouvelle-Calédonie : sa recherche, au nom du profil (ADR 0005).
    "leginova.gouv.nc",
    "recherche-entreprises.api.gouv.fr",
    "bodacc-datadila.opendatasoft.com",
    "data.iana.org",
    "rdap.org",
    "rdap.arin.net",
    "rdap.db.ripe.net",
    "rdap.apnic.net",
    "rdap.lacnic.net",
    "rdap.afrinic.net",
    "crt.sh",
    "whois.iana.org",
    // Comptes publics au pseudo du profil (spec 014).
    "api.github.com",
    "gitlab.com",
    "codeberg.org",
    "hub.docker.com",
    "public.api.bsky.app",
    "mastodon.social",
    "lichess.org",
    "api.chess.com",
    "api.scratch.mit.edu",
    "fr.wikipedia.org",
    "hacker-news.firebaseio.com",
    "gravatar.com",
    // Photos publiques de ces comptes (spec 016).
    "www.gravatar.com",
    "secure.gravatar.com",
    "avatars.githubusercontent.com",
    "cdn.bsky.app",
    "files.mastodon.social",
    "images.chesscomfiles.com",
    "cdn2.scratch.mit.edu",
];

/// Recherche automatique (spec 011) : le journal ne garde ni la question ni la page trouvée.
pub const SOURCE_RECHERCHE: &str = "Firecrawl";
pub const SOURCE_LEGINOVA: &str = "Leginova (Journal officiel NC)";
pub const SOURCE_PAGE: &str = "Page trouvée";
/// Registres d'entreprises au nom du profil (spec 015) : le journal ne garde que l'hôte.
pub const SOURCE_REGISTRES: &str = "Registres à votre nom";
pub const SOURCE_COMPTES: &str = "Comptes publics";

/// Sources qui ont droit à 60 s au lieu de 25.
pub const SOURCES_LENTES: &[&str] = &["crt.sh (transparence des certificats)", SOURCE_RECHERCHE];

/// Une requête envoyée, telle que le journal la montre.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntreeJournal {
    /// Date et heure locales, ISO 8601.
    pub heure: String,
    pub source: String,
    /// Adresse appelée, clés masquées.
    pub adresse: String,
    /// « 200 », « refusée : hôte hors liste », « délai dépassé »…
    pub resultat: String,
    pub duree_ms: u64,
}

/// Journal partagé, plafonné à 500 entrées.
#[derive(Debug, Clone, Default)]
pub struct Journal(Arc<Mutex<Vec<EntreeJournal>>>);

impl Journal {
    pub const PLAFOND: usize = 500;

    pub fn noter(&self, source: &str, adresse: &str, resultat: &str, duree: Duration) {
        let entree = EntreeJournal {
            heure: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
            source: source.to_string(),
            adresse: if [SOURCE_RECHERCHE, SOURCE_LEGINOVA, SOURCE_PAGE, SOURCE_COMPTES, SOURCE_REGISTRES]
                .contains(&source)
            {
                sans_detail(adresse)
            } else {
                masquer(adresse)
            },
            resultat: resultat.to_string(),
            duree_ms: u64::try_from(duree.as_millis()).unwrap_or(u64::MAX),
        };
        if let Ok(mut liste) = self.0.lock() {
            liste.push(entree);
            let trop = liste.len().saturating_sub(Self::PLAFOND);
            if trop > 0 {
                liste.drain(..trop);
            }
        }
    }

    pub fn entrees(&self) -> Vec<EntreeJournal> {
        self.0.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn remplacer(&self, entrees: Vec<EntreeJournal>) {
        if let Ok(mut liste) = self.0.lock() {
            *liste = entrees;
        }
    }

    pub fn vider(&self) {
        self.remplacer(Vec::new());
    }
}

/// L'hôte seul : « https://exemple.org/… ».
fn sans_detail(adresse: &str) -> String {
    url::Url::parse(adresse)
        .ok()
        .and_then(|u| u.host_str().map(|h| format!("{}://{h}/…", u.scheme())))
        .unwrap_or_else(|| "…".to_string())
}

/// Masque les paramètres sensibles d'une adresse (`key`, `apikey`, `token`, `password`).
pub fn masquer(adresse: &str) -> String {
    let Ok(mut url) = url::Url::parse(adresse) else { return adresse.to_string() };
    let paires: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| {
            let sensible = ["key", "apikey", "api_key", "token", "password", "motdepasse"]
                .iter()
                .any(|s| k.eq_ignore_ascii_case(s));
            (k.into_owned(), if sensible { "•••".to_string() } else { v.into_owned() })
        })
        .collect();
    if paires.is_empty() {
        return url.to_string();
    }
    url.query_pairs_mut().clear().extend_pairs(paires);
    url.to_string()
}

/// Hôte de plus, autorisé le temps d'une analyse (domaine analysé, serveur RDAP d'un registre).
#[derive(Debug, Clone, Default)]
pub struct Autorisation {
    pub hotes: Vec<String>,
}

impl Autorisation {
    pub fn avec(hotes: impl IntoIterator<Item = String>) -> Self {
        Self { hotes: hotes.into_iter().map(|h| h.to_ascii_lowercase()).collect() }
    }

    pub fn permet(&self, hote: &str) -> bool {
        let hote = hote.to_ascii_lowercase();
        HOTES_FIXES.contains(&hote.as_str()) || self.hotes.contains(&hote)
    }
}

/// Réponse lue : statut, en-têtes utiles, corps (plafonné), certificat présenté.
#[derive(Debug, Clone, Default)]
pub struct Reponse {
    pub statut: u16,
    pub adresse_finale: String,
    pub entetes: Vec<(String, String)>,
    pub corps: String,
    pub certificat: Option<Vec<u8>>,
    /// Octets bruts, gardés seulement pour un PDF.
    pub pdf: Option<Vec<u8>>,
    /// Octets bruts d'une image.
    pub image: Option<Vec<u8>>,
}

impl Reponse {
    pub fn entete(&self, nom: &str) -> Option<&str> {
        self.entetes.iter().find(|(k, _)| k.eq_ignore_ascii_case(nom)).map(|(_, v)| v.as_str())
    }
}

/// Client HTTP de Reflet : une requête à la fois par appel, journalisée.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    /// Pour les sources lentes (crt.sh) : 60 s.
    lent: reqwest::Client,
    pub journal: Journal,
}

pub const AGENT: &str = concat!("Reflet/", env!("CARGO_PKG_VERSION"), " (+https://github.com/gharel/reflet)");
const CORPS_MAX: usize = 3 * 1024 * 1024;
const IMAGE_MAX: usize = 12 * 1024 * 1024;
const PDF_MAX: usize = 60 * 1024 * 1024;

/// L'adresse désigne un PDF.
pub fn adresse_pdf(adresse: &str) -> bool {
    url::Url::parse(adresse).is_ok_and(|u| {
        let chemin = u.path().to_ascii_lowercase();
        chemin.ends_with(".pdf") || chemin.ends_with("/pdf")
    })
}

impl Client {
    pub fn nouveau(journal: Journal) -> Result<Self, Erreur> {
        let http = reqwest::Client::builder()
            .user_agent(AGENT)
            .timeout(Duration::from_secs(25))
            .connect_timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .tls_info(true)
            .build()
            .map_err(|e| Erreur::Reseau(e.to_string()))?;
        let lent = reqwest::Client::builder()
            .user_agent(AGENT)
            .timeout(Duration::from_secs(60))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| Erreur::Reseau(e.to_string()))?;
        Ok(Self { http, lent, journal })
    }

    /// GET avec en-têtes ; suit au plus 5 redirections, chacune vers un hôte autorisé.
    pub async fn get(
        &self,
        source: &str,
        adresse: &str,
        entetes: &[(&str, &str)],
        autorisation: &Autorisation,
    ) -> Result<Reponse, Erreur> {
        let mut courante = adresse.to_string();
        for _ in 0..=5 {
            let reponse = self.envoyer(source, &courante, entetes, None, autorisation).await?;
            if (300..400).contains(&reponse.statut)
                && let Some(cible) = reponse.entete("location")
            {
                {
                    let base = url::Url::parse(&courante).map_err(|e| Erreur::Entree(e.to_string()))?;
                    let suivante = base.join(cible).map_err(|e| Erreur::Entree(e.to_string()))?;
                    let hote = suivante.host_str().unwrap_or_default().to_string();
                    if !autorisation.permet(&hote) {
                        return Err(Erreur::Redirection { vers: suivante.to_string() });
                    }
                    courante = suivante.to_string();
                    continue;
                }
            }
            return Ok(reponse);
        }
        Err(Erreur::Reseau("trop de redirections".into()))
    }

    /// POST d'un JSON vers un hôte fixe ; aucune redirection suivie.
    pub async fn post(
        &self,
        source: &str,
        adresse: &str,
        entetes: &[(&str, &str)],
        corps: &serde_json::Value,
    ) -> Result<Reponse, Erreur> {
        self.envoyer(source, adresse, entetes, Some(corps), &Autorisation::default()).await
    }

    async fn envoyer(
        &self,
        source: &str,
        adresse: &str,
        entetes: &[(&str, &str)],
        corps_envoye: Option<&serde_json::Value>,
        autorisation: &Autorisation,
    ) -> Result<Reponse, Erreur> {
        let url = url::Url::parse(adresse).map_err(|e| Erreur::Entree(e.to_string()))?;
        if url.scheme() != "https" && url.scheme() != "http" {
            return Err(Erreur::Entree(format!("adresse non web : {adresse}")));
        }
        let hote = url.host_str().unwrap_or_default().to_string();
        if !autorisation.permet(&hote) {
            self.journal.noter(source, adresse, "refusée : hôte hors liste", Duration::ZERO);
            return Err(Erreur::HoteRefuse(hote));
        }
        let debut = Instant::now();
        let client = if SOURCES_LENTES.contains(&source) { &self.lent } else { &self.http };
        let mut requete = match corps_envoye {
            Some(c) => client.post(url.clone()).json(c),
            None => client.get(url.clone()),
        };
        // Un document pèse souvent des dizaines de mégaoctets.
        if corps_envoye.is_none() && adresse_pdf(adresse) {
            requete = requete.timeout(Duration::from_secs(60));
        }
        for (k, v) in entetes {
            requete = requete.header(*k, *v);
        }
        let envoi = requete.send().await;
        let mut reponse = match envoi {
            Ok(r) => r,
            Err(e) => {
                let motif =
                    if e.is_timeout() { "délai dépassé".to_string() } else { "échec de connexion".to_string() };
                self.journal.noter(source, adresse, &motif, debut.elapsed());
                return Err(Erreur::Reseau(format!("{motif} ({hote})")));
            }
        };
        let statut = reponse.status().as_u16();
        let certificat =
            reponse.extensions().get::<reqwest::tls::TlsInfo>().and_then(|t| t.peer_certificate()).map(<[u8]>::to_vec);
        let entetes_lus: Vec<(String, String)> = reponse
            .headers()
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned()))
            .collect();
        let est_pdf = entetes_lus.iter().any(|(k, v)| {
            k.eq_ignore_ascii_case("content-type") && v.to_ascii_lowercase().starts_with("application/pdf")
        }) || (adresse_pdf(adresse) && statut == 200);
        let est_image = statut == 200
            && entetes_lus
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("content-type") && v.to_ascii_lowercase().starts_with("image/"));
        let plafond = if est_pdf {
            PDF_MAX
        } else if est_image {
            IMAGE_MAX
        } else {
            CORPS_MAX
        };
        let mut corps = Vec::new();
        while let Ok(Some(morceau)) = reponse.chunk().await {
            corps.extend_from_slice(&morceau);
            if corps.len() > plafond {
                corps.truncate(plafond);
                break;
            }
        }
        // Adresse en .pdf mais autre contenu (page d'erreur, accès refusé).
        let est_pdf = est_pdf && corps.windows(5).take(1024).any(|o| o == b"%PDF-");
        self.journal.noter(source, adresse, &statut.to_string(), debut.elapsed());
        Ok(Reponse {
            statut,
            adresse_finale: url.to_string(),
            entetes: entetes_lus,
            corps: if est_pdf || est_image { String::new() } else { String::from_utf8_lossy(&corps).into_owned() },
            certificat,
            image: (est_image && !est_pdf).then(|| corps.clone()),
            pdf: est_pdf.then_some(corps),
        })
    }

    /// GET d'un JSON sur un hôte fixe ; une réponse hors 2xx devient une erreur.
    pub async fn json<T: serde::de::DeserializeOwned>(
        &self,
        source: &str,
        adresse: &str,
        entetes: &[(&str, &str)],
    ) -> Result<T, Erreur> {
        self.json_avec(source, adresse, entetes, &Autorisation::default()).await
    }

    pub async fn json_avec<T: serde::de::DeserializeOwned>(
        &self,
        source: &str,
        adresse: &str,
        entetes: &[(&str, &str)],
        autorisation: &Autorisation,
    ) -> Result<T, Erreur> {
        let mut tous = vec![("accept", "application/json")];
        tous.extend_from_slice(entetes);
        let r = self.get(source, adresse, &tous, autorisation).await?;
        if !(200..300).contains(&r.statut) {
            return Err(Erreur::Statut { origine: source.to_string(), statut: r.statut });
        }
        serde_json::from_str(&r.corps).map_err(|e| Erreur::Format(format!("{source} : {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masque_les_cles() {
        let m = masquer("https://exemple.org/a?q=bonjour&apikey=secret");
        assert!(m.contains("q=bonjour"));
        assert!(!m.contains("secret"));
    }

    #[test]
    fn recherche_automatique_sans_detail_au_journal() {
        let j = Journal::default();
        j.noter(SOURCE_RECHERCHE, "https://api.firecrawl.dev/v2/search?q=Marie+Exemple", "200", Duration::ZERO);
        j.noter(SOURCE_PAGE, "https://club.example/marie-exemple", "200", Duration::ZERO);
        j.noter(
            SOURCE_LEGINOVA,
            "https://leginova.gouv.nc/api/recherche?query=Marie+Exemple&page=0",
            "200",
            Duration::ZERO,
        );
        let e = j.entrees();
        assert_eq!(e[0].adresse, "https://api.firecrawl.dev/…");
        assert_eq!(e[1].adresse, "https://club.example/…");
        assert_eq!(e[2].adresse, "https://leginova.gouv.nc/…");
    }

    #[test]
    fn liste_blanche() {
        let a = Autorisation::avec(["exemple.nc".to_string()]);
        assert!(a.permet("crt.sh"));
        assert!(a.permet("EXEMPLE.nc"));
        assert!(!a.permet("evil.com"));
    }

    #[test]
    fn journal_plafonne() {
        let j = Journal::default();
        for i in 0..(Journal::PLAFOND + 10) {
            j.noter("essai", &format!("https://crt.sh/{i}"), "200", Duration::ZERO);
        }
        assert_eq!(j.entrees().len(), Journal::PLAFOND);
    }
}
