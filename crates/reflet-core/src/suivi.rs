//! Progression et arrêt d'une vérification (spec 012).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;

use crate::veille::Page;

#[derive(Debug, Clone, Serialize, Default)]
pub struct Progression {
    /// « fuites », « recherche », « lecture », « comptes », « demandes », « navigateur », « liens ».
    pub etape: String,
    pub fait: usize,
    pub total: usize,
    /// Page qui vient d'être reconnue.
    pub page: Option<Page>,
    /// Moteurs qui attendent que l'utilisateur passe leur contrôle (spec 018).
    pub controles: Vec<String>,
}

/// Demande d'arrêt, partagée entre l'interface et la vérification.
#[derive(Debug, Clone, Default)]
pub struct Arret(Arc<AtomicBool>);

impl Arret {
    pub fn demander(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn lever(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
    pub fn demande(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    /// Se termine quand l'arrêt est demandé.
    pub async fn attendre(&self) {
        while !self.demande() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

pub struct Suivi {
    pub arret: Arret,
    dire: Box<dyn Fn(Progression) + Send + Sync>,
}

impl Suivi {
    pub fn nouveau(arret: Arret, dire: impl Fn(Progression) + Send + Sync + 'static) -> Self {
        Self { arret, dire: Box::new(dire) }
    }
    pub fn avancer(&self, etape: &str, fait: usize, total: usize, page: Option<Page>) {
        (self.dire)(Progression { etape: etape.into(), fait, total, page, controles: Vec::new() });
    }
    /// Recherches en cours dans le navigateur.
    pub fn controler(&self, fait: usize, total: usize, controles: Vec<String>) {
        (self.dire)(Progression { etape: "navigateur".into(), fait, total, page: None, controles });
    }
}
