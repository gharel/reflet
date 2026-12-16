//! Données locales (ADR 0003) : un fichier JSON chiffré (AES-256-GCM) dont la clé vit dans le
//! Gestionnaire d'identification de Windows ; export chiffré par mot de passe (Argon2id).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde::{Deserialize, Serialize};

use crate::contact::Contact;
use crate::fuites::Fuite;
use crate::memoire::Memoire;
use crate::moi::Profil;
use crate::reseau::EntreeJournal;
use crate::{Erreur, maintenant};

pub const SERVICE_TROUSSEAU: &str = "Reflet";
const COMPTE_CLE: &str = "cle-donnees";
const COMPTE_FIRECRAWL: &str = "cle-firecrawl";
/// Clés que les versions 2.1 et antérieures rangeaient ; « Tout effacer » les retire aussi.
const COMPTES_ANCIENS: &[&str] = &["cle-hibp", "cle-brave"];
const FICHIER: &str = "donnees.bin";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Reglages {
    pub premier_lancement_fait: bool,
    pub conservation_jours: u32,
    /// Vérification hebdomadaire par une tâche planifiée (spec 014).
    pub veille_hebdo: bool,
    /// Extension compagnon (spec 018) : moteurs activés ; vide, elle est désactivée.
    pub moteurs: Vec<String>,
}

