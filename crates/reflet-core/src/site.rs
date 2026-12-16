//! Le site d'un domaine (spec 006) : HTTPS et redirections, certificat présenté, en-têtes de
//! sécurité, mentions légales et numéros d'entreprise qu'elles citent. Lecture passive : la page
//! d'accueil et la page de mentions légales, rien d'autre.

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::constats::{Constat, Niveau, jours_depuis, trier};
use crate::entreprise::date_fr;
use crate::numeros::{siren_valide, siret_valide};
use crate::reseau::{Autorisation, Client, Reponse};
use crate::{Erreur, maintenant};

pub const SOURCE_SITE: &str = "Site analysé";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CertificatSite {
    pub emetteur: String,
    pub sujet: String,
    pub debut: String,
    pub fin: String,
    pub noms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EnTete {
    pub nom: String,
    pub present: bool,
    pub valeur: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NumeroCite {
    /// « ridet », « siren », « siret ».
    pub genre: String,
    pub valeur: String,
    pub valide: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Site {
    pub adresse: String,
    pub adresse_finale: String,
    pub statut: u16,
    pub https: bool,
    /// `http://` renvoie vers `https://`.
    pub http_redirige: Option<bool>,
    pub redirection_externe: String,
    pub titre: String,
    pub certificat: Option<CertificatSite>,
    pub en_tetes: Vec<EnTete>,
    pub mentions_legales: String,
    pub numeros: Vec<NumeroCite>,
    pub constats: Vec<Constat>,
    pub lu_le: String,
}

pub fn lire_certificat(der: &[u8]) -> Option<CertificatSite> {
    use x509_parser::prelude::*;
    let (_, c) = X509Certificate::from_der(der).ok()?;
    let cn = |n: &X509Name| {
        n.iter_organization()
            .next()
            .or_else(|| n.iter_common_name().next())
            .and_then(|a| a.as_str().ok())
            .unwrap_or_default()
            .to_string()
    };
    let noms = c
        .subject_alternative_name()
        .ok()
        .flatten()
        .map(|san| {
            san.value
                .general_names
                .iter()
                .filter_map(|g| if let GeneralName::DNSName(d) = g { Some((*d).to_string()) } else { None })
                .take(30)
                .collect()
        })
        .unwrap_or_default();
    let date = |t: ASN1Time| {
        chrono::DateTime::from_timestamp(t.timestamp(), 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
    };
    Some(CertificatSite {
        emetteur: cn(c.issuer()),
        sujet: c.subject().iter_common_name().next().and_then(|a| a.as_str().ok()).unwrap_or_default().to_string(),
        debut: date(c.validity().not_before),
        fin: date(c.validity().not_after),
        noms,
    })
}

fn en_tetes(r: &Reponse) -> Vec<EnTete> {
    [
        ("Strict-Transport-Security", "Oblige le navigateur à toujours passer en HTTPS"),
        ("Content-Security-Policy", "Limite les scripts que la page peut charger"),
        ("X-Content-Type-Options", "Empêche le navigateur de deviner le type d’un fichier"),
        ("Referrer-Policy", "Limite ce que les autres sites apprennent de votre visite"),
        ("X-Frame-Options", "Empêche d’afficher le site dans le cadre d’un autre (détournement de clic)"),
    ]
    .iter()
    .map(|(nom, role)| {
        let valeur = r.entete(nom).unwrap_or_default().to_string();
        let present = !valeur.is_empty()
            || (*nom == "X-Frame-Options"
                && r.entete("Content-Security-Policy").is_some_and(|c| c.contains("frame-ancestors")));
        EnTete {
            nom: (*nom).to_string(),
            present,
            valeur: valeur.chars().take(200).collect(),
            role: (*role).to_string(),
        }
    })
    .collect()
}

/// Titre de la page.
pub fn titre(html: &str) -> String {
    Regex::new(r"(?is)<title[^>]*>(.*?)</title>")
        .ok()
        .and_then(|r| r.captures(html))
        .and_then(|c| c.get(1))
        .map(|m| decoder(m.as_str()).split_whitespace().collect::<Vec<_>>().join(" "))
        .map(|s| s.chars().take(150).collect())
        .unwrap_or_default()
}

fn decoder(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&#39;", "’")
        .replace("&rsquo;", "’")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&eacute;", "é")
        .replace("&egrave;", "è")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Les liens d'une page : texte sans balises, en minuscules, et adresse complète.
pub fn liens(html: &str, base: &str) -> Vec<(String, url::Url)> {
    let Ok(re) = Regex::new(r#"(?is)<a\s[^>]*href\s*=\s*["']([^"'#]+)["'][^>]*>(.*?)</a>"#) else { return Vec::new() };
    let Ok(base) = url::Url::parse(base) else { return Vec::new() };
    re.captures_iter(html)
        .filter_map(|c| {
            let texte = texte_brut(&c[2]).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
            Some((texte, base.join(&decoder(c[1].trim())).ok()?))
        })
        .collect()
}

/// Lien vers les mentions légales, s'il y en a un sur la page.
pub fn lien_mentions(html: &str, base: &str) -> Option<String> {
    let mut meilleurs: Vec<(u8, String)> = Vec::new();
    for (texte, u) in liens(html, base) {
        let h = u.as_str().to_lowercase();
        let score = if texte.contains("mentions l") || h.contains("mentions-legales") || h.contains("mentions_legales")
        {
            3
        } else if h.contains("mentions")
            || texte.contains("legal notice")
            || h.contains("legal-notice")
            || h.contains("imprint")
        {
            2
        } else if texte.contains("cgv") || texte.contains("conditions générales") || h.contains("cgv") {
            1
        } else {
            0
        };
        if score > 0 {
            meilleurs.push((score, u.to_string()));
        }
    }
    meilleurs.sort_by_key(|m| std::cmp::Reverse(m.0));
    meilleurs.into_iter().next().map(|(_, u)| u)
}

/// Texte sans balises.
pub fn texte_brut(html: &str) -> String {
    let sans_script = Regex::new(r"(?is)<(script|style)[^>]*>.*?</(script|style)>")
        .map(|r| r.replace_all(html, " ").into_owned())
        .unwrap_or_else(|_| html.to_string());
    let sans_balises =
        Regex::new(r"<[^>]+>").map(|r| r.replace_all(&sans_script, " ").into_owned()).unwrap_or(sans_script);
    decoder(&sans_balises).replace('\u{a0}', " ")
}

/// Numéros RIDET, SIREN et SIRET cités près de leur intitulé.
pub fn numeros_cites(texte: &str) -> Vec<NumeroCite> {
    let mut sortie: Vec<NumeroCite> = Vec::new();
    let mut ajouter = |genre: &str, valeur: String, valide: bool| {
        if !sortie.iter().any(|n| n.valeur == valeur) {
            sortie.push(NumeroCite { genre: genre.into(), valeur, valide });
        }
    };
    if let Ok(re) = Regex::new(r"(?i)\b(?:siret|siren|rcs|r\.c\.s\.?)[^0-9]{0,40}((?:\d[\s.]?){9}(?:(?:\d[\s.]?){5})?)")
    {
        for c in re.captures_iter(texte) {
            let n: String = c[1].chars().filter(char::is_ascii_digit).collect();
            match n.len() {
                14 => {
                    let v = siret_valide(&n);
                    ajouter("siret", n, v);
                }
                9 => {
                    let v = siren_valide(&n);
                    ajouter("siren", n, v);
                }
                _ => {}
            }
        }
    }
    if let Ok(re) = Regex::new(r"(?i)\b(?:ridet|rid)\b[^0-9]{0,30}((?:\d[\s.]?){6}\d)") {
        for c in re.captures_iter(texte) {
            let n: String = c[1].chars().filter(char::is_ascii_digit).collect();
            if n.len() == 7 {
                ajouter("ridet", n, true);
            }
        }
    }
    // Registre du commerce de Nouméa : « RCS Nouméa B 132 720 » correspond au RIDET 0132720.
    if let Ok(re) =
        Regex::new(r"(?i)\bR\.?C\.?S\.?\s+(?:de\s+)?Noum[ée]a[^0-9]{0,40}?[AB]\s?[.]?\s?((?:\d[\s.]?){5,6}\d)")
    {
        for c in re.captures_iter(texte) {
            let n: String = c[1].chars().filter(char::is_ascii_digit).collect();
            if n.len() <= 7 {
                ajouter("ridet", format!("{n:0>7}"), true);
            }
        }
    }
    sortie
}

pub async fn analyser(client: &Client, domaine: &str) -> Result<Site, Erreur> {
    let autorisation = Autorisation::avec([domaine.to_string(), format!("www.{domaine}")]);
    let adresse = format!("https://{domaine}/");
    let mut site = Site { adresse: adresse.clone(), lu_le: maintenant(), ..Default::default() };
    let premiere = match client.get(SOURCE_SITE, &adresse, &[("accept", "text/html")], &autorisation).await {
        Ok(r) => Some(r),
        Err(Erreur::Redirection { vers }) => {
            site.redirection_externe = vers;
            None
        }
        Err(_) => {
            let www = format!("https://www.{domaine}/");
            match client.get(SOURCE_SITE, &www, &[("accept", "text/html")], &autorisation).await {
                Ok(r) => Some(r),
                Err(Erreur::Redirection { vers }) => {
                    site.redirection_externe = vers;
                    None
                }
                Err(e) => {
                    site.constats = vec![Constat::nouveau(
                        Niveau::ASurveiller,
                        "Site injoignable en HTTPS",
                        format!("{e}"),
                        SOURCE_SITE,
                    )];
                    return Ok(site);
                }
            }
        }
    };
    if let Some(r) = premiere {
        site.statut = r.statut;
        site.adresse_finale = r.adresse_finale.clone();
        site.https = r.adresse_finale.starts_with("https://");
        site.certificat = r.certificat.as_deref().and_then(lire_certificat);
        site.en_tetes = en_tetes(&r);
        site.titre = titre(&r.corps);
        let mut textes = String::new();
        if let Some(lien) = lien_mentions(&r.corps, &r.adresse_finale) {
            let hote = url::Url::parse(&lien).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
            if autorisation.permet(&hote) {
                site.mentions_legales = lien.clone();
                if let Ok(m) = client.get(SOURCE_SITE, &lien, &[("accept", "text/html")], &autorisation).await {
                    textes.push_str(&texte_brut(&m.corps));
                }
            }
        }
        textes.push(' ');
        textes.push_str(&texte_brut(&r.corps));
        site.numeros = numeros_cites(&textes);
    }
    let http = format!("http://{domaine}/");
    site.http_redirige = match client.get(SOURCE_SITE, &http, &[], &autorisation).await {
        Ok(r) => Some(r.adresse_finale.starts_with("https://")),
        Err(Erreur::Redirection { vers }) => Some(vers.starts_with("https://")),
        Err(_) => None,
    };
    site.constats = constats_site(&site);
    Ok(site)
}

pub fn constats_site(s: &Site) -> Vec<Constat> {
    let mut c = Vec::new();
    if !s.redirection_externe.is_empty() {
        c.push(Constat::nouveau(
            Niveau::ASurveiller,
            "Le site renvoie vers un autre domaine",
            format!("Redirection vers {} : Reflet ne la suit pas. Vérifiez ce domaine à part.", s.redirection_externe),
            SOURCE_SITE,
        ));
    }
    if let Some(cert) = &s.certificat
        && let Some(j) = jours_depuis(&cert.fin).map(|j| -j)
        && j < 15
    {
        c.push(Constat::nouveau(
            Niveau::ATraiter,
            if j < 0 { "Certificat expiré".to_string() } else { format!("Certificat expirant dans {j} jours") },
            format!("Valide jusqu’au {}.", date_fr(&cert.fin)),
            SOURCE_SITE,
        ));
    }
    if s.http_redirige == Some(false) {
        c.push(Constat::nouveau(
            Niveau::ASurveiller,
            "La version non chiffrée du site reste ouverte",
            "http:// ne renvoie pas vers https:// : une saisie peut partir en clair.",
            SOURCE_SITE,
        ));
    }
    if s.statut > 0 {
        if s.mentions_legales.is_empty() {
            c.push(Constat::nouveau(
                Niveau::ASurveiller,
                "Pas de lien vers des mentions légales",
                "La page d’accueil n’a pas de lien « Mentions légales ». Un site marchand doit dire qui l’édite.",
                SOURCE_SITE,
            ));
        }
        if s.numeros.is_empty() {
            c.push(Constat::nouveau(
                Niveau::ASurveiller,
                "Aucun numéro d’entreprise cité",
                "Ni RIDET, ni SIREN, ni SIRET trouvé sur l’accueil ou les mentions légales.",
                SOURCE_SITE,
            ));
        }
        for n in s.numeros.iter().filter(|n| !n.valide) {
            c.push(Constat::nouveau(
                Niveau::ATraiter,
                format!("Numéro {} faux : {}", n.genre.to_uppercase(), n.valeur),
                "La clé de contrôle du numéro cité est fausse : erreur de frappe ou numéro inventé.",
                SOURCE_SITE,
            ));
        }
        let manquants = s.en_tetes.iter().filter(|e| !e.present).count();
        if manquants >= 4 {
            c.push(Constat::nouveau(
                Niveau::Information,
                format!("{manquants} en-têtes de sécurité sur 5 absents"),
                "Ce n’est pas une preuve d’arnaque, mais un signe de site peu entretenu.",
                SOURCE_SITE,
            ));
        }
    }
    trier(&mut c);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_et_numeros() {
        let html = r#"<html><head><title>Boutique &amp; Cie</title></head><body>
            <a href="/cgv">CGV</a> <a href="/mentions-legales">Mentions légales</a></body></html>"#;
        assert_eq!(titre(html), "Boutique & Cie");
        assert_eq!(lien_mentions(html, "https://exemple.nc/").as_deref(), Some("https://exemple.nc/mentions-legales"));
        let t = texte_brut("<p>SIRET : 552 100 554 00013</p><p>RIDET n° 1 234 567.001</p><p>RCS Paris 356 000 000</p>");
        let n = numeros_cites(&t);
        assert!(n.iter().any(|x| x.genre == "siret" && x.valide));
        assert!(n.iter().any(|x| x.genre == "ridet" && x.valeur == "1234567"));
        assert!(n.iter().any(|x| x.genre == "siren" && x.valeur == "356000000"));
        let n = numeros_cites("Inscrit au RCS de Nouméa sous le numéro B.132 720");
        assert_eq!(n[0].valeur, "0132720");
    }

    #[test]
    fn numero_faux_signale() {
        let s = Site {
            statut: 200,
            mentions_legales: "https://x.nc/m".into(),
            numeros: vec![NumeroCite { genre: "siret".into(), valeur: "55210055400014".into(), valide: false }],
            ..Default::default()
        };
        assert_eq!(constats_site(&s)[0].niveau, Niveau::ATraiter);
    }
}
