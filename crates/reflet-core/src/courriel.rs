//! Vérifier un courriel (spec 006) : à partir d'une adresse ou des en-têtes complets d'un message,
//! lire le domaine de l'expéditeur et les résultats SPF, DKIM et DMARC déjà notés par la messagerie.

use serde::{Deserialize, Serialize};

use crate::constats::{Constat, Niveau, trier};
use crate::numeros::domaine_enregistrable;

pub const SOURCE_ENTETES: &str = "En-têtes du message";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AnalyseCourriel {
    pub expediteur: String,
    pub domaine: String,
    pub repondre_a: String,
    pub chemin_retour: String,
    pub spf: String,
    pub dkim: String,
    pub dmarc: String,
    pub relais: usize,
    pub constats: Vec<Constat>,
}

/// Déplie les en-têtes (lignes de continuation) et les renvoie en paires nom, valeur.
pub fn deplier(brut: &str) -> Vec<(String, String)> {
    let mut sortie: Vec<(String, String)> = Vec::new();
    for ligne in brut.lines() {
        if ligne.is_empty() {
            break;
        }
        if ligne.starts_with(' ') || ligne.starts_with('\t') {
            if let Some(dernier) = sortie.last_mut() {
                dernier.1.push(' ');
                dernier.1.push_str(ligne.trim());
            }
        } else if let Some((k, v)) = ligne.split_once(':') {
            sortie.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    sortie
}

/// Adresse dans `Nom <adresse@domaine>`.
pub fn adresse(valeur: &str) -> String {
    let v = valeur.trim();
    let a = match (v.rfind('<'), v.rfind('>')) {
        (Some(d), Some(f)) if d < f => &v[d + 1..f],
        _ => v,
    };
    a.trim().trim_matches('"').to_ascii_lowercase()
}

fn domaine_de(adresse: &str) -> String {
    adresse.rsplit_once('@').and_then(|(_, d)| domaine_enregistrable(d)).unwrap_or_default()
}

fn resultat(auth: &str, cle: &str) -> String {
    auth.split([';', ' '])
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case(cle))
        .map(|(_, v)| v.trim().trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn analyser(saisie: &str) -> AnalyseCourriel {
    let saisie = saisie.trim();
    if !saisie.contains('\n') {
        let a = adresse(saisie);
        let mut x = AnalyseCourriel { domaine: domaine_de(&a), expediteur: a, ..Default::default() };
        x.constats = constats(&x, false);
        return x;
    }
    let e = deplier(saisie);
    let valeur = |n: &str| e.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or_default();
    let auth = e
        .iter()
        .filter(|(k, _)| k == "authentication-results" || k == "arc-authentication-results")
        .map(|(_, v)| v.clone())
        .next()
        .unwrap_or_default();
    let exp = adresse(&valeur("from"));
    let mut x = AnalyseCourriel {
        domaine: domaine_de(&exp),
        expediteur: exp,
        repondre_a: adresse(&valeur("reply-to")),
        chemin_retour: adresse(&valeur("return-path")),
        spf: resultat(&auth, "spf"),
        dkim: resultat(&auth, "dkim"),
        dmarc: resultat(&auth, "dmarc"),
        relais: e.iter().filter(|(k, _)| k == "received").count(),
        constats: Vec::new(),
    };
    x.constats = constats(&x, true);
    x
}

pub fn constats(x: &AnalyseCourriel, en_tetes: bool) -> Vec<Constat> {
    let mut c = Vec::new();
    if x.domaine.is_empty() {
        c.push(Constat::nouveau(
            Niveau::ASurveiller,
            "Expéditeur illisible",
            "Aucune adresse d’expéditeur reconnue.",
            SOURCE_ENTETES,
        ));
        return c;
    }
    let gratuits = [
        "gmail.com",
        "outlook.com",
        "hotmail.com",
        "hotmail.fr",
        "yahoo.com",
        "yahoo.fr",
        "live.fr",
        "icloud.com",
        "lagoon.nc",
        "mls.nc",
        "canl.nc",
        "orange.fr",
        "free.fr",
        "laposte.net",
        "gmx.fr",
        "proton.me",
    ];
    if gratuits.contains(&x.domaine.as_str()) {
        c.push(Constat::nouveau(
            Niveau::Information,
            "Adresse d’une messagerie grand public",
            format!("{} : n’importe qui peut y créer une adresse. Une banque, une administration ou une grande entreprise n’écrit pas depuis ce domaine.", x.domaine),
            SOURCE_ENTETES,
        ));
    }
    if !en_tetes {
        return c;
    }
    if !x.repondre_a.is_empty() && domaine_de(&x.repondre_a) != x.domaine {
        c.push(Constat::nouveau(
            Niveau::ATraiter,
            "La réponse part vers un autre domaine",
            format!("Le message vient de {} mais « Répondre » écrit à {}.", x.expediteur, x.repondre_a),
            SOURCE_ENTETES,
        ));
    }
    for (nom, v) in [("SPF", &x.spf), ("DKIM", &x.dkim), ("DMARC", &x.dmarc)] {
        match v.as_str() {
            "pass" => {}
            "" => {}
            "fail" | "softfail" | "permerror" => c.push(Constat::nouveau(
                Niveau::ATraiter,
                format!("{nom} en échec"),
                format!(
                    "La messagerie a noté « {nom} = {v} » : le message ne vient probablement pas de {}.",
                    x.domaine
                ),
                SOURCE_ENTETES,
            )),
            autre => c.push(Constat::nouveau(
                Niveau::ASurveiller,
                format!("{nom} : {autre}"),
                format!("Résultat « {autre} » noté par la messagerie."),
                SOURCE_ENTETES,
            )),
        }
    }
    if x.dmarc == "pass" && x.spf != "fail" {
        c.push(Constat::nouveau(
            Niveau::EnOrdre,
            format!("Le message vient bien de {}", x.domaine),
            "DMARC validé par la messagerie. Reste à savoir si ce domaine est le bon : voir sa fiche.",
            SOURCE_ENTETES,
        ));
    }
    trier(&mut c);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_tetes_piege() {
        let brut = "Received: from a\nReceived: from b\nFrom: \"Banque\" <service@banque-exemple.nc>\nReply-To: <recup@gmail.com>\nAuthentication-Results: mx.google.com;\n spf=fail smtp.mailfrom=x.ru;\n dkim=none; dmarc=fail (p=REJECT)\nSubject: Urgent\n";
        let a = analyser(brut);
        assert_eq!(a.expediteur, "service@banque-exemple.nc");
        assert_eq!(a.domaine, "banque-exemple.nc");
        assert_eq!(a.spf, "fail");
        assert_eq!(a.dmarc, "fail");
        assert_eq!(a.relais, 2);
        assert!(a.constats.iter().any(|c| c.titre.contains("autre domaine")));
        assert_eq!(a.constats[0].niveau, Niveau::ATraiter);
    }

    #[test]
    fn adresse_seule() {
        let a = analyser("Contact <contact@exemple.fr>");
        assert_eq!(a.domaine, "exemple.fr");
    }
}
