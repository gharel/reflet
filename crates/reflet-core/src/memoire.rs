//! Ce que Reflet garde d'une vérification à l'autre (ADR 0007) : le dernier bilan, la date où
//! chaque page et chaque compte a été vu la première fois, et ce que l'utilisateur a écarté.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::comptes::Compte;
use crate::moi::Profil;
use crate::photos::Album;
use crate::registres::Inscription;
use crate::veille::{Bilan, Page, cle_page, est_renvoi, sensible, trier};

const MAX_CONNUES: usize = 3000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Resume {
    pub le: String,
    pub nouvelles_fuites: usize,
    /// Pages nouvelles qui montrent des coordonnées.
    pub nouvelles_pages: usize,
    pub nouveaux_comptes: usize,
    /// Nouvelles entrées d'un registre d'entreprises (spec 015).
    pub nouveaux_registres: usize,
    /// Demandes dont la page ne montre plus les données.
    pub demandes_disparues: usize,
    pub avertissements: Vec<String>,
    pub arretee: bool,
    /// Le moteur a refusé : limite du jour atteinte.
    pub limite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Memoire {
    pub bilan: Option<Bilan>,
    /// Clé d'une page ou d'un compte → date où il a été vu la première fois.
    pub connues: BTreeMap<String, String>,
    /// Question → date de sa dernière réponse : la recherche suivante reprend par les autres.
    pub posees: BTreeMap<String, String>,
    /// « Ce n'est pas moi ».
    pub ecartees: BTreeSet<String>,
    pub comptes: Vec<Compte>,
    pub comptes_le: String,
    /// Registres d'entreprises au nom du profil (spec 015).
    pub registres: Vec<Inscription>,
    pub registres_le: String,
    /// Photos suivies et copies trouvées (spec 016).
    pub album: Album,
    pub derniere: Option<Resume>,
}

impl Memoire {
    pub fn ecartee(&self, adresse: &str) -> bool {
        self.ecartees.contains(&cle_page(adresse))
    }

    pub fn ecarter(&mut self, adresse: &str, oui: bool) {
        let cle = cle_page(adresse);
        if oui {
            self.ecartees.insert(cle);
        } else {
            self.ecartees.remove(&cle);
        }
    }

    /// Les pages gardées, sans les écartées.
    pub fn pages(&self) -> impl Iterator<Item = &Page> {
        self.bilan.iter().flat_map(|b| b.pages.iter()).filter(|p| !self.ecartee(&p.adresse))
    }

    /// Date de première vue, et vrai si l'élément est nouveau.
    fn dater(&mut self, cle: String, le: &str, premiere: bool) -> (String, bool) {
        if let Some(vue) = self.connues.get(&cle) {
            return (vue.clone(), false);
        }
        if self.connues.len() < MAX_CONNUES {
            self.connues.insert(cle, le.to_string());
        }
        (le.to_string(), !premiere)
    }

    /// Garde un bilan ; rend le nombre de pages nouvelles qui montrent des coordonnées.
    pub fn retenir(&mut self, mut bilan: Bilan) -> usize {
        // La toute première recherche ne distingue rien : tout serait « nouveau ».
        let premiere = self.vierge();
        for p in &mut bilan.pages {
            // Un renvoi du moteur change d'adresse à chaque recherche : jamais « nouveau ».
            if est_renvoi(&p.adresse) {
                p.nouvelle = false;
                continue;
            }
            (p.vue_le, p.nouvelle) = self.dater(cle_page(&p.adresse), &bilan.le, premiere);
        }
        self.posees.retain(|q, _| bilan.attendues.contains(q));
        for q in std::mem::take(&mut bilan.posees) {
            self.posees.insert(q, bilan.le.clone());
        }
        bilan.restantes = bilan.attendues.iter().filter(|q| !self.posees.contains_key(*q)).count();
        let n = bilan.pages.iter().filter(|p| p.nouvelle && sensible(p) && !self.ecartee(&p.adresse)).count();
        self.bilan = Some(bilan);
        n
    }

    /// Aucune recherche n'a encore été gardée : rien ne peut être dit « nouveau ».
    pub fn vierge(&self) -> bool {
        self.bilan.is_none() && self.connues.keys().all(|c| c.starts_with("compte:") || c.starts_with("registre:"))
    }

    /// Ajoute au bilan les pages venues du navigateur ; rend le nombre de nouvelles qui montrent des
    /// coordonnées.
    pub fn completer(&mut self, pages: Vec<Page>, le: &str, premiere: bool) -> usize {
        let mut bilan = self.bilan.take().unwrap_or_else(|| Bilan { le: le.into(), ..Default::default() });
        let mut n = 0;
        for mut p in pages {
            let cle = cle_page(&p.adresse);
            if bilan.pages.iter().any(|x| cle_page(&x.adresse) == cle) {
                continue;
            }
            (p.vue_le, p.nouvelle) = self.dater(cle, le, premiere);
            n += usize::from(p.nouvelle && sensible(&p) && !self.ecartee(&p.adresse));
            bilan.pages.push(p);
        }
        trier(&mut bilan.pages);
        self.bilan = Some(bilan);
        n
    }

    /// Garde les comptes trouvés ; `muets` : services sans réponse, dont les comptes connus restent.
    pub fn retenir_comptes(&mut self, mut trouves: Vec<Compte>, muets: &[String], le: &str) -> usize {
        let premiere = self.comptes_le.is_empty();
        for ancien in &self.comptes {
            if muets.contains(&ancien.service) && !trouves.iter().any(|c| c.adresse == ancien.adresse) {
                trouves.push(ancien.clone());
            }
        }
        for c in &mut trouves {
            (c.vu_le, c.nouveau) = self.dater(format!("compte:{}", cle_page(&c.adresse)), le, premiere);
        }
        let n = trouves.iter().filter(|c| c.nouveau && !self.ecartee(&c.adresse)).count();
        self.comptes = trouves;
        self.comptes_le = le.to_string();
        n
    }

    /// Garde les entrées des registres ; celles d'un registre muet restent.
    pub fn retenir_registres(&mut self, mut trouves: Vec<Inscription>, muets: &[String], le: &str) -> usize {
        let premiere = self.registres_le.is_empty();
        for ancienne in &self.registres {
            if muets.contains(&ancienne.registre) && !trouves.iter().any(|x| x.adresse == ancienne.adresse) {
                trouves.push(ancienne.clone());
            }
        }
        for x in &mut trouves {
            (x.vu_le, x.nouveau) = self.dater(format!("registre:{}", cle_page(&x.adresse)), le, premiere);
        }
        // Vous à coup sûr, puis en activité, puis le plus récent.
        trouves.sort_by(|a, b| (b.confirme, b.active, &b.date).cmp(&(a.confirme, a.active, &a.date)));
        let n = trouves.iter().filter(|x| x.nouveau && !self.ecartee(&x.adresse)).count();
        self.registres = trouves;
        self.registres_le = le.to_string();
        n
    }

    /// Après un changement de profil : une donnée retirée ne doit plus apparaître nulle part.
    pub fn suivre_profil(&mut self, avant: &Profil, apres: &Profil) {
        let retire = |a: &[String], b: &[String]| a.iter().any(|x| !b.contains(x));
        let change = |a: &str, b: &str| !a.is_empty() && a != b;
        if change(&avant.nom, &apres.nom)
            || change(&avant.prenom, &apres.prenom)
            || change(&avant.naissance, &apres.naissance)
            || change(&avant.adresse_postale, &apres.adresse_postale)
            || retire(&avant.graphies, &apres.graphies)
            || retire(&avant.courriels, &apres.courriels)
            || retire(&avant.pseudos, &apres.pseudos)
            || avant.telephones.iter().any(|t| !apres.telephones.contains(t))
        {
            self.bilan = None;
            self.posees.clear();
            self.derniere = None;
            self.registres.clear();
            self.registres_le.clear();
            self.album.copies.clear();
        }
        self.comptes.retain(|c| apres.pseudos.contains(&c.identifiant) || apres.courriels.contains(&c.identifiant));
        let restants: Vec<&str> = self.comptes.iter().map(|c| c.adresse.as_str()).collect();
        self.album.photos.retain(|p| p.compte.is_empty() || restants.contains(&p.compte.as_str()));
        let suivies: Vec<&str> = self.album.photos.iter().map(|p| p.id.as_str()).collect();
        self.album.copies.retain(|c| suivies.contains(&c.photo.as_str()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(a: &str) -> Page {
        Page { adresse: a.into(), montre: vec!["Numéro de téléphone".into()], ..Default::default() }
    }
    fn bilan(le: &str, a: &[&str]) -> Bilan {
        Bilan { le: le.into(), pages: a.iter().map(|x| page(x)).collect(), ..Default::default() }
    }

    #[test]
    fn nouveautes_des_la_seconde_recherche() {
        let mut m = Memoire::default();
        assert_eq!(m.retenir(bilan("2026-12-01", &["https://a.example/x"])), 0);
        assert_eq!(m.retenir(bilan("2026-12-08", &["http://www.a.example/x/", "https://b.example/"])), 1);
        let p = &m.bilan.as_ref().unwrap().pages;
        assert_eq!((p[0].vue_le.as_str(), p[0].nouvelle), ("2026-12-01", false));
        assert!(p[1].nouvelle);
        assert_eq!(m.retenir(bilan("2026-12-15", &["https://b.example/"])), 0);
    }

    #[test]
    fn reprise_apres_la_limite() {
        let mut m = Memoire::default();
        let b = |le: &str, posees: &[&str]| Bilan {
            attendues: ["a", "b", "c"].map(String::from).to_vec(),
            posees: posees.iter().map(|x| x.to_string()).collect(),
            ..bilan(le, &[])
        };
        m.retenir(b("2026-12-16", &["a"]));
        assert_eq!(m.bilan.as_ref().unwrap().restantes, 2);
        m.retenir(b("2026-12-17", &["b", "c"]));
        assert_eq!(m.bilan.as_ref().unwrap().restantes, 0);
        assert_eq!(m.posees["a"], "2026-12-16");
    }

    #[test]
    fn pages_du_navigateur_ajoutees() {
        let mut m = Memoire::default();
        assert!(m.vierge());
        m.retenir(bilan("2026-12-01", &["https://a.example/x"]));
        assert_eq!(m.completer(vec![page("https://a.example/x/"), page("https://b.example/")], "2026-12-02", false), 1);
        assert_eq!(m.pages().count(), 2);
        assert_eq!(m.completer(vec![page("https://b.example/")], "2026-12-03", false), 0);
    }

    #[test]
    fn registres_gardes_si_muets_et_oublies_avec_le_nom() {
        let i = |r: &str, a: &str| Inscription { registre: r.into(), adresse: a.into(), ..Default::default() };
        let mut m = Memoire::default();
        assert_eq!(m.retenir_registres(vec![i("A", "https://a.example/1")], &[], "2026-12-01"), 0);
        assert!(m.vierge());
        assert_eq!(m.retenir_registres(vec![i("B", "https://b.example/1")], &["A".into()], "2026-12-02"), 1);
        assert_eq!(m.registres.len(), 2);
        let avant = Profil { nom: "Exemple".into(), ..Default::default() };
        m.suivre_profil(&avant, &Profil { nom: "Autre".into(), ..Default::default() });
        assert!(m.registres.is_empty());
    }

    #[test]
    fn ecarter_et_remettre() {
        let mut m = Memoire::default();
        m.retenir(bilan("2026-12-01", &["https://a.example/x"]));
        m.ecarter("https://a.example/x/", true);
        assert_eq!(m.pages().count(), 0);
        m.ecarter("https://a.example/x", false);
        assert_eq!(m.pages().count(), 1);
    }

    #[test]
    fn comptes_muets_gardes() {
        let mut m = Memoire::default();
        let c = |s: &str, a: &str| Compte { service: s.into(), adresse: a.into(), ..Default::default() };
        assert_eq!(m.retenir_comptes(vec![c("GitHub", "https://github.com/x")], &[], "2026-12-01"), 0);
        let muets = ["GitHub".to_string()];
        assert_eq!(m.retenir_comptes(vec![c("Lichess", "https://lichess.org/@/x")], &muets, "2026-12-08"), 1);
        assert_eq!(m.comptes.len(), 2);
        m.retenir_comptes(vec![], &[], "2026-12-15");
        assert!(m.comptes.is_empty());
    }

    #[test]
    fn profil_change() {
        let avant = Profil { nom: "Exemple".into(), pseudos: vec!["m98".into()], ..Default::default() };
        let mut m = Memoire::default();
        m.retenir(bilan("2026-12-01", &["https://a.example/x"]));
        let mut apres = avant.clone();
        apres.courriels = vec!["m@exemple.nc".into()];
        m.suivre_profil(&avant, &apres);
        assert!(m.bilan.is_some(), "ajouter une donnée ne perd rien");
        apres.pseudos.clear();
        m.suivre_profil(&avant, &apres);
        assert!(m.bilan.is_none());
    }
}