impl Default for Reglages {
    fn default() -> Self {
        Self { premier_lancement_fait: false, conservation_jours: 7, veille_hebdo: false, moteurs: Vec::new() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct EtatFiche {
    /// « fait », « a-faire », « sans-objet ».
    pub etat: String,
    pub le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Trouvaille {
    pub id: String,
    pub adresse: String,
    pub montre: Vec<String>,
    /// « retirer », « corriger », « dereferencer ».
    pub souhait: String,
    /// « a-demander », « demandee », « retiree », « refusee ».
    pub etat: String,
    pub demandee_le: String,
    pub notes: String,
    pub ajoutee_le: String,
    /// Numéro publié par la page, quand elle en montre un (spec 010).
    pub numero: String,
    /// Date de la relance, une fois envoyée.
    pub relancee_le: String,
    /// Dernière relecture (spec 013) : « visible », « disparue », « a-verifier », « illisible ».
    pub releve: String,
    pub releve_le: String,
    /// Reflet a lu au moins une fois la donnée dans la page.
    pub deja_lue: bool,
    pub contact: Contact,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Historique {
    /// « entreprise » ou « domaine ».
    pub genre: String,
    pub cle: String,
    pub titre: String,
    pub le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct EnCache {
    pub le: String,
    pub valeur: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Donnees {
    pub version: u32,
    pub reglages: Reglages,
    pub profil: Profil,
    pub fuites: Vec<Fuite>,
    /// Adresse vérifiée → date de la dernière vérification.
    pub verifications: BTreeMap<String, String>,
    pub hygiene: BTreeMap<String, EtatFiche>,
    pub trouvailles: Vec<Trouvaille>,
    /// État noté à la main avant la 2.3 ; sert encore tant qu'aucune recherche n'a été faite.
    pub exposition: BTreeMap<String, EtatFiche>,
    /// Dernier bilan, nouveautés et pages écartées (ADR 0007).
    pub memoire: Memoire,
    pub historique: Vec<Historique>,
    pub cache: BTreeMap<String, EnCache>,
    pub journal: Vec<EntreeJournal>,
}

impl Donnees {
    /// Retire du cache ce qui dépasse la durée de conservation.
    pub fn purger(&mut self) {
        let jours = i64::from(self.reglages.conservation_jours.max(1));
        self.cache.retain(|_, v| crate::constats::jours_depuis(&v.le).is_some_and(|j| j < jours));
    }

    pub fn noter_historique(&mut self, genre: &str, cle: &str, titre: &str) {
        self.historique.retain(|h| !(h.genre == genre && h.cle == cle));
        self.historique
            .insert(0, Historique { genre: genre.into(), cle: cle.into(), titre: titre.into(), le: maintenant() });
        self.historique.truncate(50);
    }
}

/// Fournit la clé de chiffrement des données.
pub trait SourceCle: Send + Sync {
    fn cle(&self) -> Result<[u8; 32], Erreur>;
    fn effacer(&self) -> Result<(), Erreur>;
}

/// Clé rangée dans le Gestionnaire d'identification de Windows, créée au premier usage.
pub struct CleTrousseau;

fn entree(compte: &str) -> Result<keyring::Entry, Erreur> {
    keyring::Entry::new(SERVICE_TROUSSEAU, compte).map_err(|e| Erreur::Donnees(e.to_string()))
}

impl SourceCle for CleTrousseau {
    fn cle(&self) -> Result<[u8; 32], Erreur> {
        let e = entree(COMPTE_CLE)?;
        match e.get_password() {
            Ok(b) => {
                let v = B64.decode(b).map_err(|x| Erreur::Donnees(x.to_string()))?;
                v.try_into().map_err(|_| Erreur::Donnees("clé de chiffrement abîmée".into()))
            }
            Err(keyring::Error::NoEntry) => {
                let cle = Aes256Gcm::generate_key(OsRng);
                e.set_password(&B64.encode(cle)).map_err(|x| Erreur::Donnees(x.to_string()))?;
                Ok(cle.into())
            }
            Err(x) => Err(Erreur::Donnees(x.to_string())),
        }
    }

    fn effacer(&self) -> Result<(), Erreur> {
        match entree(COMPTE_CLE)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Erreur::Donnees(e.to_string())),
        }
    }
}

/// Clé fixe, pour les tests et le mode essai.
pub struct CleFixe(pub [u8; 32]);

impl SourceCle for CleFixe {
    fn cle(&self) -> Result<[u8; 32], Erreur> {
        Ok(self.0)
    }
    fn effacer(&self) -> Result<(), Erreur> {
        Ok(())
    }
}

fn chiffrer(cle: &[u8; 32], clair: &[u8]) -> Result<Vec<u8>, Erreur> {
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(cle));
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let mut sortie = nonce.to_vec();
    sortie.extend(c.encrypt(&nonce, clair).map_err(|_| Erreur::Donnees("chiffrement impossible".into()))?);
    Ok(sortie)
}

fn dechiffrer(cle: &[u8; 32], donnees: &[u8]) -> Result<Vec<u8>, Erreur> {
    if donnees.len() < 12 {
        return Err(Erreur::Donnees("fichier trop court".into()));
    }
    let (nonce, corps) = donnees.split_at(12);
    Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(cle))
        .decrypt(Nonce::from_slice(nonce), corps)
        .map_err(|_| Erreur::Donnees("données illisibles : clé différente ou fichier abîmé".into()))
}

/// Le coffre : lit et écrit `donnees.bin` dans un dossier.
pub struct Coffre {
    dossier: PathBuf,
    cle: Box<dyn SourceCle>,
}

impl Coffre {
    pub fn nouveau(dossier: impl Into<PathBuf>, cle: Box<dyn SourceCle>) -> Self {
        Self { dossier: dossier.into(), cle }
    }

    pub fn chemin(&self) -> PathBuf {
        self.dossier.join(FICHIER)
    }

    pub fn lire(&self) -> Result<Donnees, Erreur> {
        let chemin = self.chemin();
        if !chemin.exists() {
            return Ok(Donnees { version: 1, ..Default::default() });
        }
        let brut = std::fs::read(&chemin).map_err(|e| Erreur::Donnees(e.to_string()))?;
        let clair = dechiffrer(&self.cle.cle()?, &brut)?;
        let mut d: Donnees = serde_json::from_slice(&clair).map_err(|e| Erreur::Donnees(e.to_string()))?;
        d.purger();
        Ok(d)
    }

    pub fn ecrire(&self, d: &Donnees) -> Result<(), Erreur> {
        std::fs::create_dir_all(&self.dossier).map_err(|e| Erreur::Donnees(e.to_string()))?;
        let clair = serde_json::to_vec(d).map_err(|e| Erreur::Donnees(e.to_string()))?;
        let chiffre = chiffrer(&self.cle.cle()?, &clair)?;
        let provisoire = self.dossier.join(format!("{FICHIER}.tmp"));
        std::fs::write(&provisoire, chiffre).map_err(|e| Erreur::Donnees(e.to_string()))?;
        std::fs::rename(&provisoire, self.chemin()).map_err(|e| Erreur::Donnees(e.to_string()))
    }

    pub fn taille(&self) -> u64 {
        std::fs::metadata(self.chemin()).map(|m| m.len()).unwrap_or(0)
    }

    /// Supprime le fichier et la clé.
    pub fn tout_effacer(&self) -> Result<(), Erreur> {
        let c = self.chemin();
        if c.exists() {
            std::fs::remove_file(&c).map_err(|e| Erreur::Donnees(e.to_string()))?;
        }
        self.cle.effacer()
    }
}

#[derive(Serialize, Deserialize)]
struct Export {
    format: String,
    version: u32,
    sel: String,
    donnees: String,
}

fn cle_de(mot_de_passe: &str, sel: &[u8]) -> Result<[u8; 32], Erreur> {
    let mut cle = [0u8; 32];
    argon2::Argon2::default()
        .hash_password_into(mot_de_passe.as_bytes(), sel, &mut cle)
        .map_err(|e| Erreur::Donnees(e.to_string()))?;
    Ok(cle)
}

/// Export chiffré par mot de passe (8 caractères au moins).
pub fn exporter(d: &Donnees, mot_de_passe: &str) -> Result<String, Erreur> {
    if mot_de_passe.chars().count() < 8 {
        return Err(Erreur::Entree("le mot de passe de l’export doit faire 8 caractères au moins".into()));
    }
    let sel: [u8; 16] = rand_sel();
    let cle = cle_de(mot_de_passe, &sel)?;
    let clair = serde_json::to_vec(d).map_err(|e| Erreur::Donnees(e.to_string()))?;
    let e = Export {
        format: "reflet-export".into(),
        version: 1,
        sel: B64.encode(sel),
        donnees: B64.encode(chiffrer(&cle, &clair)?),
    };
    serde_json::to_string_pretty(&e).map_err(|x| Erreur::Donnees(x.to_string()))
}

fn rand_sel() -> [u8; 16] {
    let n = Aes256Gcm::generate_nonce(&mut OsRng);
    let m = Aes256Gcm::generate_nonce(&mut OsRng);
    let mut s = [0u8; 16];
    s[..12].copy_from_slice(&n);
    s[12..].copy_from_slice(&m[..4]);
    s
}

pub fn importer(texte: &str, mot_de_passe: &str) -> Result<Donnees, Erreur> {
    let e: Export =
        serde_json::from_str(texte).map_err(|_| Erreur::Entree("ce fichier n’est pas un export de Reflet".into()))?;
    if e.format != "reflet-export" {
        return Err(Erreur::Entree("ce fichier n’est pas un export de Reflet".into()));
    }
    let sel = B64.decode(e.sel).map_err(|x| Erreur::Donnees(x.to_string()))?;
    let cle = cle_de(mot_de_passe, &sel)?;
    let chiffre = B64.decode(e.donnees).map_err(|x| Erreur::Donnees(x.to_string()))?;
    let clair = dechiffrer(&cle, &chiffre).map_err(|_| Erreur::Entree("mot de passe incorrect".into()))?;
    serde_json::from_slice(&clair).map_err(|x| Erreur::Donnees(x.to_string()))
}

/// Fusion d'un import : le profil importé l'emporte s'il n'est pas vide ; listes réunies.
pub fn fusionner(mut actuel: Donnees, import: Donnees) -> Donnees {
    if import.profil != Profil::default() {
        actuel.profil = import.profil;
    }
    for f in import.fuites {
        if !actuel.fuites.iter().any(|x| x.courriel == f.courriel && x.nom == f.nom) {
            actuel.fuites.push(f);
        }
    }
    for (k, v) in import.exposition {
        actuel.exposition.entry(k).or_insert(v);
    }
    for (k, v) in import.hygiene {
        actuel.hygiene.entry(k).or_insert(v);
    }
    for t in import.trouvailles {
        if !actuel.trouvailles.iter().any(|x| x.id == t.id) {
            actuel.trouvailles.push(t);
        }
    }
    for h in import.historique {
        if !actuel.historique.iter().any(|x| x.genre == h.genre && x.cle == h.cle) {
            actuel.historique.push(h);
        }
    }
    let m = import.memoire;
    actuel.memoire.ecartees.extend(m.ecartees);
    for (k, v) in m.connues {
        actuel.memoire.connues.entry(k).or_insert(v);
    }
    actuel.memoire.bilan = actuel.memoire.bilan.or(m.bilan);
    if actuel.memoire.comptes.is_empty() {
        (actuel.memoire.comptes, actuel.memoire.comptes_le) = (m.comptes, m.comptes_le);
    }
    actuel.verifications.extend(import.verifications);
    actuel
}

// ---------- Clé d'API facultative de Firecrawl ----------

pub fn lire_cle_firecrawl() -> Option<String> {
    lire_cle(COMPTE_FIRECRAWL)
}

pub fn ecrire_cle_firecrawl(cle: &str) -> Result<(), Erreur> {
    ecrire_cle(COMPTE_FIRECRAWL, cle)
}

pub fn effacer_cles() -> Result<(), Erreur> {
    ecrire_cle(COMPTE_FIRECRAWL, "")?;
    COMPTES_ANCIENS.iter().try_for_each(|c| ecrire_cle(c, ""))
}

fn lire_cle(compte: &str) -> Option<String> {
    entree(compte).ok()?.get_password().ok().filter(|s| !s.is_empty())
}

fn ecrire_cle(compte: &str, cle: &str) -> Result<(), Erreur> {
    let e = entree(compte)?;
    if cle.trim().is_empty() {
        return match e.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(x) => Err(Erreur::Donnees(x.to_string())),
        };
    }
    e.set_password(cle.trim()).map_err(|x| Erreur::Donnees(x.to_string()))
}

/// Verrou d'écriture (ADR 0007) : la fenêtre et la veille hebdomadaire n'écrivent pas ensemble.
/// Gardé tant que le fichier rendu existe ; `None` s'il est déjà pris.
pub fn verrou(dossier: &Path) -> Option<std::fs::File> {
    std::fs::create_dir_all(dossier).ok()?;
    let f =
        std::fs::File::options().create(true).truncate(false).write(true).open(dossier.join("reflet.verrou")).ok()?;
    f.try_lock().ok().map(|()| f)
}

/// Dossier des données : `%APPDATA%\Reflet`.
pub fn dossier_donnees() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| Path::new(".").to_path_buf()).join("Reflet")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("reflet-essai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn aller_retour_chiffre() {
        let dossier = temp();
        let coffre = Coffre::nouveau(&dossier, Box::new(CleFixe([7; 32])));
        let mut d = coffre.lire().unwrap();
        d.profil.prenom = "Marie".into();
        d.profil.courriels = vec!["marie@exemple.nc".into()];
        coffre.ecrire(&d).unwrap();
        let brut = std::fs::read(coffre.chemin()).unwrap();
        assert!(!String::from_utf8_lossy(&brut).contains("marie@exemple.nc"));
        assert_eq!(coffre.lire().unwrap().profil.prenom, "Marie");
        let autre = Coffre::nouveau(&dossier, Box::new(CleFixe([8; 32])));
        assert!(autre.lire().is_err());
        coffre.tout_effacer().unwrap();
        assert!(!coffre.chemin().exists());
    }

    #[test]
    fn export_import() {
        let mut d = Donnees::default();
        d.profil.prenom = "Marie".into();
        assert!(exporter(&d, "court").is_err());
        let e = exporter(&d, "phrase de passe").unwrap();
        assert!(!e.contains("Marie"));
        assert!(importer(&e, "mauvais mot").is_err());
        assert_eq!(importer(&e, "phrase de passe").unwrap().profil.prenom, "Marie");
    }

    #[test]
    fn verrou_exclusif() {
        let d = std::env::temp_dir().join(format!("reflet-verrou-{}", std::process::id()));
        let v = verrou(&d).unwrap();
        assert!(verrou(&d).is_none());
        drop(v);
        assert!(verrou(&d).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn purge_du_cache() {
        let mut d = Donnees::default();
        d.cache.insert("vieux".into(), EnCache { le: "2020-01-01T00:00:00".into(), valeur: serde_json::Value::Null });
        d.cache.insert("neuf".into(), EnCache { le: maintenant(), valeur: serde_json::Value::Null });
        d.purger();
        assert!(d.cache.contains_key("neuf"));
        assert!(!d.cache.contains_key("vieux"));
    }
}
