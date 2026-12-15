//! Recherches guidées (spec 004) : des adresses préparées à partir du profil, ouvertes dans le
//! navigateur de l'utilisateur. Reflet ne lit pas les résultats et ne fait aucune requête.

use serde::{Deserialize, Serialize};

use crate::moi::Profil;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Recherche {
    pub groupe: String,
    pub titre: String,
    pub moteur: String,
    pub adresse: String,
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

/// Recherches tirées du profil seulement.
pub fn preparer(p: &Profil) -> Vec<Recherche> {
    let mut v = Vec::new();
    let mut ajouter = |groupe: &str, titre: String, q: String| {
        for (moteur, adresse) in moteurs(&q) {
            v.push(Recherche { groupe: groupe.into(), titre: titre.clone(), moteur: moteur.into(), adresse });
        }
    };
    let nom_complet = format!("{} {}", p.prenom, p.nom).trim().to_string();
    if !p.nom.is_empty() {
        ajouter("Votre nom", format!("« {nom_complet} »"), format!("\"{nom_complet}\""));
        if !p.commune.is_empty() {
            ajouter(
                "Votre nom",
                format!("« {nom_complet} » et {}", p.commune),
                format!("\"{nom_complet}\" {}", p.commune),
            );
        }
    }
    for pseudo in &p.pseudos {
        ajouter("Vos pseudos", format!("« {pseudo} »"), format!("\"{pseudo}\""));
    }
    for c in &p.courriels {
        ajouter("Vos adresses", format!("« {c} »"), format!("\"{c}\""));
    }
    v.push(Recherche {
        groupe: "Outils officiels".into(),
        titre: "Résultats vous concernant (Google)".into(),
        moteur: "Google".into(),
        adresse: "https://myactivity.google.com/results-about-you".into(),
    });
    for (moteur, adresse) in [
        ("Google Lens", "https://lens.google.com/"),
        ("Bing", "https://www.bing.com/visualsearch"),
        ("TinEye", "https://tineye.com/"),
    ] {
        v.push(Recherche {
            groupe: "Vos photos".into(),
            titre: "Recherche d’image inversée : déposez votre photo de profil".into(),
            moteur: moteur.into(),
            adresse: adresse.into(),
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses_construites() {
        let p = Profil {
            prenom: "Marie".into(),
            nom: "Exemple".into(),
            commune: "Nouméa".into(),
            pseudos: vec!["marie98".into()],
            ..Default::default()
        };
        let r = preparer(&p);
        assert!(r.iter().any(|x| x.adresse == "https://www.google.com/search?q=%22Marie+Exemple%22"));
        assert!(r.iter().any(|x| x.adresse.contains("Noum%C3%A9a")));
        assert!(r.iter().all(|x| x.adresse.starts_with("https://")));
    }

    #[test]
    fn profil_vide() {
        let r = preparer(&Profil::default());
        assert!(r.iter().all(|x| x.groupe == "Outils officiels" || x.groupe == "Vos photos"));
    }
}
