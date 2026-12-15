//! Numéros de téléphone du profil (spec 010, ADR 0004) : format international, écritures
//! courantes pour les recherches guidées, version masquée pour le journal.

use serde::{Deserialize, Serialize};

use crate::Erreur;

pub const MAX_TELEPHONES: usize = 5;
/// Natures d'un numéro du profil.
pub const NATURES: &[(&str, &str)] =
    &[("mien", "Le mien"), ("ancien", "Ancien numéro"), ("errone", "Numéro erroné associé à mon nom")];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Telephone {
    /// Format international, sans espace : `+687123456`, `+33612345678`.
    pub numero: String,
    /// « mien », « ancien » ou « errone ».
    pub nature: String,
}

/// Ramène une saisie au format international. `territoire` : « nc » ou « metropole », pour les
/// numéros saisis sans indicatif.
pub fn normaliser(saisie: &str, territoire: &str) -> Result<String, Erreur> {
    let brut = saisie.trim();
    let mut chiffres: String = brut.chars().filter(char::is_ascii_digit).collect();
    let international = brut.starts_with('+') || brut.starts_with("00");
    if brut.starts_with("00") {
        chiffres = chiffres[2..].to_string();
    }
    let n = if international {
        format!("+{chiffres}")
    } else if chiffres.len() == 6 {
        format!("+687{chiffres}")
    } else if chiffres.len() == 10 && chiffres.starts_with('0') {
        format!("+33{}", &chiffres[1..])
    } else if chiffres.len() == 9 && territoire == "metropole" && !chiffres.starts_with('0') {
        format!("+33{chiffres}")
    } else {
        return Err(Erreur::Entree(format!("numéro de téléphone non reconnu : {brut}")));
    };
    let longueur = n.len() - 1;
    if !(6..=15).contains(&longueur) || brut.chars().any(|c| c.is_alphabetic()) {
        return Err(Erreur::Entree(format!("numéro de téléphone non reconnu : {brut}")));
    }
    Ok(n)
}

fn par_deux(s: &str, sep: &str) -> String {
    s.as_bytes().chunks(2).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(sep)
}

/// Les écritures sous lesquelles un numéro apparaît sur le web, la plus courante d'abord.
pub fn ecritures(numero: &str) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(local) = numero.strip_prefix("+687") {
        v.push(format!("+687 {}", par_deux(local, " ")));
        v.push(par_deux(local, " "));
        v.push(par_deux(local, "."));
        v.push(local.to_string());
    } else if let Some(local) = numero.strip_prefix("+33") {
        let national = format!("0{local}");
        v.push(par_deux(&national, " "));
        v.push(national.clone());
        v.push(par_deux(&national, "."));
        v.push(format!("+33 {} {}", &local[..1], par_deux(&local[1..], " ")));
    } else {
        v.push(numero.to_string());
    }
    v.dedup();
    v
}

/// Écriture lisible : la première des écritures.
pub fn lisible(numero: &str) -> String {
    ecritures(numero).into_iter().next().unwrap_or_default()
}

/// Numéro masqué pour le journal : indicatif et deux derniers chiffres seulement.
pub fn masquer(numero: &str) -> String {
    let fin: String = numero.chars().rev().take(2).collect::<Vec<_>>().into_iter().rev().collect();
    let indicatif = if numero.starts_with("+687") {
        "+687"
    } else if numero.starts_with("+33") {
        "+33"
    } else {
        "+"
    };
    format!("{indicatif} •• •• {fin}")
}

/// Nettoie la liste du profil : format international, nature connue, sans doublon, plafonnée.
pub fn valider(liste: Vec<Telephone>, territoire: &str) -> Result<Vec<Telephone>, Erreur> {
    let mut v: Vec<Telephone> = Vec::new();
    for t in liste {
        if t.numero.trim().is_empty() {
            continue;
        }
        let numero = normaliser(&t.numero, territoire)?;
        let nature = if NATURES.iter().any(|(id, _)| *id == t.nature) { t.nature } else { "mien".into() };
        if !v.iter().any(|x| x.numero == numero) {
            v.push(Telephone { numero, nature });
        }
    }
    if v.len() > MAX_TELEPHONES {
        return Err(Erreur::Refus(format!("{MAX_TELEPHONES} numéros au plus dans le profil")));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saisies_reconnues() {
        assert_eq!(normaliser("12 34 56", "nc").unwrap(), "+687123456");
        assert_eq!(normaliser("+687 12.34.56", "nc").unwrap(), "+687123456");
        assert_eq!(normaliser("00687123456", "nc").unwrap(), "+687123456");
        assert_eq!(normaliser("06 12 34 56 78", "nc").unwrap(), "+33612345678");
        assert_eq!(normaliser("612345678", "metropole").unwrap(), "+33612345678");
        assert!(normaliser("12345", "nc").is_err());
        assert!(normaliser("appelez-moi", "nc").is_err());
    }

    #[test]
    fn ecritures_courantes() {
        assert_eq!(ecritures("+687123456"), vec!["+687 12 34 56", "12 34 56", "12.34.56", "123456"]);
        assert_eq!(
            ecritures("+33612345678"),
            vec!["06 12 34 56 78", "0612345678", "06.12.34.56.78", "+33 6 12 34 56 78"]
        );
    }

    #[test]
    fn masque() {
        assert_eq!(masquer("+687123456"), "+687 •• •• 56");
        assert_eq!(masquer("+33612345678"), "+33 •• •• 78");
    }

    #[test]
    fn liste_validee() {
        let l = vec![
            Telephone { numero: "12 34 56".into(), nature: "mien".into() },
            Telephone { numero: "+687123456".into(), nature: "ancien".into() },
            Telephone { numero: "06 12 34 56 78".into(), nature: "pirate".into() },
            Telephone { numero: " ".into(), nature: String::new() },
        ];
        let v = valider(l, "nc").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].nature, "mien");
        let trop = (0..6).map(|i| Telephone { numero: format!("12345{i}"), nature: "mien".into() }).collect();
        assert!(valider(trop, "nc").is_err());
    }
}
