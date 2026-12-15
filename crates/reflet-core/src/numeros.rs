//! Reconnaître ce que l'utilisateur tape dans la recherche : RIDET, SIREN, SIRET, domaine,
//! adresse de site, adresse de courriel ou nom de société.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "valeur", rename_all = "kebab-case")]
pub enum Requete {
    /// RIDET : 7 chiffres (entreprise), suivis ou non des 3 chiffres de l'établissement.
    Ridet {
        entreprise: String,
        etablissement: Option<String>,
    },
    Siren(String),
    Siret(String),
    Domaine(String),
    Courriel(String),
    /// En-têtes complets d'un message.
    EnTetes(String),
    Nom(String),
}

/// Clé de Luhn ; La Poste (SIREN 356000000) a sa propre règle pour ses SIRET.
pub fn luhn(chiffres: &str) -> bool {
    if chiffres.is_empty() || !chiffres.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let somme: u32 = chiffres
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| {
            let d = u32::from(b - b'0');
            if i % 2 == 1 {
                let x = d * 2;
                if x > 9 { x - 9 } else { x }
            } else {
                d
            }
        })
        .sum();
    somme.is_multiple_of(10)
}

pub fn siren_valide(s: &str) -> bool {
    s.len() == 9 && luhn(s)
}

pub fn siret_valide(s: &str) -> bool {
    if s.len() != 14 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if luhn(s) {
        return true;
    }
    // La Poste : la somme des chiffres de ses SIRET est un multiple de 5.
    s.starts_with("356000000") && s.bytes().map(|b| u32::from(b - b'0')).sum::<u32>().is_multiple_of(5)
}

/// Domaine enregistrable (`www.boutique.exemple.nc` → `exemple.nc`) ; `None` si ce n'est pas un nom de domaine.
pub fn domaine_enregistrable(hote: &str) -> Option<String> {
    let hote = hote.trim().trim_end_matches('.').to_ascii_lowercase();
    if hote.is_empty() || !hote.contains('.') || hote.contains(' ') {
        return None;
    }
    if !hote.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.') {
        return None;
    }
    let d = psl::domain(hote.as_bytes())?;
    if !d.suffix().is_known() {
        return None;
    }
    std::str::from_utf8(d.as_bytes()).ok().map(str::to_string)
}

pub fn reconnaitre(saisie: &str) -> Requete {
    let brut = saisie.trim();
    if brut.lines().count() > 3 && brut.to_ascii_lowercase().contains("received:") {
        return Requete::EnTetes(brut.to_string());
    }
    let compact: String = brut.chars().filter(|c| !c.is_whitespace() && *c != '.' && *c != '-').collect();
    if compact.bytes().all(|b| b.is_ascii_digit()) && !compact.is_empty() {
        match compact.len() {
            7 => return Requete::Ridet { entreprise: compact, etablissement: None },
            10 => {
                return Requete::Ridet {
                    entreprise: compact[..7].to_string(),
                    etablissement: Some(compact[7..].to_string()),
                };
            }
            9 => return Requete::Siren(compact),
            14 => return Requete::Siret(compact),
            _ => {}
        }
    }
    if let Some((local, dom)) = brut.rsplit_once('@')
        && !local.is_empty()
        && !brut.contains(' ')
        && domaine_enregistrable(dom).is_some()
    {
        return Requete::Courriel(brut.to_ascii_lowercase());
    }
    let sans_schema = brut
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default();
    if let Some(d) = domaine_enregistrable(sans_schema) {
        return Requete::Domaine(d);
    }
    Requete::Nom(brut.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siren_et_siret() {
        assert!(siren_valide("356000000"));
        assert!(siren_valide("552100554"));
        assert!(!siren_valide("552100555"));
        assert!(siret_valide("35600000000048"));
        assert!(siret_valide("55210055400013"));
        assert!(!siret_valide("55210055400014"));
    }

    #[test]
    fn reconnaissance() {
        assert_eq!(reconnaitre("1 234 567"), Requete::Ridet { entreprise: "1234567".into(), etablissement: None });
        assert_eq!(
            reconnaitre("1 234 567.001"),
            Requete::Ridet { entreprise: "1234567".into(), etablissement: Some("001".into()) }
        );
        assert_eq!(reconnaitre("552 100 554"), Requete::Siren("552100554".into()));
        assert_eq!(reconnaitre("https://www.opt.nc/particuliers"), Requete::Domaine("opt.nc".into()));
        assert_eq!(reconnaitre("Contact@Exemple.fr"), Requete::Courriel("contact@exemple.fr".into()));
        assert_eq!(reconnaitre("Boulangerie du port"), Requete::Nom("Boulangerie du port".into()));
        assert_eq!(reconnaitre("www.boutique.co.uk"), Requete::Domaine("boutique.co.uk".into()));
    }
}
