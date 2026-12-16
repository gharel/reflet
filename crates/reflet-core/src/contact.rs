//! À qui écrire (spec 013) : l'adresse que l'éditeur d'un site publie dans ses mentions légales, sa
//! page de confidentialité ou de contact. Cinq pages au plus, lues une fois, sur le site même.

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::moi::Profil;
use crate::reseau::{Autorisation, Client, SOURCE_PAGE};
use crate::veille::hote_public;
use crate::{Erreur, maintenant, site};

/// En plus de l'accueil.
const MAX_PAGES: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Contact {
    /// La plus indiquée d'abord, trois au plus.
    pub courriels: Vec<String>,
    /// Page de contact, quand le site en a une.
    pub formulaire: String,
    /// Page où la première adresse a été lue.
    pub source: String,
    pub le: String,
}

const VIE_PRIVEE: &[&str] =
    &["dpo", "dpd", "rgpd", "gdpr", "privacy", "cnil", "donnees", "confidentialite", "vieprivee"];
const ROLES: &[&str] = &[
    "contact",
    "info",
    "webmaster",
    "admin",
    "accueil",
    "secretariat",
    "secretaire",
    "support",
    "hello",
    "bonjour",
    "mairie",
    "legal",
    "juridique",
    "direction",
    "redaction",
    "communication",
    "administration",
];
/// Boîtes grand public, que les petits sites utilisent comme adresse de contact.
const BOITES: &[&str] = &[
    "gmail.com",
    "outlook.com",
    "outlook.fr",
    "hotmail.com",
    "hotmail.fr",
    "yahoo.com",
    "yahoo.fr",
    "orange.fr",
    "free.fr",
    "laposte.net",
    "lagoon.nc",
    "mls.nc",
    "canl.nc",
    "nautile.nc",
    "icloud.com",
    "proton.me",
];
const CONTACT: u8 = 2;
/// Note d'une adresse de service.
const ROLE: u8 = 4;

/// Intérêt d'un lien pour trouver à qui écrire ; 0 s'il n'en a pas.
fn interet(texte: &str, adresse: &str) -> u8 {
    let a = adresse.to_lowercase();
    let un = |mots: &[&str]| mots.iter().any(|m| texte.contains(m) || a.contains(m));
    if un(&["confidentialit", "données personnelles", "donnees-personnelles", "privacy", "rgpd", "gdpr", "vie privée"])
    {
        4
    } else if un(&["mentions l", "mentions-l", "mentions_l", "legal-notice", "legal notice", "imprint"]) {
        3
    } else if un(&["contact"]) {
        CONTACT
    } else if un(&["cgu", "conditions-generales", "conditions générales", "a-propos", "à propos"]) {
        1
    } else {
        0
    }
}

/// Adresses de courriel écrites dans une page, liens `mailto:` compris.
fn adresses(html: &str) -> Vec<String> {
    let Ok(re) = Regex::new(r"(?i)\b[a-z0-9._%+\-]{1,64}@[a-z0-9.\-]{1,100}\.[a-z]{2,12}\b") else {
        return Vec::new();
    };
    let mut texte = site::texte_brut(html);
    if let Ok(lien) = Regex::new(r#"(?i)mailto:([^"'?>\s]+)"#) {
        for c in lien.captures_iter(html) {
            texte.push(' ');
            texte.push_str(&c[1].replace("%40", "@"));
        }
    }
    let mut v: Vec<String> = Vec::new();
    for m in re.find_iter(&texte) {
        let a = m.as_str().to_lowercase();
        if !v.contains(&a) {
            v.push(a);
        }
    }
    v
}

/// Note d'une adresse pour un hôte ; `None` : à ne pas proposer (hébergeur, prestataire).
fn note(adresse: &str, hote: &str) -> Option<u8> {
    let (local, domaine) = adresse.split_once('@')?;
    let racine = |h: &str| psl::domain_str(h).unwrap_or(h).to_string();
    let maison = racine(domaine) == racine(hote);
    if !maison && !BOITES.contains(&domaine) {
        return None;
    }
    let mot = |liste: &[&str]| local.split(['.', '-', '_']).any(|x| liste.contains(&x));
    let role = if mot(VIE_PRIVEE) {
        8
    } else if mot(ROLES) {
        ROLE
    } else {
        0
    };
    Some(role + u8::from(maison) * 2)
}

