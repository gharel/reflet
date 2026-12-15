//! Constats affichés en tête des fiches : un niveau, un titre, la règle et la source.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Niveau {
    ATraiter,
    ASurveiller,
    EnOrdre,
    Information,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Constat {
    pub niveau: Niveau,
    pub titre: String,
    /// La règle appliquée, en clair.
    pub detail: String,
    pub source: String,
}

impl Constat {
    pub fn nouveau(niveau: Niveau, titre: impl Into<String>, detail: impl Into<String>, source: &str) -> Self {
        Self { niveau, titre: titre.into(), detail: detail.into(), source: source.to_string() }
    }
}

/// Trie : à traiter d'abord, puis à surveiller, information, en ordre.
pub fn trier(constats: &mut [Constat]) {
    let rang = |n: Niveau| match n {
        Niveau::ATraiter => 0,
        Niveau::ASurveiller => 1,
        Niveau::Information => 2,
        Niveau::EnOrdre => 3,
    };
    constats.sort_by_key(|c| rang(c.niveau));
}

/// Jours écoulés depuis une date ISO (`2026-12-01` ou `2026-12-01T…`). `None` si illisible.
pub fn jours_depuis(date: &str) -> Option<i64> {
    let jour = chrono::NaiveDate::parse_from_str(date.get(..10)?, "%Y-%m-%d").ok()?;
    Some((chrono::Local::now().date_naive() - jour).num_days())
}
