//! Cœur de Reflet, sans interface : sources publiques (registres d'entreprises, RDAP et WHOIS,
//! DNS, transparence des certificats, fuites connues, moteur de recherche), constats, données chiffrées et journal
//! des requêtes. Périmètre : l'utilisateur lui-même et les personnes morales (ADR 0002).

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod comptes;
pub mod constats;
pub mod contact;
pub mod courriel;
pub mod demandes;
pub mod domaine;
pub mod entreprise;
pub mod exposition;
pub mod fuites;
pub mod hygiene;
pub mod memoire;
pub mod moi;
pub mod numeros;
pub mod photos;
pub mod recherches;
pub mod registres;
pub mod reseau;
pub mod site;
pub mod stockage;
pub mod suivi;
pub mod telephones;
pub mod variantes;
pub mod veille;
pub mod version;

/// Erreurs du cœur, en français, prêtes à afficher.
#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("Réseau : {0}")]
    Reseau(String),
    #[error("Hôte hors de la liste autorisée : {0}")]
    HoteRefuse(String),
    #[error("Redirection vers un autre site, non suivie : {vers}")]
    Redirection { vers: String },
    #[error("{origine} a répondu {statut}")]
    Statut { origine: String, statut: u16 },
    #[error("Réponse illisible : {0}")]
    Format(String),
    #[error("Saisie invalide : {0}")]
    Entree(String),
    #[error("Données : {0}")]
    Donnees(String),
    #[error("{0}")]
    Refus(String),
}

impl serde::Serialize for Erreur {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

/// Date du jour, ISO 8601.
pub fn aujourdhui() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Date et heure, ISO 8601.
pub fn maintenant() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}
