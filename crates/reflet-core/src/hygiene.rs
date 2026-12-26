//! Catalogue écrit pour Reflet (specs 003 et 004) : fiches d'hygiène numérique, modèles de
//! courrier et recours, embarqués dans le programme. Tout ce contenu est « à relire ».

use serde::{Deserialize, Serialize};

use crate::Erreur;

const THEMES: &[&str] = &[
    include_str!("../../../catalogue/hygiene/01-mots-de-passe.toml"),
    include_str!("../../../catalogue/hygiene/02-double-authentification.toml"),
    include_str!("../../../catalogue/hygiene/03-reseaux-sociaux.toml"),
    include_str!("../../../catalogue/hygiene/04-appareils.toml"),
    include_str!("../../../catalogue/hygiene/05-courriels-pieges.toml"),
    include_str!("../../../catalogue/hygiene/06-traces-en-ligne.toml"),
];
const COURRIERS: &str = include_str!("../../../catalogue/courriers.toml");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Fiche {
    pub id: String,
    pub titre: String,
    #[serde(default)]
    pub services: Vec<String>,
    pub risque: String,
    pub geste: String,
    /// Conditions ou précisions, à part du geste.
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub chemin: String,
    #[serde(default)]
    pub lien: String,
    #[serde(default)]
    pub verifie: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Theme {
    pub id: String,
    pub titre: String,
    pub ordre: u32,
    #[serde(default)]
    pub intro: String,
    #[serde(rename(deserialize = "fiche"))]
    pub fiches: Vec<Fiche>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Modele {
    pub id: String,
    pub titre: String,
    pub destinataire: String,
    pub objet: String,
    pub corps: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Recours {
    pub territoire: String,
    pub titre: String,
    pub texte: String,
    #[serde(default)]
    pub lien: String,
    #[serde(default)]
    pub verifie: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Fondement {
    pub metropole: String,
    pub nc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Courriers {
    pub fondement: Fondement,
    pub fondement_rectification: Fondement,
    #[serde(rename(deserialize = "modele"))]
    pub modeles: Vec<Modele>,
    pub recours: Vec<Recours>,
}

pub fn themes() -> Result<Vec<Theme>, Erreur> {
    let mut v = THEMES
        .iter()
        .map(|t| toml::from_str::<Theme>(t).map_err(|e| Erreur::Donnees(format!("catalogue d’hygiène : {e}"))))
        .collect::<Result<Vec<_>, _>>()?;
    v.sort_by_key(|t| t.ordre);
    Ok(v)
}

pub fn courriers() -> Result<Courriers, Erreur> {
    toml::from_str(COURRIERS).map_err(|e| Erreur::Donnees(format!("modèles de courrier : {e}")))
}

/// Une fiche concerne le profil si elle ne vise aucun service, ou un service coché.
pub fn concerne(f: &Fiche, services: &[String]) -> bool {
    f.services.is_empty() || f.services.iter().any(|s| services.contains(s))
}

/// Un chemin vérifié il y a plus de 6 mois est à revérifier.
pub fn a_reverifier(f: &Fiche) -> bool {
    f.verifie.is_empty() || crate::constats::jours_depuis(&f.verifie).is_none_or(|j| j > 183)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn catalogue_lisible_et_ids_uniques() {
        let t = themes().unwrap();
        assert_eq!(t.len(), 6);
        let mut ids = BTreeSet::new();
        let mut n = 0;
        for th in &t {
            for f in &th.fiches {
                assert!(ids.insert(f.id.clone()), "id en double : {}", f.id);
                assert!(!f.titre.contains('—'), "tiret cadratin : {}", f.id);
                assert!(f.lien.is_empty() || f.lien.starts_with("https://"), "lien non https : {}", f.id);
                n += 1;
            }
        }
        assert!(n >= 40);
    }

    /// Une date dit « lu sur la source officielle ce jour-là » : pas de date sans la page lue (spec 021).
    #[test]
    fn fiche_datee_cite_sa_source() {
        let fiches: Vec<Fiche> = themes().unwrap().into_iter().flat_map(|t| t.fiches).collect();
        for f in fiches.iter().filter(|f| !f.verifie.is_empty()) {
            assert!(!f.lien.is_empty(), "fiche datée sans source : {}", f.id);
            assert!(crate::constats::jours_depuis(&f.verifie).is_some(), "date illisible : {}", f.id);
        }
        let sans_date: Vec<&str> = fiches.iter().filter(|f| f.verifie.is_empty()).map(|f| f.id.as_str()).collect();
        assert_eq!(sans_date, ["facebook-verrouiller-profil", "photos-metadonnees-localisation"]);
    }

    #[test]
    fn courriers_lisibles() {
        let c = courriers().unwrap();
        assert!(c.modeles.len() >= 3);
        assert!(c.recours.iter().any(|r| r.territoire == "nc"));
        assert!(!c.fondement.nc.is_empty());
    }

    /// L'interface lit `fiches` et `modeles` (src/types.ts) ; le catalogue TOML écrit `fiche` et `modele`.
    #[test]
    fn forme_envoyee_a_l_interface() {
        let t = serde_json::to_value(themes().unwrap()).unwrap();
        assert!(t[0]["fiches"].is_array(), "{}", t[0]);
        let c = serde_json::to_value(courriers().unwrap()).unwrap();
        assert!(c["modeles"].is_array());
        assert!(c["fondement_rectification"]["nc"].is_string());
    }

    #[test]
    fn filtre_services() {
        let f = Fiche {
            id: "x".into(),
            titre: String::new(),
            services: vec!["facebook".into()],
            risque: String::new(),
            geste: String::new(),
            detail: String::new(),
            chemin: String::new(),
            lien: String::new(),
            verifie: String::new(),
        };
        assert!(!concerne(&f, &["google".into()]));
        assert!(concerne(&f, &["facebook".into()]));
    }
}
