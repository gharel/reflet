//! Fuites de données d'une adresse du profil (spec 002, ADR 0006) : deux services gratuits et sans
//! clé, qui se complètent. XposedOrNot reçoit l'adresse et détaille chaque fuite ; LeakCheck ne
//! reçoit qu'une empreinte tronquée et donne le nom et la date des siennes.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::reseau::Client;
use crate::{Erreur, maintenant};

pub const SOURCE_XON: &str = "XposedOrNot";
pub const SOURCE_LEAKCHECK: &str = "LeakCheck";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Fuite {
    pub courriel: String,
    pub nom: String,
    pub titre: String,
    pub domaine: String,
    /// « 2024 », « 2024-06 » ou « 2024-06-12 », selon ce que la source sait.
    pub date: String,
    pub donnees: Vec<String>,
    pub description: String,
    pub verifiee: bool,
    /// « a-traiter » ou « traitee ».
    pub etat: String,
    pub vue_le: String,
    pub source: String,
}

/// Classes de données des sources, en français.
pub fn traduire_classe(c: &str) -> String {
    match c {
        "Email addresses" => "Adresses de courriel",
        "Passwords" => "Mots de passe",
        "Usernames" => "Pseudos",
        "Names" => "Noms",
        "Phone numbers" => "Numéros de téléphone",
        "Physical addresses" => "Adresses postales",
        "Dates of birth" => "Dates de naissance",
        "IP addresses" => "Adresses IP",
        "Genders" => "Genres",
        "Geographic locations" => "Lieux",
        "Credit cards" | "Credit card details" | "Partial credit card data" => "Données de carte bancaire",
        "Bank account numbers" => "Numéros de compte bancaire",
        "Security questions and answers" => "Questions de sécurité",
        "Password hints" => "Indices de mot de passe",
        "Job titles" => "Postes",
        "Employers" => "Employeurs",
        "Social media profiles" => "Profils de réseaux sociaux",
        "Website activity" | "Website Activity" => "Activité sur le site",
        "Purchases" => "Achats",
        "Government issued IDs" | "Government IDs" | "Partial Government Issued IDs" => "Pièces d’identité",
        "Social security numbers" => "Numéros de sécurité sociale",
        "Auth tokens" | "Auth Tokens" => "Jetons de connexion",
        "Device information" => "Informations sur l’appareil",
        "Browser user agent details" => "Navigateur utilisé",
        "Private messages" | "Private Messages" => "Messages privés",
        "Instant messenger identities" => "Comptes de messagerie instantanée",
        "Photos" | "Profile Photos" => "Photos",
        "Nationalities" => "Nationalités",
        "Spoken languages" => "Langues",
        "Salutations" => "Civilités",
        "Account balances" => "Soldes de compte",
        "Financial Transactions" => "Opérations financières",
        "Licence Plates" => "Plaques d’immatriculation",
        autre => autre,
    }
    .to_string()
}

