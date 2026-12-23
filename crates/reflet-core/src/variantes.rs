//! Domaines ressemblants (spec 006) : variantes proches d'un nom, vérifiées par DNS seulement.

use std::collections::BTreeSet;

use futures::StreamExt;
use hickory_resolver::proto::rr::{RData, RecordType};
use serde::{Deserialize, Serialize};

use crate::Erreur;
use crate::domaine::resolveur;
use crate::reseau::Client;

pub const PLAFOND: usize = 200;
const AUTRES_EXTENSIONS: &[&str] = &["nc", "fr", "com", "net", "org", "co", "info", "shop", "online", "site"];
const HOMOGLYPHES: &[(&str, &str)] = &[
    ("o", "0"),
    ("l", "1"),
    ("i", "1"),
    ("i", "l"),
    ("l", "i"),
    ("m", "rn"),
    ("rn", "m"),
    ("e", "3"),
    ("a", "4"),
    ("s", "5"),
    ("vv", "w"),
    ("w", "vv"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Variante {
    pub domaine: String,
    /// « lettre oubliée », « autre extension »…
    pub genre: String,
    pub ipv4: Vec<String>,
}

/// Variantes du nom (sans le domaine lui-même), au plus [`PLAFOND`].
pub fn generer(domaine: &str) -> Vec<(String, &'static str)> {
    let Some((nom, extension)) = domaine.split_once('.') else { return Vec::new() };
    let mut vues = BTreeSet::new();
    let mut sortie = Vec::new();
    let mut ajouter = |n: String, ext: &str, genre: &'static str| {
        if n.is_empty() || n.starts_with('-') || n.ends_with('-') || n.len() > 63 {
            return;
        }
        let d = format!("{n}.{ext}");
        if d != domaine && vues.insert(d.clone()) {
            sortie.push((d, genre));
        }
    };
    let c: Vec<char> = nom.chars().collect();
    for i in 0..c.len() {
        let mut v = c.clone();
        v.remove(i);
        ajouter(v.iter().collect(), extension, "lettre oubliée");
        let mut v = c.clone();
        v.insert(i, c[i]);
        ajouter(v.iter().collect(), extension, "lettre doublée");
        if i + 1 < c.len() {
            let mut v = c.clone();
            v.swap(i, i + 1);
            ajouter(v.iter().collect(), extension, "lettres inversées");
        }
        if i > 0 {
            let mut v = c.clone();
            v.insert(i, '-');
            ajouter(v.iter().collect(), extension, "tiret ajouté");
        }
    }
    for (de, vers) in HOMOGLYPHES {
        let mut debut = 0;
        while let Some(p) = nom[debut..].find(de) {
            let pos = debut + p;
            let n = format!("{}{}{}", &nom[..pos], vers, &nom[pos + de.len()..]);
            ajouter(n, extension, "caractère ressemblant");
            debut = pos + de.len();
        }
    }
    for ext in AUTRES_EXTENSIONS {
        if *ext != extension {
            ajouter(nom.to_string(), ext, "autre extension");
        }
    }
    ajouter(nom.replace('-', ""), extension, "tiret retiré");
    sortie.truncate(PLAFOND);
    sortie
}

/// Variantes qui existent (au moins une adresse IPv4 ou des serveurs de noms).
pub async fn existantes(client: &Client, domaine: &str) -> Result<Vec<Variante>, Erreur> {
    let r = resolveur()?;
    let liste: Vec<(String, String)> = generer(domaine).into_iter().map(|(d, g)| (d, g.to_string())).collect();
    let debut = std::time::Instant::now();
    let total = liste.len();
    let trouvees: Vec<Variante> = futures::stream::iter(liste)
        .map(|(d, genre): (String, String)| {
            let r = r.clone();
            async move {
                let ips: Vec<String> = match r.ipv4_lookup(d.as_str()).await {
                    Ok(l) => l
                        .answers()
                        .iter()
                        .filter_map(|x| if let RData::A(ip) = x.data { Some(ip.to_string()) } else { None })
                        .collect(),
                    Err(_) => Vec::new(),
                };
                let existe = !ips.is_empty() || r.lookup(d.as_str(), RecordType::NS).await.is_ok();
                existe.then_some(Variante { domaine: d, genre, ipv4: ips })
            }
        })
        .buffer_unordered(24)
        .filter_map(|x| async move { x })
        .collect()
        .await;
    client.journal.noter(
        "DNS",
        &format!("dns://A+NS/{total} variantes de {domaine}"),
        &format!("{} existent", trouvees.len()),
        debut.elapsed(),
    );
    let mut trouvees = trouvees;
    trouvees.sort_by(|a, b| a.domaine.cmp(&b.domaine));
    Ok(trouvees)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variantes_simples() {
        let v = generer("opt.nc");
        let noms: Vec<&str> = v.iter().map(|(d, _)| d.as_str()).collect();
        assert!(noms.contains(&"ot.nc"));
        assert!(noms.contains(&"oopt.nc"));
        assert!(noms.contains(&"pot.nc"));
        assert!(noms.contains(&"0pt.nc"));
        assert!(noms.contains(&"opt.com"));
        assert!(!noms.contains(&"opt.nc"));
        assert!(v.len() <= PLAFOND);
    }
}
