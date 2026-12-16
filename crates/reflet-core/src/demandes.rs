//! Relecture des pages dont l'utilisateur demande le retrait (spec 013).

use crate::maintenant;
use crate::moi::Profil;
use crate::reseau::Client;
use crate::stockage::Trouvaille;
use crate::veille::{Lecture, hote_public, lire_page, reconnaitre};

/// Ce que Reflet sait retrouver dans un texte.
const RECONNAISSABLES: &[&str] =
    &["Adresse postale", "Numéro de téléphone", "Numéro erroné", "Adresse de courriel", "Date de naissance"];

/// La donnée en cause figure dans le texte de la page.
fn montre_encore(p: &Profil, t: &Trouvaille, texte: &str) -> bool {
    let vu = reconnaitre(p, texte);
    let chiffres = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let numero = chiffres(&t.numero);
    let court = numero.strip_prefix("687").or_else(|| numero.strip_prefix("33")).unwrap_or(&numero);
    // Un numéro noté à la main peut manquer au profil.
    if court.len() >= 6 && chiffres(texte).contains(court) && vu.cles.iter().any(|c| c == "nom") {
        return true;
    }
    let attendues: Vec<&String> = t.montre.iter().filter(|m| RECONNAISSABLES.contains(&m.as_str())).collect();
    if attendues.is_empty() { !vu.montre.is_empty() } else { attendues.iter().any(|m| vu.montre.contains(m)) }
}

/// Note ce que la lecture apprend ; rend vrai si la page vient de disparaître.
pub fn noter(p: &Profil, t: &mut Trouvaille, l: &Lecture) -> bool {
    let avant = t.releve == "disparue";
    t.releve = match l {
        Lecture::Absente => "disparue",
        Lecture::Illisible => "illisible",
        Lecture::Texte(x) if montre_encore(p, t, x) => {
            t.deja_lue = true;
            "visible"
        }
        // Reflet n'a jamais lu la donnée dans cette page (affichée par un script, une image…).
        Lecture::Texte(_) if !t.deja_lue => "a-verifier",
        Lecture::Texte(_) => "disparue",
    }
    .into();
    t.releve_le = maintenant();
    t.releve == "disparue" && !avant
}

pub fn ouverte(t: &Trouvaille) -> bool {
    t.etat == "a-demander" || t.etat == "demandee"
}

/// Relit la page d'une demande.
pub async fn relire(client: &Client, adresse: &str) -> Lecture {
    match hote_public(adresse) {
        Some(h) => lire_page(client, adresse, &h).await,
        None => Lecture::Illisible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telephones::Telephone;

    #[test]
    fn disparition_prouvee_seulement() {
        let p = Profil {
            prenom: "Marie".into(),
            nom: "Exemple".into(),
            telephones: vec![Telephone { numero: "+687123456".into(), nature: "mien".into() }],
            ..Default::default()
        };
        let mut t = Trouvaille { montre: vec!["Numéro de téléphone".into()], ..Default::default() };
        let texte = |x: &str| Lecture::Texte(x.into());
        assert!(!noter(&p, &mut t, &texte("Page en construction")));
        assert_eq!(t.releve, "a-verifier");
        noter(&p, &mut t, &texte("Marie Exemple 12 34 56"));
        assert_eq!((t.releve.as_str(), t.deja_lue), ("visible", true));
        noter(&p, &mut t, &Lecture::Illisible);
        assert_eq!(t.releve, "illisible");
        assert!(noter(&p, &mut t, &texte("Marie Exemple, présidente")), "le nom reste, le numéro est parti");
        assert!(!noter(&p, &mut t, &Lecture::Absente), "déjà dite disparue");
    }

    #[test]
    fn numero_hors_profil() {
        let p = Profil { prenom: "Marie".into(), nom: "Exemple".into(), ..Default::default() };
        let mut t =
            Trouvaille { montre: vec!["Numéro erroné".into()], numero: "+687 98 76 54".into(), ..Default::default() };
        noter(&p, &mut t, &Lecture::Texte("Marie Exemple : 98.76.54".into()));
        assert_eq!(t.releve, "visible");
    }
}