/// Nom réduit pour rapprocher deux sources : « Badoo.com » et « Badoo », « Canva-2019 » et « Canva ».
fn reduit(nom: &str) -> String {
    let n = nom.split('(').next().unwrap_or_default().trim().to_lowercase();
    let n = match n.rsplit_once(['-', ' ']) {
        Some((debut, fin)) if fin.len() == 4 && fin.chars().all(|c| c.is_ascii_digit()) => debut.to_string(),
        _ => n,
    };
    let n = n.strip_prefix("www.").unwrap_or(&n).to_string();
    let n = match n.rsplit_once('.') {
        Some((debut, fin)) if !debut.is_empty() && (2..=4).contains(&fin.len()) => debut.to_string(),
        _ => n,
    };
    n.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Deux descriptions de la même fuite : même adresse et même service, sans années contradictoires.
pub fn meme_fuite(a: &Fuite, b: &Fuite) -> bool {
    if a.courriel != b.courriel {
        return false;
    }
    if a.nom == b.nom {
        return true;
    }
    let annee = |f: &Fuite| f.date.get(..4).and_then(|x| x.parse::<i32>().ok());
    // Un an d'écart : une source date le vol, l'autre la publication.
    let compatibles = match (annee(a), annee(b)) {
        (Some(x), Some(y)) => (x - y).abs() <= 1,
        _ => true,
    };
    let cles = |f: &Fuite| [reduit(&f.nom), reduit(&f.domaine)];
    let cb = cles(b);
    compatibles && cles(a).iter().any(|x| !x.is_empty() && cb.contains(x))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Xon {
    #[serde(rename = "ExposedBreaches")]
    exposees: Option<XonListe>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct XonListe {
    breaches_details: Vec<XonFuite>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct XonFuite {
    breach: String,
    details: String,
    domain: String,
    verified: String,
    xposed_data: String,
    xposed_date: String,
}

fn lire_xon(courriel: &str, corps: &str) -> Result<Vec<Fuite>, Erreur> {
    let r: Xon = serde_json::from_str(corps).map_err(|e| Erreur::Format(format!("{SOURCE_XON} : {e}")))?;
    Ok(r.exposees
        .unwrap_or_default()
        .breaches_details
        .into_iter()
        .map(|b| Fuite {
            courriel: courriel.into(),
            titre: b.breach.clone(),
            nom: b.breach,
            domaine: b.domain,
            date: b.xposed_date,
            donnees: b.xposed_data.split(';').map(str::trim).filter(|s| !s.is_empty()).map(traduire_classe).collect(),
            description: b.details,
            verifiee: b.verified == "Yes",
            etat: "a-traiter".into(),
            vue_le: maintenant(),
            source: SOURCE_XON.into(),
        })
        .collect())
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LeakCheck {
    success: bool,
    error: String,
    sources: Vec<LeakSource>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct LeakSource {
    name: String,
    date: String,
}

fn lire_leakcheck(courriel: &str, corps: &str) -> Result<Vec<Fuite>, Erreur> {
    let r: LeakCheck = serde_json::from_str(corps).map_err(|e| Erreur::Format(format!("{SOURCE_LEAKCHECK} : {e}")))?;
    if !r.success && !r.error.eq_ignore_ascii_case("not found") {
        return Err(Erreur::Refus(format!("{SOURCE_LEAKCHECK} : {}", r.error)));
    }
    Ok(r.sources
        .into_iter()
        .filter(|s| !s.name.is_empty())
        .map(|s| Fuite {
            courriel: courriel.into(),
            domaine: if s.name.contains('.') && !s.name.contains(' ') { s.name.to_lowercase() } else { String::new() },
            titre: s.name.clone(),
            nom: s.name,
            date: s.date,
            etat: "a-traiter".into(),
            vue_le: maintenant(),
            source: SOURCE_LEAKCHECK.into(),
            ..Default::default()
        })
        .collect())
}

/// Empreinte acceptée par LeakCheck : SHA-256 de l'adresse, 24 premiers caractères.
fn empreinte(courriel: &str) -> String {
    hex::encode(Sha256::digest(courriel.trim().to_lowercase().as_bytes()))[..24].to_string()
}

/// Les fuites de la première liste, puis celles de la seconde qu'elle ne connaît pas.
fn fusionner(mut a: Vec<Fuite>, b: Vec<Fuite>) -> Vec<Fuite> {
    for f in b {
        if !a.iter().any(|x| meme_fuite(x, &f)) {
            a.push(f);
        }
    }
    a
}

async fn demander(client: &Client, source: &str, adresse: &str) -> Result<String, Erreur> {
    let r = client.get(source, adresse, &[("accept", "application/json")], &Default::default()).await?;
    match r.statut {
        // XposedOrNot documente aussi 404 pour « rien trouvé ».
        200 | 404 => Ok(r.corps),
        429 => Err(Erreur::Refus(format!("{source} : trop de vérifications, réessayez dans une heure"))),
        s => Err(Erreur::Statut { origine: source.into(), statut: s }),
    }
}

/// Interroge les deux services. Si l'un échoue, rend ce que l'autre sait, avec un avertissement.
pub async fn chercher(client: &Client, courriel: &str) -> Result<(Vec<Fuite>, String), Erreur> {
    let q: String = url::form_urlencoded::byte_serialize(courriel.as_bytes()).collect();
    let xon = format!("https://api.xposedornot.com/v1/breach-analytics?email={q}");
    let leak = format!("https://leakcheck.io/api/public?check={}", empreinte(courriel));
    let (x, l) = futures::join!(demander(client, SOURCE_XON, &xon), demander(client, SOURCE_LEAKCHECK, &leak));
    reunir(x.and_then(|c| lire_xon(courriel, &c)), l.and_then(|c| lire_leakcheck(courriel, &c)))
}

fn reunir(x: Result<Vec<Fuite>, Erreur>, l: Result<Vec<Fuite>, Erreur>) -> Result<(Vec<Fuite>, String), Erreur> {
    match (x, l) {
        (Ok(a), Ok(b)) => Ok((fusionner(a, b), String::new())),
        (Ok(a), Err(e)) => Ok((a, format!("vérification partielle ({e})"))),
        (Err(e), Ok(b)) => Ok((b, format!("vérification partielle ({e})"))),
        (Err(a), Err(b)) => Err(Erreur::Refus(format!("{a} ; {b}"))),
    }
}

/// Ajoute les fuites nouvelles à celles déjà connues ; rend leur nombre.
pub fn ajouter(connues: &mut Vec<Fuite>, trouvees: Vec<Fuite>) -> usize {
    let avant = connues.len();
    for f in trouvees {
        if !connues.iter().any(|x| meme_fuite(x, &f)) {
            connues.push(f);
        }
    }
    connues.len() - avant
}

#[cfg(test)]
mod tests {
    use super::*;

    const XON: &str = r#"{"BreachMetrics":{},"ExposedBreaches":{"breaches_details":[
        {"breach":"Doordash-2026","details":"DoorDash, an online food platform.","domain":"doordash.com","verified":"Yes",
         "xposed_data":"Email addresses;Names;Passwords;","xposed_date":"2026","xposed_records":6898474}]},"PastesSummary":{"cnt":0}}"#;
    const LC: &str = r#"{"success":true,"found":3,"fields":["password"],"sources":[
        {"name":"Doordash.com","date":"2025-11"},{"name":"Badoo.com","date":"2013-07"},{"name":"Zacks.com (2024)","date":"2024-06"}]}"#;

    #[test]
    fn lit_et_fusionne() {
        let x = lire_xon("a@x.nc", XON).unwrap();
        assert_eq!(x[0].donnees, ["Adresses de courriel", "Noms", "Mots de passe"]);
        assert!(x[0].verifiee);
        let l = lire_leakcheck("a@x.nc", LC).unwrap();
        assert_eq!(l.len(), 3);
        let (tout, avis) = reunir(Ok(x), Ok(l)).unwrap();
        assert_eq!(
            tout.iter().map(|f| f.nom.as_str()).collect::<Vec<_>>(),
            ["Doordash-2026", "Badoo.com", "Zacks.com (2024)"]
        );
        assert!(avis.is_empty());
    }

    #[test]
    fn rien_trouve() {
        let vide = r#"{"BreachMetrics":null,"BreachesSummary":{"site":""},"ExposedBreaches":null}"#;
        assert!(lire_xon("a@x.nc", vide).unwrap().is_empty());
        assert!(lire_xon("a@x.nc", r#"{"Error":"Not found","email":null}"#).unwrap().is_empty());
        assert!(lire_leakcheck("a@x.nc", r#"{"success": false, "error": "Not found"}"#).unwrap().is_empty());
        assert!(lire_leakcheck("a@x.nc", r#"{"success": false, "error": "Too many requests"}"#).is_err());
    }

    #[test]
    fn une_source_en_panne() {
        let (f, avis) = reunir(Err(Erreur::Reseau("délai dépassé".into())), lire_leakcheck("a@x.nc", LC)).unwrap();
        assert_eq!(f.len(), 3);
        assert!(avis.contains("partielle"));
        assert!(reunir(Err(Erreur::Reseau("a".into())), Err(Erreur::Reseau("b".into()))).is_err());
    }

    #[test]
    fn meme_service_deux_fuites() {
        let f = |nom: &str, date: &str| Fuite {
            courriel: "a@x.nc".into(),
            nom: nom.into(),
            date: date.into(),
            ..Default::default()
        };
        assert!(meme_fuite(&f("Canva-2019", "2019"), &f("Canva.com", "2019-05")));
        assert!(!meme_fuite(&f("Twitter-2016", "2016"), &f("Twitter.com", "2023-01")));
        let mut connues = vec![f("Canva-2019", "2019")];
        assert_eq!(ajouter(&mut connues, vec![f("Canva.com", "2019-05"), f("Deezer.com", "2019-04")]), 1);
    }

    #[test]
    fn empreinte_tronquee() {
        assert_eq!(empreinte(" Test@Example.com "), "973dfe463ec85785f5f95af5");
    }
}