async fn lire(client: &Client, adresse: &str, autorisation: &Autorisation) -> Result<(String, String), Erreur> {
    let r = client.get(SOURCE_PAGE, adresse, &[("accept", "text/html")], autorisation).await?;
    if r.statut == 200 {
        Ok((r.adresse_finale, r.corps))
    } else {
        Err(Erreur::Statut { origine: "Le site".into(), statut: r.statut })
    }
}

/// Trouve le contact du site qui publie `adresse`.
pub async fn chercher(client: &Client, p: &Profil, adresse: &str) -> Result<Contact, Erreur> {
    let hote =
        hote_public(adresse).ok_or_else(|| Erreur::Entree("cette adresse n’est pas celle d’un site public".into()))?;
    let nu = hote.strip_prefix("www.").unwrap_or(&hote).to_string();
    let autorisation = Autorisation::avec([hote.clone(), nu.clone(), format!("www.{nu}")]);
    let (base, accueil) = match lire(client, &format!("https://{hote}/"), &autorisation).await {
        Ok(x) => x,
        // Site sans HTTPS.
        Err(Erreur::Reseau(_)) => lire(client, &format!("http://{hote}/"), &autorisation).await?,
        Err(e) => return Err(e),
    };
    let mut pistes: Vec<(u8, String)> = Vec::new();
    for (texte, u) in site::liens(&accueil, &base) {
        let n = interet(&texte, u.as_str());
        let du_site = u.host_str().is_some_and(|h| autorisation.hotes.iter().any(|x| x == h));
        if n > 0 && du_site && !pistes.iter().any(|(_, a)| a == u.as_str()) {
            pistes.push((n, u.to_string()));
        }
    }
    let formulaire = pistes.iter().find(|(n, _)| *n == CONTACT).map(|(_, a)| a.clone()).unwrap_or_default();
    pistes.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    pistes.truncate(MAX_PAGES);
    let lues = futures::future::join_all(pistes.iter().map(|(_, a)| lire(client, a, &autorisation))).await;
    let mut notees: Vec<(u8, String, String)> = Vec::new();
    for (page, html) in lues.into_iter().flatten().chain([(base, accueil)]) {
        for a in adresses(&html) {
            if !p.courriels.contains(&a)
                && !notees.iter().any(|(_, x, _)| *x == a)
                && let Some(n) = note(&a, &hote)
            {
                notees.push((n, a, page.clone()));
            }
        }
    }
    notees.sort_by_key(|(n, ..)| std::cmp::Reverse(*n));
    // Une adresse de service suffit : pas besoin de celles des personnes.
    if notees.first().is_some_and(|(n, ..)| *n >= ROLE) {
        notees.retain(|(n, ..)| *n >= ROLE);
    }
    Ok(Contact {
        source: notees.first().map(|(.., s)| s.clone()).unwrap_or_default(),
        courriels: notees.into_iter().take(3).map(|(_, a, _)| a).collect(),
        formulaire,
        le: maintenant(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses_lues() {
        let h = r#"<a href="mailto:DPO%40club.example?subject=x">écrire</a> contact@club.example <script>a@b.example</script>"#;
        assert_eq!(adresses(h), ["contact@club.example", "dpo@club.example"]);
    }

    #[test]
    fn hebergeur_ecarte() {
        assert!(note("support@ovhcloud.com", "club.nc").is_none());
        assert!(note("contact@club.nc", "www.club.nc").is_some());
        let n = |a| note(a, "club.nc").unwrap();
        assert!(n("dpo@club.nc") > n("contact@club.nc") && n("contact@club.nc") > n("club.x@lagoon.nc"));
        assert!(n("informatique@club.nc") < n("info@club.nc"), "« info » compte comme un mot entier");
    }

    #[test]
    fn liens_utiles() {
        assert!(interet("mentions légales", "https://x.nc/a") > interet("contact", "https://x.nc/contact"));
        assert_eq!(interet("boutique", "https://x.nc/boutique"), 0);
    }
}
