//! Numéros de téléphone du profil (spec 010, ADR 0004) : format international, écritures
//! courantes pour les recherches guidées, version masquée pour le journal.

use std::ops::Range;

use regex::Regex;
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
        v.push(format!("+687{local}"));
        v.push(par_deux(local, "-"));
        if local.len() == 6 {
            v.push(format!("{} {}", &local[..3], &local[3..]));
        }
    } else if let Some(local) = numero.strip_prefix("+33") {
        let national = format!("0{local}");
        v.push(par_deux(&national, " "));
        v.push(national.clone());
        v.push(par_deux(&national, "."));
        v.push(format!("+33 {} {}", &local[..1], par_deux(&local[1..], " ")));
        v.push(format!("+33{local}"));
        v.push(par_deux(&national, "-"));
    } else {
        v.push(numero.to_string());
    }
    v.dedup();
    v
}

/// Un numéro de téléphone repéré dans un texte.
#[derive(Debug, Clone, PartialEq)]
pub struct Repere {
    pub place: Range<usize>,
    /// Format international.
    pub numero: String,
    /// Écrit comme un numéro, ou annoncé par « tél », « mobile »… ; sinon ce peut être une date, un montant.
    pub sur: bool,
}

/// Les numéros d'un texte, quelle que soit leur écriture : `+687123456`, `12.34.56`, `12-34-56`,
/// `00 687 12 34 56`, `+33 (0)6 12 34 56 78`…
pub fn reperer(texte: &str) -> Vec<Repere> {
    let (Ok(re), Ok(annonce)) = (
        Regex::new(
            r"(?x)
            (?:\+|\b00)\ ?\d{1,3}(?:[\ .\-/]?\(?\d\)?)(?:[\ .\-/]?\d){5,10}\b
            | \b0(?:[\ .\-/]?\d){9}\b
            | \b687[\ .\-]?\d{6}\b
            | \b\d{2}[\ .\-/]\d{2}[\ .\-/]\d{2}\b
            | \b\d{3}[\ .\-]\d{3}\b
            | \b\d{6}\b",
        ),
        Regex::new(
            r"(?i)(?:t[ée]l|phone|mobile|\bmob\b|portable|\bport\b|\bgsm\b|contact|appel|joindre|fax|☎|📞)[^\d]{0,15}$",
        ),
    ) else {
        return Vec::new();
    };
    re.find_iter(texte)
        .map(|m| {
            let brut = m.as_str();
            let d: String = brut.chars().filter(char::is_ascii_digit).collect();
            let international = brut.starts_with('+') || brut.starts_with("00");
            let nu = if brut.starts_with("00") { &d[2..] } else { d.as_str() };
            let numero = if international {
                // « +33 (0)6 » : le zéro ne se compose pas.
                nu.strip_prefix("330").map_or_else(|| format!("+{nu}"), |r| format!("+33{r}"))
            } else if d.len() == 6 {
                format!("+687{d}")
            } else if d.len() == 9 {
                format!("+{d}")
            } else {
                format!("+33{}", &d[1..])
            };
            let paire = |i: usize| d.get(i..i + 2).and_then(|x| x.parse::<u8>().ok()).unwrap_or(0);
            let date = (1..=31).contains(&paire(0)) && (1..=12).contains(&paire(2));
            let par_paires = brut.len() == 8 && !brut.contains('/');
            let sur = international || d.len() > 6 || (par_paires && !date) || {
                let mut debut = m.start().saturating_sub(40);
                while !texte.is_char_boundary(debut) {
                    debut += 1;
                }
                annonce.is_match(&texte[debut..m.start()])
            };
            Repere { place: m.range(), numero, sur }
        })
        .collect()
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
        assert_eq!(
            ecritures("+687123456"),
            vec!["+687 12 34 56", "12 34 56", "12.34.56", "123456", "+687123456", "12-34-56", "123 456"]
        );
        assert_eq!(
            ecritures("+33612345678"),
            vec![
                "06 12 34 56 78",
                "0612345678",
                "06.12.34.56.78",
                "+33 6 12 34 56 78",
                "+33612345678",
                "06-12-34-56-78"
            ]
        );
    }

    #[test]
    fn toutes_les_ecritures_reperees() {
        for t in [
            "+687 123456",
            "+687123456",
            "+687 12 34 56",
            "+687.12.34.56",
            "+687-12-34-56",
            "00687123456",
            "00 687 12 34 56",
            "(687) 12 34 56",
            "(+687) 12.34.56",
            "687 12 34 56",
            "687123456",
            "123456",
            "12 34 56",
            "12.34.56",
            "12-34-56",
            "12/34/56",
            "123 456",
            "123.456",
        ] {
            let r = reperer(&format!("Contact : {t}, merci"));
            assert!(r.iter().any(|x| x.numero == "+687123456" && x.sur), "{t} : {r:?}");
        }
        for t in [
            "06 12 34 56 78",
            "0612345678",
            "06.12.34.56.78",
            "06-12-34-56-78",
            "06/12/34/56/78",
            "0612 345 678",
            "+33612345678",
            "+33 6 12 34 56 78",
            "+33 (0)6 12 34 56 78",
            "0033 6 12 34 56 78",
        ] {
            assert_eq!(reperer(t).first().map(|x| x.numero.as_str()), Some("+33612345678"), "{t}");
        }
        // Dates, montants et références ne passent pas pour des numéros.
        for t in ["le 16.12.26", "150 000 F", "dossier 123456", "16/12/2026", "2026-12-16"] {
            assert!(reperer(t).iter().all(|x| !x.sur), "{t}");
        }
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
