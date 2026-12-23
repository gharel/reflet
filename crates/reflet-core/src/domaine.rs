//! Fiche domaine (spec 006) : enregistrement (RDAP, WHOIS en repli), DNS, hébergeur, certificats.
//! Chaque partie se lit à part, pour s'afficher dès qu'elle arrive. Le titulaire ne s'affiche
//! que si le registre le publie comme organisation (ADR 0002).

use std::time::{Duration, Instant};

use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::RecordType;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::constats::{Constat, Niveau, jours_depuis, trier};
use crate::entreprise::date_fr;
use crate::reseau::{Autorisation, Client};
use crate::{Erreur, maintenant};

pub const SOURCE_RDAP: &str = "RDAP";
pub const SOURCE_WHOIS: &str = "WHOIS";
pub const SOURCE_DNS: &str = "DNS";
pub const SOURCE_CRT: &str = "crt.sh (transparence des certificats)";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Enregistrement {
    pub source: String,
    pub creation: String,
    pub expiration: String,
    pub mise_a_jour: String,
    pub registraire: String,
    /// Seulement une organisation publiée par le registre.
    pub titulaire: String,
    pub serveurs_noms: Vec<String>,
    pub statuts: Vec<String>,
    pub constats: Vec<Constat>,
    pub lu_le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Dns {
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub mx: Vec<String>,
    pub ns: Vec<String>,
    pub spf: String,
    pub dmarc: String,
    pub caa: Vec<String>,
    pub hebergeur: String,
    pub constats: Vec<Constat>,
    pub lu_le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Certificat {
    pub noms: String,
    pub emetteur: String,
    pub debut: String,
    pub fin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Certificats {
    pub nombre: usize,
    pub premier_vu: String,
    pub recents: Vec<Certificat>,
    pub sous_domaines: Vec<String>,
    pub constats: Vec<Constat>,
    pub lu_le: String,
}

fn texte(v: &Value, cle: &str) -> String {
    v.get(cle).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

// ---------- RDAP et WHOIS ----------

/// Base RDAP du TLD selon l'amorce de l'IANA.
async fn base_rdap(client: &Client, domaine: &str) -> Result<Option<String>, Erreur> {
    let amorce: Value = client.json(SOURCE_RDAP, "https://data.iana.org/rdap/dns.json", &[]).await?;
    let tld = domaine.rsplit('.').next().unwrap_or_default();
    let services = amorce.get("services").and_then(Value::as_array).cloned().unwrap_or_default();
    for s in services {
        let Some(paire) = s.as_array() else { continue };
        let tlds = paire.first().and_then(Value::as_array).cloned().unwrap_or_default();
        if tlds.iter().any(|t| t.as_str().is_some_and(|t| t.eq_ignore_ascii_case(tld))) {
            let base = paire
                .get(1)
                .and_then(Value::as_array)
                .and_then(|u| u.iter().filter_map(Value::as_str).find(|u| u.starts_with("https://")))
                .map(str::to_string);
            return Ok(base);
        }
    }
    Ok(None)
}

fn vcard_valeur(entite: &Value, propriete: &str) -> String {
    entite
        .pointer("/vcardArray/1")
        .and_then(Value::as_array)
        .and_then(|props| {
            props.iter().find_map(|p| {
                let p = p.as_array()?;
                if p.first()?.as_str()? == propriete {
                    match p.get(3)? {
                        Value::String(s) => Some(s.clone()),
                        Value::Array(a) => a.iter().find_map(Value::as_str).map(str::to_string),
                        _ => None,
                    }
                } else {
                    None
                }
            })
        })
        .unwrap_or_default()
}

fn roles(entite: &Value) -> Vec<String> {
    entite
        .get("roles")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// Lit une réponse RDAP de domaine.
pub fn lire_rdap(v: &Value) -> Enregistrement {
    let mut e = Enregistrement { source: SOURCE_RDAP.into(), lu_le: maintenant(), ..Default::default() };
    for ev in v.get("events").and_then(Value::as_array).cloned().unwrap_or_default() {
        let date = texte(&ev, "eventDate");
        match texte(&ev, "eventAction").as_str() {
            "registration" => e.creation = date,
            "expiration" => e.expiration = date,
            "last changed" => e.mise_a_jour = date,
            _ => {}
        }
    }
    e.statuts = v
        .get("status")
        .and_then(Value::as_array)
        .map(|s| s.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    e.serveurs_noms = v
        .get("nameservers")
        .and_then(Value::as_array)
        .map(|n| n.iter().map(|x| texte(x, "ldhName").to_ascii_lowercase()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    for ent in v.get("entities").and_then(Value::as_array).cloned().unwrap_or_default() {
        let r = roles(&ent);
        if r.iter().any(|x| x == "registrar") {
            e.registraire = vcard_valeur(&ent, "fn");
        }
        if r.iter().any(|x| x == "registrant") {
            let org = vcard_valeur(&ent, "org");
            let kind = vcard_valeur(&ent, "kind");
            if !org.is_empty() {
                e.titulaire = org;
            } else if kind == "org" {
                e.titulaire = vcard_valeur(&ent, "fn");
            }
        }
    }
    if e.titulaire.to_ascii_uppercase().contains("REDACTED") || e.titulaire.to_ascii_uppercase().contains("PRIVACY") {
        e.titulaire.clear();
    }
    e
}

async fn whois_brut(client: &Client, serveur: &str, requete: &str) -> Result<String, Erreur> {
    let debut = Instant::now();
    let adresse = format!("whois://{serveur}/{requete}");
    let essai = async {
        let mut flux = tokio::net::TcpStream::connect((serveur, 43)).await?;
        flux.write_all(format!("{requete}\r\n").as_bytes()).await?;
        let mut tampon = Vec::new();
        flux.take(256 * 1024).read_to_end(&mut tampon).await?;
        Ok::<_, std::io::Error>(String::from_utf8_lossy(&tampon).into_owned())
    };
    match tokio::time::timeout(Duration::from_secs(12), essai).await {
        Ok(Ok(t)) => {
            client.journal.noter(SOURCE_WHOIS, &adresse, "lu", debut.elapsed());
            Ok(t)
        }
        Ok(Err(e)) => {
            client.journal.noter(SOURCE_WHOIS, &adresse, "échec de connexion", debut.elapsed());
            Err(Erreur::Reseau(e.to_string()))
        }
        Err(_) => {
            client.journal.noter(SOURCE_WHOIS, &adresse, "délai dépassé", debut.elapsed());
            Err(Erreur::Reseau("WHOIS : délai dépassé".into()))
        }
    }
}

/// Lit les champs utiles d'une réponse WHOIS (formats courants, dont celui de l'OPT-NC). Rien
/// d'autre n'est gardé : pas de nom ni d'adresse d'un particulier.
pub fn lire_whois(t: &str) -> Enregistrement {
    let mut e = Enregistrement { source: SOURCE_WHOIS.into(), lu_le: maintenant(), ..Default::default() };
    let mut org = String::new();
    for ligne in t.lines() {
        let Some((cle, valeur)) = ligne.split_once(':') else { continue };
        let cle = cle.trim().to_ascii_lowercase();
        let valeur = valeur.trim().to_string();
        if valeur.is_empty() {
            continue;
        }
        match cle.as_str() {
            "created on" | "creation date" | "created" | "registered on" | "domain registration date" => {
                if e.creation.is_empty() {
                    e.creation = valeur;
                }
            }
            "expires on" | "registry expiry date" | "expiry date" | "expiration date" | "paid-till" => {
                if e.expiration.is_empty() {
                    e.expiration = valeur;
                }
            }
            "last updated on" | "updated date" | "last-update" | "changed" => {
                if e.mise_a_jour.is_empty() {
                    e.mise_a_jour = valeur;
                }
            }
            "registrar" | "sponsoring registrar" => {
                if e.registraire.is_empty() && !valeur.eq_ignore_ascii_case("none") {
                    e.registraire = valeur;
                }
            }
            "registrant organization" | "registrant organisation" | "org" => {
                if org.is_empty() {
                    org = valeur;
                }
            }
            "status" | "domain status" => e.statuts.push(valeur.split_whitespace().next().unwrap_or_default().into()),
            _ if cle.starts_with("domain server") || cle == "name server" || cle == "nserver" => {
                e.serveurs_noms.push(valeur.to_ascii_lowercase());
            }
            _ => {}
        }
    }
    if !org.to_ascii_uppercase().contains("REDACTED") && !org.to_ascii_uppercase().contains("PRIVACY") {
        e.titulaire = org;
    }
    e
}

pub async fn enregistrement(client: &Client, domaine: &str) -> Result<Enregistrement, Erreur> {
    let mut e = match base_rdap(client, domaine).await {
        Ok(Some(base)) => {
            let hote = url::Url::parse(&base).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
            let adresse = format!("{}/domain/{domaine}", base.trim_end_matches('/'));
            let v: Value = client.json_avec(SOURCE_RDAP, &adresse, &[], &Autorisation::avec([hote])).await?;
            lire_rdap(&v)
        }
        _ => {
            let tld = domaine.rsplit('.').next().unwrap_or_default();
            let iana = whois_brut(client, "whois.iana.org", tld).await?;
            let serveur = iana
                .lines()
                .find_map(|l| l.strip_prefix("whois:").map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Erreur::Refus(format!("aucun serveur WHOIS connu pour .{tld}")))?;
            lire_whois(&whois_brut(client, &serveur, domaine).await?)
        }
    };
    e.constats = constats_enregistrement(&e);
    Ok(e)
}

pub fn constats_enregistrement(e: &Enregistrement) -> Vec<Constat> {
    let mut c = Vec::new();
    if let Some(j) = jours_depuis(&e.creation) {
        if j < 30 {
            c.push(Constat::nouveau(
                Niveau::ATraiter,
                format!("Domaine créé il y a {j} jours"),
                "Les sites d’arnaque utilisent des domaines tout neufs. Méfiance avant tout paiement.",
                &e.source,
            ));
        } else if j < 183 {
            c.push(Constat::nouveau(
                Niveau::ASurveiller,
                format!("Domaine créé il y a {} mois", j / 30),
                "Un domaine de moins de 6 mois n’a pas d’historique.",
                &e.source,
            ));
        } else {
            c.push(Constat::nouveau(
                Niveau::EnOrdre,
                format!("Domaine enregistré depuis le {}", date_fr(&e.creation)),
                "Un domaine ancien n’est pas une garantie, mais les arnaques utilisent rarement des domaines de plusieurs années.",
                &e.source,
            ));
        }
    }
    if let Some(j) = jours_depuis(&e.expiration).map(|j| -j)
        && j < 30
    {
        c.push(Constat::nouveau(
            if j < 0 { Niveau::ATraiter } else { Niveau::ASurveiller },
            if j < 0 { "Domaine expiré".to_string() } else { format!("Expire dans {j} jours") },
            format!("Date d’expiration : {}.", date_fr(&e.expiration)),
            &e.source,
        ));
    }
    trier(&mut c);
    c
}

// ---------- DNS ----------

pub fn resolveur() -> Result<TokioResolver, Erreur> {
    TokioResolver::builder_tokio().and_then(|b| b.build()).map_err(|e| Erreur::Reseau(e.to_string()))
}

async fn chercher(
    client: &Client,
    r: &TokioResolver,
    nom: &str,
    genre: RecordType,
) -> Vec<hickory_resolver::proto::rr::RData> {
    let debut = Instant::now();
    let adresse = format!("dns://{genre}/{nom}");
    match r.lookup(nom, genre).await {
        Ok(l) => {
            client.journal.noter(SOURCE_DNS, &adresse, "lu", debut.elapsed());
            l.answers().iter().map(|x| x.data.clone()).collect()
        }
        Err(_) => {
            client.journal.noter(SOURCE_DNS, &adresse, "aucun enregistrement", debut.elapsed());
            Vec::new()
        }
    }
}

fn txt(d: &hickory_resolver::proto::rr::RData) -> Option<String> {
    use hickory_resolver::proto::rr::RData;
    if let RData::TXT(t) = d {
        Some(t.txt_data.iter().map(|b| String::from_utf8_lossy(b).into_owned()).collect::<String>())
    } else {
        None
    }
}

pub async fn dns(client: &Client, domaine: &str) -> Result<Dns, Erreur> {
    use hickory_resolver::proto::rr::RData;
    let r = resolveur()?;
    let dmarc_nom = format!("_dmarc.{domaine}");
    let (a, aaaa, mx, ns, t, dm, caa) = tokio::join!(
        chercher(client, &r, domaine, RecordType::A),
        chercher(client, &r, domaine, RecordType::AAAA),
        chercher(client, &r, domaine, RecordType::MX),
        chercher(client, &r, domaine, RecordType::NS),
        chercher(client, &r, domaine, RecordType::TXT),
        chercher(client, &r, &dmarc_nom, RecordType::TXT),
        chercher(client, &r, domaine, RecordType::CAA),
    );
    let mut d = Dns { lu_le: maintenant(), ..Default::default() };
    d.ipv4 = a.iter().filter_map(|x| if let RData::A(ip) = x { Some(ip.to_string()) } else { None }).collect();
    d.ipv6 = aaaa.iter().filter_map(|x| if let RData::AAAA(ip) = x { Some(ip.to_string()) } else { None }).collect();
    let mut mxs: Vec<(u16, String)> = mx
        .iter()
        .filter_map(|x| {
            if let RData::MX(m) = x {
                Some((m.preference, m.exchange.to_string().trim_end_matches('.').to_string()))
            } else {
                None
            }
        })
        .collect();
    mxs.sort();
    d.mx = mxs.into_iter().map(|(_, n)| n).collect();
    d.ns = ns
        .iter()
        .filter_map(
            |x| if let RData::NS(n) = x { Some(n.0.to_string().trim_end_matches('.').to_string()) } else { None },
        )
        .collect();
    d.ns.sort();
    d.spf = t.iter().filter_map(txt).find(|s| s.to_ascii_lowercase().starts_with("v=spf1")).unwrap_or_default();
    d.dmarc = dm.iter().filter_map(txt).find(|s| s.to_ascii_lowercase().starts_with("v=dmarc1")).unwrap_or_default();
    d.caa = caa.iter().map(|x| x.to_string()).collect();
    if let Some(ip) = d.ipv4.first().cloned() {
        d.hebergeur = hebergeur(client, &ip).await.unwrap_or_default();
    }
    d.constats = constats_dns(domaine, &d);
    Ok(d)
}

/// Nom du réseau qui porte une adresse IP (RDAP des registres régionaux).
pub async fn hebergeur(client: &Client, ip: &str) -> Result<String, Erreur> {
    let v: Value = client.json("RDAP (adresse IP)", &format!("https://rdap.org/ip/{ip}"), &[]).await?;
    let nom = texte(&v, "name");
    let org = v
        .get("entities")
        .and_then(Value::as_array)
        .and_then(|e| {
            e.iter()
                .filter(|x| roles(x).iter().any(|r| r == "registrant" || r == "administrative"))
                .map(|x| vcard_valeur(x, "fn"))
                .find(|s| !s.is_empty())
        })
        .unwrap_or_default();
    let pays = texte(&v, "country");
    let mut s = if org.is_empty() {
        nom
    } else if nom.is_empty() {
        org
    } else {
        format!("{org} ({nom})")
    };
    if !pays.is_empty() {
        s = format!("{s}, {pays}");
    }
    Ok(s)
}

/// Politique DMARC lue : `none`, `quarantine`, `reject`.
pub fn politique_dmarc(dmarc: &str) -> String {
    dmarc
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("p"))
        .map(|(_, v)| v.trim().to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn constats_dns(domaine: &str, d: &Dns) -> Vec<Constat> {
    let mut c = Vec::new();
    let envoie = !d.mx.is_empty();
    if d.dmarc.is_empty() {
        c.push(Constat::nouveau(
            if envoie { Niveau::ATraiter } else { Niveau::ASurveiller },
            "Pas de DMARC : n’importe qui peut envoyer des courriels en son nom",
            format!("Aucun enregistrement TXT « v=DMARC1 » sur _dmarc.{domaine}."),
            SOURCE_DNS,
        ));
    } else {
        match politique_dmarc(&d.dmarc).as_str() {
            "reject" | "quarantine" => c.push(Constat::nouveau(
                Niveau::EnOrdre,
                "DMARC protège les courriels de ce domaine",
                format!(
                    "Politique « {} » : les messages usurpés sont rejetés ou mis à l’écart.",
                    politique_dmarc(&d.dmarc)
                ),
                SOURCE_DNS,
            )),
            _ => c.push(Constat::nouveau(
                Niveau::ASurveiller,
                "DMARC en observation seulement",
                "Politique « none » : les messages usurpés sont signalés au domaine, mais livrés.",
                SOURCE_DNS,
            )),
        }
    }
    if d.spf.is_empty() && envoie {
        c.push(Constat::nouveau(
            Niveau::ASurveiller,
            "Pas de SPF",
            "Aucun enregistrement « v=spf1 » : les serveurs autorisés à envoyer pour ce domaine ne sont pas déclarés.",
            SOURCE_DNS,
        ));
    }
    if !envoie {
        c.push(Constat::nouveau(
            Niveau::Information,
            "Ce domaine ne reçoit pas de courriel",
            "Aucun enregistrement MX : un courriel qui prétend venir d’une adresse de ce domaine ne peut pas recevoir de réponse.",
            SOURCE_DNS,
        ));
    }
    if d.ipv4.is_empty() && d.ipv6.is_empty() {
        c.push(Constat::nouveau(
            Niveau::Information,
            "Aucun site à cette adresse",
            "Le domaine ne pointe vers aucune adresse IP.",
            SOURCE_DNS,
        ));
    }
    trier(&mut c);
    c
}

// ---------- Certificats ----------

pub fn lire_crtsh(liste: &[Value], domaine: &str) -> Certificats {
    let mut certs: Vec<Certificat> = liste
        .iter()
        .map(|x| Certificat {
            noms: texte(x, "name_value").replace('\n', ", "),
            emetteur: emetteur_court(&texte(x, "issuer_name")),
            debut: texte(x, "not_before"),
            fin: texte(x, "not_after"),
        })
        .collect();
    certs.sort_by(|a, b| b.debut.cmp(&a.debut));
    let premier_vu = certs.iter().map(|c| c.debut.clone()).filter(|d| !d.is_empty()).min().unwrap_or_default();
    let mut sous: Vec<String> = liste
        .iter()
        .flat_map(|x| texte(x, "name_value").lines().map(|l| l.trim().to_ascii_lowercase()).collect::<Vec<_>>())
        .filter(|n| n.ends_with(domaine) && !n.starts_with('*') && n != domaine)
        .collect();
    sous.sort();
    sous.dedup();
    sous.truncate(60);
    let mut c = Certificats {
        nombre: certs.len(),
        premier_vu,
        recents: certs.into_iter().take(10).collect(),
        sous_domaines: sous,
        lu_le: maintenant(),
        ..Default::default()
    };
    c.constats = constats_certificats(&c);
    c
}

fn emetteur_court(dn: &str) -> String {
    let partie = |cle: &str| {
        dn.split(',')
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| k.trim() == cle)
            .map(|(_, v)| v.trim().trim_matches('"').to_string())
    };
    partie("O").or_else(|| partie("CN")).unwrap_or_else(|| dn.to_string())
}

pub fn constats_certificats(c: &Certificats) -> Vec<Constat> {
    let mut v = Vec::new();
    if c.nombre == 0 {
        v.push(Constat::nouveau(
            Niveau::Information,
            "Aucun certificat public",
            "Aucun certificat n’a été émis pour ce domaine dans les journaux de transparence : pas de site en HTTPS.",
            SOURCE_CRT,
        ));
    } else if let Some(j) = jours_depuis(&c.premier_vu)
        && j < 30
    {
        v.push(Constat::nouveau(
            Niveau::ASurveiller,
            format!("Premier certificat émis il y a {j} jours"),
            "Le site n’existe en HTTPS que depuis peu.",
            SOURCE_CRT,
        ));
    }
    v
}

pub async fn certificats(client: &Client, domaine: &str) -> Result<Certificats, Erreur> {
    let adresse = format!("https://crt.sh/?q=%25.{domaine}&output=json&deduplicate=Y");
    let liste: Result<Vec<Value>, Erreur> = client.json(SOURCE_CRT, &adresse, &[]).await;
    let liste = match liste {
        Ok(l) => l,
        Err(Erreur::Format(_)) => {
            let reduit = format!("https://crt.sh/?q={domaine}&output=json&exclude=expired");
            client.json(SOURCE_CRT, &reduit, &[]).await?
        }
        Err(e) => return Err(e),
    };
    Ok(lire_crtsh(&liste, domaine))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whois_opt_nc() {
        let t = "OPT Whois v3.0.0\n\nDomain                   : opt.nc\nCreated on               : 1998-04-01T00:00:00.000Z\nExpires on               : 2028-04-01\nLast updated on          : 2026-03-01T13:11:34.000Z\n\nDomain server 1          : nsopt1.opt.nc\nDomain server 2          : nsopt2.opt.nc\n\nRegistrar                : NONE\n";
        let e = lire_whois(t);
        assert_eq!(e.creation, "1998-04-01T00:00:00.000Z");
        assert_eq!(e.expiration, "2028-04-01");
        assert_eq!(e.serveurs_noms, vec!["nsopt1.opt.nc", "nsopt2.opt.nc"]);
        assert!(e.registraire.is_empty());
    }

    #[test]
    fn rdap_sans_particulier() {
        let v = serde_json::json!({
            "events": [{"eventAction": "registration", "eventDate": "2001-05-02T00:00:00Z"}, {"eventAction": "expiration", "eventDate": "2030-05-02T00:00:00Z"}],
            "nameservers": [{"ldhName": "NS1.EXEMPLE.FR"}],
            "entities": [
                {"roles": ["registrar"], "vcardArray": ["vcard", [["version", {}, "text", "4.0"], ["fn", {}, "text", "OVH"]]]},
                {"roles": ["registrant"], "vcardArray": ["vcard", [["fn", {}, "text", "Jean Dupont"], ["kind", {}, "text", "individual"]]]}
            ]
        });
        let e = lire_rdap(&v);
        assert_eq!(e.registraire, "OVH");
        assert!(e.titulaire.is_empty());
        assert_eq!(e.serveurs_noms, vec!["ns1.exemple.fr"]);
    }

    #[test]
    fn dmarc() {
        assert_eq!(politique_dmarc("v=DMARC1; p=reject; rua=mailto:x@y.fr"), "reject");
        let d = Dns { mx: vec!["mx.exemple.nc".into()], ..Default::default() };
        let c = constats_dns("exemple.nc", &d);
        assert_eq!(c[0].niveau, Niveau::ATraiter);
    }

    #[test]
    fn crtsh() {
        let l = vec![
            serde_json::json!({"name_value": "exemple.nc\nwww.exemple.nc", "issuer_name": "C=US, O=Let's Encrypt, CN=R11", "not_before": "2024-01-01T00:00:00", "not_after": "2024-04-01T00:00:00"}),
            serde_json::json!({"name_value": "mail.exemple.nc", "issuer_name": "C=US, O=Let's Encrypt, CN=R11", "not_before": "2025-01-01T00:00:00", "not_after": "2025-04-01T00:00:00"}),
        ];
        let c = lire_crtsh(&l, "exemple.nc");
        assert_eq!(c.nombre, 2);
        assert_eq!(c.premier_vu, "2024-01-01T00:00:00");
        assert_eq!(c.sous_domaines, vec!["mail.exemple.nc", "www.exemple.nc"]);
        assert_eq!(c.recents[0].emetteur, "Let's Encrypt");
    }
}
