//! Mes données exposées (spec 010, ADR 0004) : recherches guidées qui associent le nom du profil
//! à chacune de ses données, ouvertes dans le navigateur ; démarches pour effacer ou se protéger.
//! Aucune requête ici (la recherche automatique est dans `veille.rs`), et la
//! date de naissance comme l'adresse postale n'entrent dans aucune recherche.

use serde::{Deserialize, Serialize};

use crate::Erreur;
use crate::moi::Profil;
use crate::recherches::Recherche;
use crate::telephones;

const DEMARCHES: &str = include_str!("../../../catalogue/demarches.toml");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Demarche {
    pub id: String,
    /// « page-web », « numero-errone », « annuaire », « demarchage », « fuite », « identite », « banque », « registre ».
    pub cas: String,
    /// « nc », « metropole » ou « tous ».
    pub territoire: String,
    pub titre: String,
    pub texte: String,
    #[serde(default)]
    pub lien: String,
    #[serde(default)]
    pub verifie: String,
}

#[derive(Deserialize)]
struct Catalogue {
    #[serde(rename = "demarche")]
    demarches: Vec<Demarche>,
}

pub fn demarches() -> Result<Vec<Demarche>, Erreur> {
    toml::from_str::<Catalogue>(DEMARCHES).map(|c| c.demarches).map_err(|e| Erreur::Donnees(format!("démarches : {e}")))
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

fn moteurs(q: &str) -> Vec<(&'static str, String)> {
    let e = enc(q);
    vec![
        ("Google", format!("https://www.google.com/search?q={e}")),
        ("Bing", format!("https://www.bing.com/search?q={e}")),
        ("DuckDuckGo", format!("https://duckduckgo.com/?q={e}")),
        ("Qwant", format!("https://www.qwant.com/?q={e}")),
    ]
}

/// Les noms du profil : « Prénom Nom », puis les autres graphies.
pub fn noms(p: &Profil) -> Vec<String> {
    let mut v = Vec::new();
    let complet = format!("{} {}", p.prenom, p.nom).trim().to_string();
    if !p.nom.is_empty() {
        v.push(complet);
    }
    for g in &p.graphies {
        if !g.is_empty() && !v.contains(g) {
            v.push(g.clone());
        }
    }
    v
}

/// Recherches tirées du profil seulement ; jamais la date de naissance ni l'adresse postale.
pub fn preparer(p: &Profil) -> Vec<Recherche> {
    let mut v = Vec::new();
    let mut ajouter = |groupe: &str, titre: String, q: String| {
        for (moteur, adresse) in moteurs(&q) {
            v.push(Recherche { groupe: groupe.into(), titre: titre.clone(), moteur: moteur.into(), adresse });
        }
    };
    let noms = noms(p);
    for t in &p.telephones {
        let ecr = telephones::ecritures(&t.numero);
        let groupe = format!("Le numéro {}", telephones::lisible(&t.numero));
        let ou: String = ecr.iter().map(|e| format!("\"{e}\"")).collect::<Vec<_>>().join(" OR ");
        for n in &noms {
            ajouter(&groupe, format!("« {n} » et ce numéro, sous toutes ses écritures"), format!("\"{n}\" ({ou})"));
        }
        ajouter(&groupe, "Ce numéro seul, sous toutes ses écritures".into(), ou.clone());
    }
    for c in &p.courriels {
        for n in &noms {
            ajouter("Vos adresses de courriel", format!("« {n} » et « {c} »"), format!("\"{n}\" \"{c}\""));
        }
    }
    for n in &noms {
        ajouter(
            "Un numéro inconnu à côté de votre nom",
            format!("« {n} » avec « tél », « portable » ou « contact »"),
            format!("\"{n}\" (tél OR téléphone OR portable OR contact)"),
        );
        let indicatif = if p.territoire == "metropole" { "\"06\" OR \"07\"" } else { "\"+687\"" };
        ajouter(
            "Un numéro inconnu à côté de votre nom",
            format!("« {n} » avec un indicatif"),
            format!("\"{n}\" ({indicatif})"),
        );
        if !p.commune.is_empty() {
            ajouter(
                "Votre nom et votre commune",
                format!("« {n} » et {}", p.commune),
                format!("\"{n}\" {}", p.commune),
            );
        }
        for (ext, lib) in [("pdf", "PDF"), ("xls", "tableurs"), ("doc", "documents Word")] {
            ajouter("Documents", format!("« {n} » dans des {lib}"), format!("\"{n}\" filetype:{ext}"));
        }
    }
    let annuaires: &[(&str, &str, &str)] = if p.territoire == "metropole" {
        &[("PagesBlanches", "Votre fiche dans l’annuaire PagesBlanches", "https://www.pagesjaunes.fr/pagesblanches")]
    } else {
        &[("1012.nc", "Votre fiche dans l’annuaire de l’OPT (1012.nc)", "https://www.1012.nc/")]
    };
    if !noms.is_empty() || !p.telephones.is_empty() {
        for (moteur, titre, adresse) in annuaires {
            v.push(Recherche {
                groupe: "Annuaires".into(),
                titre: (*titre).into(),
                moteur: (*moteur).into(),
                adresse: (*adresse).into(),
            });
        }
    }
    v.push(Recherche {
        groupe: "Outils officiels".into(),
        titre: "Résultats vous concernant (Google) : vos numéros, adresses et courriels dans les résultats".into(),
        moteur: "Google".into(),
        adresse: "https://myactivity.google.com/results-about-you".into(),
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telephones::Telephone;

    fn profil() -> Profil {
        Profil {
            prenom: "Marie".into(),
            nom: "Exemple".into(),
            graphies: vec!["Marie Exemple-Fictif".into()],
            commune: "Nouméa".into(),
            telephones: vec![Telephone { numero: "+687123456".into(), nature: "errone".into() }],
            courriels: vec!["marie@exemple.nc".into()],
            naissance: "1990-04-02".into(),
            adresse_postale: "rue Fictive".into(),
            ..Default::default()
        }
    }

    #[test]
    fn numero_sous_toutes_ses_ecritures() {
        let r = preparer(&profil());
        let q = "\"Marie Exemple\" (\"+687 12 34 56\" OR \"12 34 56\" OR \"12.34.56\" OR \"123456\" OR \"+687123456\" OR \"12-34-56\" OR \"123 456\")";
        assert!(r.iter().any(|x| x.adresse == format!("https://www.google.com/search?q={}", enc(q))));
        assert!(r.iter().any(|x| x.groupe == "Le numéro +687 12 34 56" && x.titre.contains("Marie Exemple-Fictif")));
        assert!(r.iter().all(|x| x.adresse.starts_with("https://")));
    }

    #[test]
    fn jamais_naissance_ni_adresse() {
        for x in preparer(&profil()) {
            assert!(!x.adresse.contains("1990"), "{}", x.adresse);
            assert!(!x.adresse.contains("Fictive"), "{}", x.adresse);
        }
    }

    #[test]
    fn annuaire_du_territoire() {
        let mut p = profil();
        assert!(preparer(&p).iter().any(|x| x.adresse.contains("1012.nc")));
        p.territoire = "metropole".into();
        assert!(preparer(&p).iter().any(|x| x.adresse.contains("pagesblanches")));
    }

    #[test]
    fn profil_vide() {
        assert!(preparer(&Profil::default()).iter().all(|x| x.groupe == "Outils officiels"));
    }

    #[test]
    fn demarches_lisibles() {
        let d = demarches().unwrap();
        assert!(d.iter().any(|x| x.cas == "numero-errone"));
        assert!(d.iter().all(|x| ["nc", "metropole", "tous"].contains(&x.territoire.as_str())));
        assert!(d.iter().all(|x| x.lien.is_empty() || x.lien.starts_with("https://")));
    }
}
