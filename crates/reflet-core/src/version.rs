//! Nouvelle version de Reflet (spec 019) : lue sur GitHub quand l'utilisateur le demande, sans rien
//! envoyer de lui.

use serde::{Deserialize, Serialize};

use crate::Erreur;
use crate::reseau::Client;

pub const SOURCE: &str = "GitHub (version de Reflet)";
const ADRESSE: &str = "https://api.github.com/repos/gharel/reflet/releases/latest";

#[derive(Deserialize)]
struct Publiee {
    tag_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Nouveaute {
    /// Dernière version publiée, sans le « v ».
    pub version: String,
    pub plus_recente: bool,
}

/// « v2.10.0 » vient après « 2.9.1 ». Une version illisible n'est jamais plus récente.
pub fn plus_recente(publiee: &str, actuelle: &str) -> bool {
    let lire =
        |v: &str| v.trim_start_matches('v').split('.').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<_>>>();
    match (lire(publiee), lire(actuelle)) {
        (Some(p), Some(a)) => p > a,
        _ => false,
    }
}

pub async fn chercher(client: &Client, actuelle: &str) -> Result<Nouveaute, Erreur> {
    let p: Publiee = client.json(SOURCE, ADRESSE, &[]).await?;
    Ok(Nouveaute {
        plus_recente: plus_recente(&p.tag_name, actuelle),
        version: p.tag_name.trim_start_matches('v').to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_les_versions_par_nombre() {
        assert!(plus_recente("v2.10.0", "2.9.1"));
        assert!(plus_recente("v3.0.0", "2.6.0"));
        assert!(!plus_recente("v2.6.0", "2.6.0"));
        assert!(!plus_recente("v2.5.0", "2.6.0"));
        assert!(!plus_recente("essai", "2.6.0"));
    }
}
