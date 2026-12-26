//! Application Reflet : la fenêtre Tauri branchée sur `reflet-core`. Rien d'autre que de la colle :
//! chaque commande lit ou écrit le coffre et appelle le cœur.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod hebdo;
mod navigateur;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use reflet_core::comptes::{self, Compte};
use reflet_core::contact;
use reflet_core::courriel::{self, AnalyseCourriel};
use reflet_core::demandes;
use reflet_core::domaine;
use reflet_core::entreprise::{self, Candidat, FicheEntreprise};
use reflet_core::exposition::{self, Demarche};
use reflet_core::fuites::{self, Fuite};
use reflet_core::hygiene::{self, Courriers, Theme};
use reflet_core::memoire::Resume;
use reflet_core::moi::{self, Profil};
use reflet_core::numeros::{self, Requete};
use reflet_core::photos::{self, Album, Examen};
use reflet_core::recherches::{self, Recherche};
use reflet_core::registres::{self, Inscription};
use reflet_core::reseau::{Client, EntreeJournal, Journal};
use reflet_core::stockage::{self, CleTrousseau, Coffre, Donnees, EnCache, EtatFiche, Historique, Trouvaille};
use reflet_core::suivi::{Arret, Suivi};
use reflet_core::veille::{self, Bilan, Page};
use reflet_core::{maintenant, site, telephones, variantes};

struct Service {
    coffre: Coffre,
    donnees: Mutex<Donnees>,
    client: Client,
    documents: PathBuf,
    arret: Arret,
    en_cours: AtomicBool,
    /// Tient la veille hebdomadaire à l'écart tant que Reflet est ouvert.
    _verrou: Option<std::fs::File>,
}

pub use navigateur::{ORIGINE as ORIGINE_EXTENSION, relayer};

pub use hebdo::ARGUMENT as ARGUMENT_VEILLE;

type R<T> = Result<T, String>;

fn texte<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

impl Service {
    fn lire<T>(&self, f: impl FnOnce(&Donnees) -> T) -> R<T> {
        let d = self.donnees.lock().map_err(texte)?;
        Ok(f(&d))
    }

    /// Modifie les données puis les enregistre, journal compris.
    fn ecrire<T>(&self, f: impl FnOnce(&mut Donnees) -> R<T>) -> R<T> {
        let mut d = self.donnees.lock().map_err(texte)?;
        let r = f(&mut d)?;
        d.journal = self.client.journal.entrees();
        self.coffre.ecrire(&d).map_err(texte)?;
        Ok(r)
    }

    /// Refuse pendant une vérification, qui écrirait par-dessus.
    fn au_repos(&self) -> R<()> {
        if self.en_cours.load(Ordering::Acquire) {
            return Err("Arrêtez d’abord la vérification en cours".into());
        }
        Ok(())
    }

    fn en_cache<T: serde::de::DeserializeOwned>(&self, cle: &str) -> Option<T> {
        self.lire(|d| d.cache.get(cle).and_then(|c| serde_json::from_value(c.valeur.clone()).ok())).ok().flatten()
    }

    fn garder<T: Serialize>(&self, cle: &str, v: &T) -> R<()> {
        let valeur = serde_json::to_value(v).map_err(texte)?;
        self.ecrire(|d| {
            d.cache.insert(cle.to_string(), EnCache { le: maintenant(), valeur });
            Ok(())
        })
    }
}

// ---------- Accueil et premier lancement ----------

#[derive(Serialize)]
struct EtatInitial {
    version: String,
    premier_lancement_fait: bool,
    profil: Profil,
    services: Vec<(String, String)>,
    fuites_a_traiter: usize,
    derniere_verification: String,
    hygiene_faites: usize,
    hygiene_total: usize,
    historique: Vec<Historique>,
    /// Pages gardées qui montrent des coordonnées, et celles jamais vues avant.
    pages_exposees: usize,
    pages_nouvelles: usize,
    /// Celles dont le retrait n'est pas encore demandé.
    pages_a_traiter: usize,
    comptes: usize,
    /// Demandes : à envoyer, sans réponse depuis un mois, page disparue à confirmer.
    a_demander: usize,
    a_relancer: usize,
    a_confirmer: usize,
    derniere: Option<Resume>,
    veille_hebdo: bool,
}

/// Un mois sans réponse depuis la demande, ou depuis la relance. Une page disparue ne se relance pas.
fn a_relancer(t: &Trouvaille) -> bool {
    let depuis = if t.relancee_le.is_empty() { &t.demandee_le } else { &t.relancee_le };
    t.etat == "demandee"
        && t.releve != "disparue"
        && reflet_core::constats::jours_depuis(depuis).is_some_and(|j| j > 30)
}

#[tauri::command]
fn etat_initial(s: State<'_, Service>) -> R<EtatInitial> {
    let themes = hygiene::themes().map_err(texte)?;
    s.lire(|d| {
        let fiches: Vec<&hygiene::Fiche> = themes
            .iter()
            .flat_map(|t| t.fiches.iter())
            .filter(|f| hygiene::concerne(f, &d.profil.services))
            .filter(|f| d.hygiene.get(&f.id).is_none_or(|e| e.etat != "sans-objet"))
            .collect();
        EtatInitial {
            version: env!("CARGO_PKG_VERSION").into(),
            premier_lancement_fait: d.reglages.premier_lancement_fait,
            profil: d.profil.clone(),
            services: moi::SERVICES.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect(),
            fuites_a_traiter: d.fuites.iter().filter(|f| f.etat != "traitee").count(),
            derniere_verification: d.verifications.values().max().cloned().unwrap_or_default(),
            hygiene_faites: fiches.iter().filter(|f| d.hygiene.get(&f.id).is_some_and(|e| e.etat == "fait")).count(),
            hygiene_total: fiches.len(),
            historique: d.historique.clone(),
            pages_exposees: d.memoire.pages().filter(|p| veille::sensible(p)).count(),
            pages_nouvelles: d.memoire.pages().filter(|p| veille::sensible(p) && p.nouvelle).count(),
            pages_a_traiter: {
                let demandees: std::collections::HashSet<String> =
                    d.trouvailles.iter().map(|t| veille::cle_page(&t.adresse)).collect();
                d.memoire
                    .pages()
                    .filter(|p| veille::sensible(p) && !demandees.contains(&veille::cle_page(&p.adresse)))
                    .count()
            },
            comptes: d.memoire.comptes.iter().filter(|c| !d.memoire.ecartee(&c.adresse)).count(),
            a_demander: d.trouvailles.iter().filter(|t| t.etat == "a-demander").count(),
            a_relancer: d.trouvailles.iter().filter(|t| a_relancer(t)).count(),
            a_confirmer: d.trouvailles.iter().filter(|t| demandes::ouverte(t) && t.releve == "disparue").count(),
            derniere: d.memoire.derniere.clone(),
            veille_hebdo: d.reglages.veille_hebdo,
        }
    })
}

#[tauri::command]
fn terminer_premier_lancement(s: State<'_, Service>) -> R<()> {
    s.ecrire(|d| {
        d.reglages.premier_lancement_fait = true;
        Ok(())
    })
}

// ---------- Moi ----------

#[tauri::command]
fn profil_enregistrer(s: State<'_, Service>, profil: Profil) -> R<Profil> {
    let p = profil.valider().map_err(texte)?;
    s.ecrire(|d| {
        // Les fuites et vérifications d'une adresse retirée du profil s'en vont avec elle.
        d.fuites.retain(|f| p.courriels.contains(&f.courriel));
        d.verifications.retain(|c, _| p.courriels.contains(c));
        let cles = cles_exposition(&p);
        d.exposition.retain(|c, _| cles.contains(c));
        let avant = d.profil.clone();
        d.memoire.suivre_profil(&avant, &p);
        d.profil = p.clone();
        Ok(p)
    })
}

#[derive(Serialize)]
struct ResultatVerification {
    courriel: String,
    /// « verifiee », « deja », « erreur ».
    statut: String,
    message: String,
    nouvelles: usize,
}

#[tauri::command]
async fn fuites_verifier(s: State<'_, Service>) -> R<Vec<ResultatVerification>> {
    verifier_fuites(&s, &Suivi::nouveau(Arret::default(), |_| {})).await
}

async fn verifier_fuites(s: &Service, suivi: &Suivi) -> R<Vec<ResultatVerification>> {
    let (courriels, verifications) = s.lire(|d| (d.profil.courriels.clone(), d.verifications.clone()))?;
    let mut sortie = Vec::new();
    for (i, c) in courriels.iter().enumerate() {
        if suivi.arret.demande() {
            break;
        }
        suivi.avancer("fuites", i, courriels.len(), None);
        if !moi::peut_verifier(verifications.get(c).map(String::as_str)) {
            sortie.push(ResultatVerification {
                courriel: c.clone(),
                statut: "deja".into(),
                message: "Déjà vérifiée aujourd’hui".into(),
                nouvelles: 0,
            });
            continue;
        }
        if i > 0 {
            // LeakCheck : une requête par seconde.
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        }
        match fuites::chercher(&s.client, c).await {
            Ok((trouvees, message)) => {
                let nouvelles = s.ecrire(|d| {
                    let n = fuites::ajouter(&mut d.fuites, trouvees);
                    // Une vérification partielle peut être relancée tout de suite.
                    if message.is_empty() {
                        d.verifications.insert(c.clone(), maintenant());
                    }
                    Ok(n)
                })?;
                sortie.push(ResultatVerification {
                    courriel: c.clone(),
                    statut: "verifiee".into(),
                    message,
                    nouvelles,
                });
            }
            Err(e) => sortie.push(ResultatVerification {
                courriel: c.clone(),
                statut: "erreur".into(),
                message: e.to_string(),
                nouvelles: 0,
            }),
        }
    }
    Ok(sortie)
}

#[derive(Serialize)]
struct EtatFuites {
    fuites: Vec<Fuite>,
    verifications: std::collections::BTreeMap<String, String>,
}

#[tauri::command]
fn fuites_liste(s: State<'_, Service>) -> R<EtatFuites> {
    s.lire(|d| {
        let mut f = d.fuites.clone();
        f.sort_by(|a, b| (a.etat == "traitee").cmp(&(b.etat == "traitee")).then(b.date.cmp(&a.date)));
        EtatFuites { fuites: f, verifications: d.verifications.clone() }
    })
}

#[tauri::command]
fn fuite_marquer(s: State<'_, Service>, courriel: String, nom: String, etat: String) -> R<()> {
    s.ecrire(|d| {
        for f in d.fuites.iter_mut().filter(|f| f.courriel == courriel && f.nom == nom) {
            f.etat = if etat == "traitee" { "traitee".into() } else { "a-traiter".into() };
        }
        Ok(())
    })
}

#[tauri::command]
async fn mot_de_passe_verifier(s: State<'_, Service>, mot_de_passe: String) -> R<u64> {
    let r = moi::mot_de_passe(&s.client, &mot_de_passe).await.map_err(texte);
    s.ecrire(|_| Ok(()))?;
    r
}

#[derive(Serialize)]
struct HygieneVue {
    themes: Vec<Theme>,
    etats: std::collections::BTreeMap<String, EtatFiche>,
    services: Vec<String>,
}

#[tauri::command]
fn hygiene_lire(s: State<'_, Service>) -> R<HygieneVue> {
    let themes = hygiene::themes().map_err(texte)?;
    s.lire(|d| HygieneVue { themes, etats: d.hygiene.clone(), services: d.profil.services.clone() })
}

#[tauri::command]
fn hygiene_marquer(s: State<'_, Service>, id: String, etat: String) -> R<()> {
    if !["fait", "a-faire", "sans-objet"].contains(&etat.as_str()) {
        return Err("état inconnu".into());
    }
    s.ecrire(|d| {
        d.hygiene.insert(id, EtatFiche { etat, le: maintenant() });
        Ok(())
    })
}

#[tauri::command]
fn recherches_lire(s: State<'_, Service>) -> R<Vec<Recherche>> {
    s.lire(|d| recherches::preparer(&d.profil))
}

#[derive(Serialize)]
struct TrouvaillesVue {
    trouvailles: Vec<Trouvaille>,
    courriers: Courriers,
    territoire: String,
    nom: String,
}

#[tauri::command]
fn trouvailles_lire(s: State<'_, Service>) -> R<TrouvaillesVue> {
    let courriers = hygiene::courriers().map_err(texte)?;
    s.lire(|d| TrouvaillesVue {
        trouvailles: d.trouvailles.clone(),
        courriers,
        territoire: d.profil.territoire.clone(),
        nom: format!("{} {}", d.profil.prenom, d.profil.nom).trim().to_string(),
    })
}

#[tauri::command]
fn trouvaille_enregistrer(s: State<'_, Service>, trouvaille: Trouvaille) -> R<Trouvaille> {
    let mut t = trouvaille;
    let u = url::Url::parse(t.adresse.trim()).map_err(|_| "adresse de page invalide".to_string())?;
    if u.scheme() != "https" && u.scheme() != "http" {
        return Err("adresse de page invalide".into());
    }
    t.adresse = u.to_string();
    if t.id.is_empty() {
        t.id = format!("t{}", chrono_id());
        t.ajoutee_le = maintenant();
    }
    if t.etat.is_empty() {
        t.etat = "a-demander".into();
    }
    s.ecrire(|d| {
        if let Some(x) = d.trouvailles.iter_mut().find(|x| x.id == t.id) {
            *x = t.clone();
        } else {
            d.trouvailles.insert(0, t.clone());
        }
        Ok(t)
    })
}

fn chrono_id() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

#[tauri::command]
fn trouvaille_supprimer(s: State<'_, Service>, id: String) -> R<()> {
    s.ecrire(|d| {
        d.trouvailles.retain(|t| t.id != id);
        Ok(())
    })
}

// ---------- Mes données exposées (spec 010) ----------

#[derive(Serialize)]
struct LigneDonnee {
    cle: String,
    /// « nom », « telephone », « courriel », « naissance », « adresse ».
    genre: String,
    libelle: String,
    valeur: String,
    nature: String,
    /// « exposee », « rien », ou vide tant que rien n'a été cherché.
    etat: String,
    /// Pages du dernier bilan qui la montrent.
    pages: usize,
    /// Entrées des registres d'entreprises qui la montrent.
    registres: usize,
    le: String,
    fuites: usize,
}

#[derive(Serialize)]
struct ExpositionVue {
    lignes: Vec<LigneDonnee>,
    recherches: Vec<Recherche>,
    demarches: Vec<Demarche>,
    territoire: String,
}

fn cles_exposition(p: &Profil) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if !p.nom.is_empty() {
        v.push("nom".into());
    }
    v.extend(p.telephones.iter().map(|t| format!("tel:{}", t.numero)));
    v.extend(p.courriels.iter().map(|c| format!("courriel:{c}")));
    if !p.naissance.is_empty() {
        v.push("naissance".into());
    }
    if !p.adresse_postale.is_empty() {
        v.push("adresse".into());
    }
    v
}

fn lignes(d: &Donnees) -> Vec<LigneDonnee> {
    let p = &d.profil;
    let ligne = |cle: String, genre: &str, libelle: &str, valeur: String, nature: &str, fuites: usize| {
        let pages = d.memoire.pages().filter(|p| p.cles.contains(&cle)).count();
        let m = &d.memoire;
        let registres = m.registres.iter().filter(|r| !m.ecartee(&r.adresse) && r.cles.contains(&cle)).count();
        let (etat, le) = if pages > 0 || fuites > 0 || registres > 0 {
            ("exposee".to_string(), String::new())
        } else if let Some(b) = &d.memoire.bilan {
            // Une recherche coupée par la limite du jour ne permet pas de dire « rien ».
            (if b.restantes > 0 { "partiel" } else { "rien" }.to_string(), b.le.clone())
        } else {
            // État noté à la main avant la 2.3.
            let e = d.exposition.get(&cle).cloned().unwrap_or_default();
            (e.etat, e.le)
        };
        LigneDonnee {
            cle,
            genre: genre.into(),
            libelle: libelle.into(),
            valeur,
            nature: nature.into(),
            etat,
            pages,
            registres,
            le,
            fuites,
        }
    };
    let mut v = Vec::new();
    if !p.nom.is_empty() {
        v.push(ligne("nom".into(), "nom", "Votre nom", exposition::noms(p).join(", "), "", 0));
    }
    for t in &p.telephones {
        let nature = telephones::NATURES.iter().find(|(id, _)| *id == t.nature).map(|(_, l)| *l).unwrap_or("");
        v.push(ligne(
            format!("tel:{}", t.numero),
            "telephone",
            "Numéro de téléphone",
            telephones::lisible(&t.numero),
            nature,
            0,
        ));
    }
    for c in &p.courriels {
        let n = d.fuites.iter().filter(|f| &f.courriel == c && f.etat != "traitee").count();
        v.push(ligne(format!("courriel:{c}"), "courriel", "Adresse de courriel", c.clone(), "", n));
    }
    if !p.naissance.is_empty() {
        v.push(ligne("naissance".into(), "naissance", "Date de naissance", p.naissance.clone(), "", 0));
    }
    if !p.adresse_postale.is_empty() {
        v.push(ligne("adresse".into(), "adresse", "Adresse postale", p.adresse_postale.clone(), "", 0));
    }
    v
}

#[tauri::command]
fn exposition_lire(s: State<'_, Service>) -> R<ExpositionVue> {
    let demarches = exposition::demarches().map_err(texte)?;
    s.lire(|d| {
        let t = d.profil.territoire.clone();
        ExpositionVue {
            lignes: lignes(d),
            recherches: exposition::preparer(&d.profil),
            demarches: demarches.into_iter().filter(|x| x.territoire == "tous" || x.territoire == t).collect(),
            territoire: t,
        }
    })
}

/// Ajoute au profil un numéro erroné trouvé sur une page (spec 010).
#[tauri::command]
fn telephone_ajouter(s: State<'_, Service>, numero: String, nature: String) -> R<Profil> {
    s.ecrire(|d| {
        let mut p = d.profil.clone();
        p.telephones.push(telephones::Telephone { numero, nature });
        let p = p.valider().map_err(texte)?;
        d.profil = p.clone();
        Ok(p)
    })
}

// ---------- Entreprises et domaines ----------

#[tauri::command]
fn reconnaitre(saisie: String) -> Requete {
    numeros::reconnaitre(&saisie)
}

#[derive(Serialize)]
struct ResultatRecherche {
    candidats: Vec<Candidat>,
    erreurs: Vec<String>,
}

#[tauri::command]
async fn entreprise_chercher(s: State<'_, Service>, nom: String) -> R<ResultatRecherche> {
    if nom.trim().chars().count() < 3 {
        return Err("Tapez au moins 3 caractères".into());
    }
    let (candidats, erreurs) = entreprise::chercher(&s.client, nom.trim()).await;
    s.ecrire(|_| Ok(()))?;
    Ok(ResultatRecherche { candidats, erreurs })
}

#[tauri::command]
async fn entreprise_fiche(s: State<'_, Service>, saisie: String, forcer: bool) -> R<FicheEntreprise> {
    let requete = numeros::reconnaitre(&saisie);
    let cle = match &requete {
        Requete::Ridet { entreprise, .. } => format!("entreprise:nc:{entreprise}"),
        Requete::Siren(x) => format!("entreprise:france:{x}"),
        Requete::Siret(x) => format!("entreprise:france:{}", &x[..9]),
        _ => return Err("Ce n’est pas un numéro d’entreprise".into()),
    };
    if !forcer && let Some(f) = s.en_cache::<FicheEntreprise>(&cle) {
        return Ok(f);
    }
    let f = entreprise::fiche(&s.client, &requete).await.map_err(texte)?;
    s.garder(&cle, &f)?;
    let titre = if f.denomination.is_empty() { f.numero.clone() } else { f.denomination.clone() };
    s.ecrire(|d| {
        d.noter_historique("entreprise", &f.numero, &titre);
        Ok(())
    })?;
    Ok(f)
}

fn domaine_valide(d: &str) -> R<String> {
    numeros::domaine_enregistrable(d).ok_or_else(|| "Nom de domaine invalide".to_string())
}

async fn partie<T, F>(s: &Service, domaine: &str, nom: &str, forcer: bool, f: F) -> R<T>
where
    T: Serialize + serde::de::DeserializeOwned,
    F: std::future::Future<Output = Result<T, reflet_core::Erreur>>,
{
    let cle = format!("domaine:{domaine}:{nom}");
    if !forcer && let Some(v) = s.en_cache::<T>(&cle) {
        return Ok(v);
    }
    match f.await {
        Ok(v) => {
            s.garder(&cle, &v)?;
            Ok(v)
        }
        Err(e) => {
            s.ecrire(|_| Ok(()))?;
            Err(e.to_string())
        }
    }
}

#[tauri::command]
async fn domaine_enregistrement(s: State<'_, Service>, domaine: String, forcer: bool) -> R<domaine::Enregistrement> {
    let d = domaine_valide(&domaine)?;
    s.ecrire(|x| {
        x.noter_historique("domaine", &d, &d);
        Ok(())
    })?;
    partie(&s, &d, "enregistrement", forcer, domaine::enregistrement(&s.client, &d)).await
}

#[tauri::command]
async fn domaine_dns(s: State<'_, Service>, domaine: String, forcer: bool) -> R<domaine::Dns> {
    let d = domaine_valide(&domaine)?;
    partie(&s, &d, "dns", forcer, domaine::dns(&s.client, &d)).await
}

#[tauri::command]
async fn domaine_certificats(s: State<'_, Service>, domaine: String, forcer: bool) -> R<domaine::Certificats> {
    let d = domaine_valide(&domaine)?;
    partie(&s, &d, "certificats", forcer, domaine::certificats(&s.client, &d)).await
}

#[tauri::command]
async fn domaine_site(s: State<'_, Service>, domaine: String, forcer: bool) -> R<site::Site> {
    let d = domaine_valide(&domaine)?;
    partie(&s, &d, "site", forcer, site::analyser(&s.client, &d)).await
}

#[tauri::command]
async fn domaine_variantes(s: State<'_, Service>, domaine: String, forcer: bool) -> R<Vec<variantes::Variante>> {
    let d = domaine_valide(&domaine)?;
    partie(&s, &d, "variantes", forcer, variantes::existantes(&s.client, &d)).await
}

#[tauri::command]
fn courriel_analyser(saisie: String) -> AnalyseCourriel {
    courriel::analyser(&saisie)
}

#[tauri::command]
fn historique_effacer(s: State<'_, Service>) -> R<()> {
    s.ecrire(|d| {
        d.historique.clear();
        d.cache.clear();
        Ok(())
    })
}

// ---------- Recherche automatique (spec 011) ----------

#[derive(Serialize)]
struct VeilleVue {
    /// Nombre de requêtes qu'une recherche envoie au plus.
    questions: usize,
    /// Dernier bilan, sans les pages écartées.
    bilan: Option<Bilan>,
    ecartees: Vec<Page>,
    comptes: Vec<Compte>,
    comptes_ecartes: Vec<Compte>,
    comptes_le: String,
    registres: Vec<Inscription>,
    registres_ecartes: Vec<Inscription>,
    registres_le: String,
    derniere: Option<Resume>,
    en_cours: bool,
    /// Moteurs de l'extension compagnon, par leur nom.
    moteurs: Vec<String>,
}

#[tauri::command]
fn veille_lire(s: State<'_, Service>) -> R<VeilleVue> {
    let en_cours = s.en_cours.load(Ordering::Relaxed);
    s.lire(|d| {
        let m = &d.memoire;
        let mut bilan = m.bilan.clone();
        let mut ecartees = Vec::new();
        if let Some(b) = &mut bilan {
            (ecartees, b.pages) = std::mem::take(&mut b.pages).into_iter().partition(|p| m.ecartee(&p.adresse));
        }
        let (comptes_ecartes, comptes) = m.comptes.iter().cloned().partition(|c| m.ecartee(&c.adresse));
        let (registres_ecartes, registres) = m.registres.iter().cloned().partition(|r| m.ecartee(&r.adresse));
        VeilleVue {
            registres,
            registres_ecartes,
            registres_le: m.registres_le.clone(),
            questions: veille::questions(&d.profil).len(),
            bilan,
            ecartees,
            comptes,
            comptes_ecartes,
            comptes_le: m.comptes_le.clone(),
            derniere: m.derniere.clone(),
            en_cours,
            moteurs: navigateur::MOTEURS
                .iter()
                .filter(|(m, _)| d.reglages.moteurs.iter().any(|x| x == m))
                .map(|(_, n)| (*n).into())
                .collect(),
        }
    })
}

/// « Ce n'est pas moi », ou son annulation, pour une page ou un compte.
#[tauri::command]
fn veille_ecarter(s: State<'_, Service>, adresse: String, ecarter: bool) -> R<()> {
    s.ecrire(|d| {
        d.memoire.ecarter(&adresse, ecarter);
        Ok(())
    })
}

#[tauri::command]
fn veille_oublier(s: State<'_, Service>) -> R<()> {
    s.au_repos()?;
    s.ecrire(|d| {
        d.memoire = Default::default();
        Ok(())
    })
}

/// Fuites, recherche, comptes, puis relecture des demandes. Une étape en échec n'arrête pas les
/// autres : elle laisse un avertissement.
async fn tout_verifier_avec(s: &Service, suivi: &Suivi, avec_navigateur: bool) -> R<Resume> {
    let profil = s.lire(|d| d.profil.clone())?;
    if veille::questions(&profil).is_empty() {
        return Err("Ajoutez d’abord votre nom ou une adresse à votre profil".into());
    }
    let mut r = Resume { le: maintenant(), ..Default::default() };
    let premiere = s.lire(|d| d.memoire.vierge())?;
    for x in verifier_fuites(s, suivi).await? {
        r.nouvelles_fuites += x.nouvelles;
        if x.statut != "deja" && !x.message.is_empty() {
            r.avertissements.push(format!("Fuites, {} : {}", x.courriel, x.message));
        }
    }
    if !suivi.arret.demande() {
        let connues = s.lire(|d| d.memoire.bilan.as_ref().map(|b| b.pages.clone()).unwrap_or_default())?;
        let posees = s.lire(|d| d.memoire.posees.clone())?;
        let cle = stockage::lire_cle_firecrawl();
        match veille::chercher(&s.client, &profil, cle.as_deref(), &connues, &posees, suivi).await {
            Ok(b) => {
                r.limite = b.avertissement.starts_with(veille::LIMITE_DU_JOUR);
                if !b.avertissement.is_empty() {
                    r.avertissements.push(b.avertissement.clone());
                }
                r.nouvelles_pages = s.ecrire(|d| Ok(d.memoire.retenir(b)))?;
            }
            Err(e) => {
                r.limite = matches!(&e, reflet_core::Erreur::Refus(m) if m == veille::LIMITE_DU_JOUR);
                r.avertissements.push(format!("Recherche : {e}"));
            }
        }
    }
    if !suivi.arret.demande() {
        let (trouves, muets) = comptes::chercher(&s.client, &profil, suivi).await;
        if !muets.is_empty() && !suivi.arret.demande() {
            r.avertissements.push(format!("Comptes : pas de réponse de {}.", muets.join(", ")));
        }
        r.nouveaux_comptes = s.ecrire(|d| Ok(d.memoire.retenir_comptes(trouves, &muets, &r.le)))?;
    }
    if !suivi.arret.demande() {
        let (trouves, muets) = registres::chercher(&s.client, &profil, suivi).await;
        if !muets.is_empty() && !suivi.arret.demande() {
            r.avertissements.push(format!("Registres : pas de réponse de {}.", muets.join(", ")));
        }
        r.nouveaux_registres = s.ecrire(|d| Ok(d.memoire.retenir_registres(trouves, &muets, &r.le)))?;
    }
    let ouvertes: Vec<(String, String)> = s.lire(|d| {
        d.trouvailles.iter().filter(|t| demandes::ouverte(t)).map(|t| (t.id.clone(), t.adresse.clone())).collect()
    })?;
    for (i, (id, adresse)) in ouvertes.iter().enumerate() {
        if suivi.arret.demande() {
            break;
        }
        suivi.avancer("demandes", i, ouvertes.len(), None);
        r.demandes_disparues += usize::from(relire_demande(s, id, adresse).await?);
    }
    let moteurs = s.lire(|d| d.reglages.moteurs.clone())?;
    if avec_navigateur && !moteurs.is_empty() && !suivi.arret.demande() {
        chercher_par_le_navigateur(s, suivi, &profil, &moteurs, premiere, &mut r).await?;
    }
    r.arretee = suivi.arret.demande();
    s.ecrire(|d| {
        // Le profil a pu changer pendant la vérification.
        let actuel = d.profil.clone();
        d.memoire.suivre_profil(&profil, &actuel);
        d.memoire.derniere = Some(r.clone());
        Ok(())
    })?;
    Ok(r)
}

/// Recherches de l'extension compagnon (spec 018). En dernier : elles durent, et le reste est déjà gardé.
async fn chercher_par_le_navigateur(
    s: &Service,
    suivi: &Suivi,
    profil: &Profil,
    moteurs: &[String],
    premiere: bool,
    r: &mut Resume,
) -> R<()> {
    suivi.avancer("navigateur", 0, 0, None);
    let avance = Mutex::new((0, 0, Vec::new()));
    let vues = s.lire(|d| d.memoire.pages().cloned().collect::<Vec<Page>>())?;
    let recolte = navigateur::chercher(moteurs, veille::questions_navigateur(profil, &vues), &suivi.arret, |n| {
        let Ok(mut a) = avance.lock() else { return };
        match n {
            navigateur::Nouvelle::Avance(fait, total) => (a.0, a.1) = (fait, total),
            navigateur::Nouvelle::Controle(c) => a.2 = c,
        }
        suivi.controler(a.0, a.1, a.2.clone());
    })
    .await;
    r.avertissements.extend(recolte.avertissements);
    s.client.journal.noter(
        "Extension du navigateur",
        &moteurs.join(", "),
        &format!("{} liens reçus", recolte.liens.len()),
        Duration::ZERO,
    );
    let connues = s.lire(|d| d.memoire.bilan.as_ref().map(|b| b.pages.clone()).unwrap_or_default())?;
    let pages = veille::lire_liens(&s.client, profil, recolte.liens, &connues, "liens", suivi).await;
    if !pages.is_empty() {
        r.nouvelles_pages += s.ecrire(|d| Ok(d.memoire.completer(pages, &r.le, premiere)))?;
    }
    Ok(())
}

// ---------- Mes photos ailleurs (spec 016) ----------

#[tauri::command]
fn photos_lire(s: State<'_, Service>) -> R<Album> {
    s.lire(|d| {
        let mut a = d.memoire.album.clone();
        a.copies.retain(|c| !d.memoire.ecartee(&c.page));
        a
    })
}

#[tauri::command]
async fn photos_comparer(app: tauri::AppHandle, s: State<'_, Service>) -> R<Album> {
    if s.en_cours.swap(true, Ordering::AcqRel) {
        return Err("Une vérification est déjà en cours".into());
    }
    s.arret.lever();
    let suivi = Suivi::nouveau(s.arret.clone(), move |p| {
        let _ = app.emit("progression", p);
    });
    let avant = s.lire(|d| (d.memoire.album.clone(), d.memoire.comptes.clone(), d.profil.clone()));
    let r = match avant {
        Ok((album, comptes, profil)) => {
            let comptes: Vec<Compte> = s
                .lire(|d| comptes.into_iter().filter(|c| !d.memoire.ecartee(&c.adresse)).collect())
                .unwrap_or_default();
            let pages: Vec<Page> = s.lire(|d| d.memoire.pages().cloned().collect()).unwrap_or_default();
            let album = photos::comparer(&s.client, &album, &comptes, &pages, &suivi).await;
            s.ecrire(|d| {
                d.memoire.album = album.clone();
                let actuel = d.profil.clone();
                d.memoire.suivre_profil(&profil, &actuel);
                Ok(d.memoire.album.clone())
            })
        }
        Err(e) => Err(e),
    };
    s.en_cours.store(false, Ordering::Release);
    r
}

/// Empreinte et données cachées d'un fichier choisi. Le décodage d'une grande photo prend du temps.
#[tauri::command]
async fn photo_examiner(donnees: String) -> R<Examen> {
    tauri::async_runtime::spawn_blocking(move || photos::examiner(&donnees)).await.map_err(texte)?.map_err(texte)
}

#[tauri::command]
fn photo_suivre(s: State<'_, Service>, empreinte: String) -> R<()> {
    s.au_repos()?;
    s.ecrire(|d| photos::suivre(&mut d.memoire.album, &empreinte).map_err(texte))
}

#[tauri::command]
fn photo_retirer(s: State<'_, Service>, id: String) -> R<()> {
    s.au_repos()?;
    s.ecrire(|d| {
        photos::retirer(&mut d.memoire.album, &id);
        Ok(())
    })
}

/// Enregistre une copie sans données cachées dans Documents, sans jamais écraser un fichier.
#[tauri::command]
async fn photo_nettoyer(s: State<'_, Service>, donnees: String, nom: String) -> R<String> {
    let (octets, ext) = tauri::async_runtime::spawn_blocking(move || photos::nettoyer(&donnees))
        .await
        .map_err(texte)?
        .map_err(texte)?;
    let base = nom.rsplit_once('.').map_or(nom.as_str(), |(b, _)| b);
    let base = match nom_de_fichier(base) {
        b if b.is_empty() => "photo".to_string(),
        b => b,
    };
    let dossier = dossier_documents(&s)?;
    let chemin = (1..1000)
        .map(|i| dossier.join(if i == 1 { format!("{base}-propre.{ext}") } else { format!("{base}-propre-{i}.{ext}") }))
        .find(|c| !c.exists())
        .ok_or("Trop de copies du même nom")?;
    std::fs::write(&chemin, octets).map_err(texte)?;
    Ok(chemin.display().to_string())
}

/// Relit la page d'une demande ; vrai si elle vient de disparaître.
async fn relire_demande(s: &Service, id: &str, adresse: &str) -> R<bool> {
    let l = demandes::relire(&s.client, adresse).await;
    s.ecrire(|d| {
        let p = d.profil.clone();
        Ok(d.trouvailles.iter_mut().find(|t| t.id == id).is_some_and(|t| demandes::noter(&p, t, &l)))
    })
}

#[tauri::command]
async fn tout_verifier(app: tauri::AppHandle, s: State<'_, Service>) -> R<Resume> {
    if s.en_cours.swap(true, Ordering::AcqRel) {
        return Err("Une vérification est déjà en cours".into());
    }
    s.arret.lever();
    let suivi = Suivi::nouveau(s.arret.clone(), move |p| {
        let _ = app.emit("progression", p);
    });
    let r = tout_verifier_avec(&s, &suivi, true).await;
    s.en_cours.store(false, Ordering::Release);
    r
}

#[tauri::command]
fn verification_arreter(s: State<'_, Service>) {
    s.arret.demander();
}

#[tauri::command]
async fn demande_relire(s: State<'_, Service>, id: String) -> R<Trouvaille> {
    let adresse = trouvaille(&s, &id)?.adresse;
    relire_demande(&s, &id, &adresse).await?;
    trouvaille(&s, &id)
}

fn trouvaille(s: &Service, id: &str) -> R<Trouvaille> {
    s.lire(|d| d.trouvailles.iter().find(|t| t.id == id).cloned())?.ok_or_else(|| "Demande introuvable".into())
}

/// Cherche à qui écrire, et le retient pour toutes les demandes du même site.
#[tauri::command]
async fn demande_contact(s: State<'_, Service>, id: String) -> R<contact::Contact> {
    let t = trouvaille(&s, &id)?;
    let profil = s.lire(|d| d.profil.clone())?;
    let r = contact::chercher(&s.client, &profil, &t.adresse).await.map_err(texte);
    let hote = veille::hote_public(&t.adresse);
    s.ecrire(|d| {
        if let Ok(c) = &r {
            for x in d.trouvailles.iter_mut().filter(|x| veille::hote_public(&x.adresse) == hote) {
                x.contact = c.clone();
            }
        }
        Ok(())
    })?;
    r
}

// ---------- Vérification hebdomadaire (spec 014) ----------

#[tauri::command]
fn veille_hebdo_regler(s: State<'_, Service>, active: bool) -> R<()> {
    if active {
        hebdo::creer(&std::env::current_exe().map_err(texte)?).map_err(texte)?;
    } else {
        hebdo::supprimer().map_err(texte)?;
    }
    s.ecrire(|d| {
        d.reglages.veille_hebdo = active;
        Ok(())
    })
}

// ---------- Extension compagnon (spec 018) ----------

/// Active les moteurs choisis ; une liste vide retire l'extension.
#[tauri::command]
fn navigateur_regler(s: State<'_, Service>, moteurs: Vec<String>) -> R<()> {
    s.au_repos()?;
    let choisis: Vec<String> =
        navigateur::MOTEURS.iter().map(|(m, _)| (*m).to_string()).filter(|m| moteurs.contains(m)).collect();
    if choisis.is_empty() {
        navigateur::retirer().map_err(texte)?;
    } else {
        navigateur::installer(&std::env::current_exe().map_err(texte)?).map_err(texte)?;
    }
    s.ecrire(|d| {
        d.reglages.moteurs = choisis;
        Ok(())
    })
}

#[tauri::command]
async fn navigateur_tester(s: State<'_, Service>) -> R<bool> {
    s.au_repos()?;
    Ok(navigateur::tester().await)
}

#[tauri::command]
fn navigateur_dossier(app: tauri::AppHandle) -> R<()> {
    app.opener().open_path(navigateur::dossier().display().to_string(), None::<&str>).map_err(texte)
}

/// Fichier posé par la fenêtre pour que la veille en cours lui laisse la place.
fn signal_arret() -> PathBuf {
    stockage::dossier_donnees().join("veille.arret")
}

/// Le verrou des données ; si la veille le tient, lui demande de s'arrêter et attend un peu.
fn prendre_la_main() -> Option<std::fs::File> {
    let dossier = stockage::dossier_donnees();
    let mut v = stockage::verrou(&dossier);
    if v.is_none() {
        let _ = std::fs::write(signal_arret(), "");
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(250));
            v = stockage::verrou(&dossier);
            if v.is_some() {
                break;
            }
        }
        let _ = std::fs::remove_file(signal_arret());
    }
    v
}

fn service(documents: PathBuf, verrou: Option<std::fs::File>) -> R<Service> {
    let journal = Journal::default();
    let client = Client::nouveau(journal.clone()).map_err(texte)?;
    let coffre = Coffre::nouveau(stockage::dossier_donnees(), Box::new(CleTrousseau));
    let donnees = coffre.lire().map_err(texte)?;
    journal.remplacer(donnees.journal.clone());
    Ok(Service {
        coffre,
        donnees: Mutex::new(donnees),
        client,
        documents,
        arret: Arret::default(),
        en_cours: AtomicBool::new(false),
        _verrou: verrou,
    })
}

/// `reflet-app.exe --veille` : vérifie sans fenêtre, notifie s'il y a du nouveau, se termine.
pub fn veiller() {
    // Reflet est ouvert : l'utilisateur vérifie lui-même.
    let Some(verrou) = stockage::verrou(&stockage::dossier_donnees()) else { return };
    let _ = std::fs::remove_file(signal_arret());
    let Ok(s) = service(PathBuf::new(), Some(verrou)) else { return };
    if !s.lire(|d| d.reglages.veille_hebdo).unwrap_or(false) {
        return;
    }
    let Ok(moteur) = tokio::runtime::Runtime::new() else { return };
    let resume = moteur.block_on(async {
        let suivi = Suivi::nouveau(s.arret.clone(), |_| {});
        let guet = async {
            while !signal_arret().exists() {
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
            s.arret.demander();
            std::future::pending::<()>().await;
        };
        tokio::select! {
            r = tout_verifier_avec(&s, &suivi, false) => r.ok(),
            () = guet => None,
        }
    });
    // Rend les données avant d'attendre un clic.
    drop(s);
    if let Some(texte) = resume.filter(|r| !r.arretee).and_then(|r| hebdo::message(&r))
        && hebdo::notifier(&texte)
        && let Ok(exe) = std::env::current_exe()
    {
        let _ = std::process::Command::new(exe).spawn();
    }
}

#[tauri::command]
fn cle_firecrawl_enregistrer(cle: String) -> R<()> {
    stockage::ecrire_cle_firecrawl(&cle).map_err(texte)
}

#[tauri::command]
async fn cle_firecrawl_tester(s: State<'_, Service>) -> R<String> {
    let cle = stockage::lire_cle_firecrawl().ok_or("Aucune clé enregistrée")?;
    let r = veille::tester(&s.client, &cle).await.map_err(texte);
    s.ecrire(|_| Ok(()))?;
    r.map(|()| "Clé valide".to_string())
}

// ---------- Réglages, journal, données ----------

#[derive(Serialize)]
struct ReglagesVue {
    conservation_jours: u32,
    veille_hebdo: bool,
    a_cle_firecrawl: bool,
    /// Moteurs activés dans l'extension, et moteurs proposés (clé, nom).
    moteurs: Vec<String>,
    moteurs_proposes: Vec<(String, String)>,
    dossier_extension: String,
    taille: u64,
    dossier: String,
    hotes: Vec<String>,
}

#[tauri::command]
fn reglages_lire(s: State<'_, Service>) -> R<ReglagesVue> {
    s.lire(|d| ReglagesVue {
        conservation_jours: d.reglages.conservation_jours,
        veille_hebdo: d.reglages.veille_hebdo,
        moteurs: d.reglages.moteurs.clone(),
        moteurs_proposes: navigateur::MOTEURS.iter().map(|(m, n)| ((*m).into(), (*n).into())).collect(),
        dossier_extension: navigateur::dossier().display().to_string(),
        a_cle_firecrawl: stockage::lire_cle_firecrawl().is_some(),
        taille: s.coffre.taille(),
        dossier: s.coffre.chemin().display().to_string(),
        hotes: reflet_core::reseau::HOTES_FIXES.iter().map(|h| (*h).to_string()).collect(),
    })
}

/// Sur demande seulement : Reflet ne cherche jamais de mise à jour tout seul.
#[tauri::command]
async fn version_chercher(s: State<'_, Service>) -> R<reflet_core::version::Nouveaute> {
    let r = reflet_core::version::chercher(&s.client, env!("CARGO_PKG_VERSION")).await.map_err(texte);
    s.ecrire(|_| Ok(()))?;
    r
}

#[tauri::command]
fn reglages_conservation(s: State<'_, Service>, jours: u32) -> R<()> {
    if !(1..=90).contains(&jours) {
        return Err("Entre 1 et 90 jours".into());
    }
    s.ecrire(|d| {
        d.reglages.conservation_jours = jours;
        d.purger();
        Ok(())
    })
}

#[tauri::command]
fn journal_lire(s: State<'_, Service>) -> Vec<EntreeJournal> {
    let mut j = s.client.journal.entrees();
    j.reverse();
    j
}

#[tauri::command]
fn journal_effacer(s: State<'_, Service>) -> R<()> {
    s.client.journal.vider();
    s.ecrire(|_| Ok(()))
}

fn dossier_documents(s: &Service) -> R<PathBuf> {
    let d = s.documents.join("Reflet");
    std::fs::create_dir_all(&d).map_err(texte)?;
    Ok(d)
}

fn nom_de_fichier(nom: &str) -> String {
    let propre: String =
        nom.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect();
    propre.trim_matches('-').chars().take(80).collect()
}

#[tauri::command]
fn donnees_exporter(s: State<'_, Service>, mot_de_passe: String) -> R<String> {
    let d = s.lire(Clone::clone)?;
    let texte_export = stockage::exporter(&d, &mot_de_passe).map_err(texte)?;
    let chemin = dossier_documents(&s)?.join(format!("reflet-export-{}.json", reflet_core::aujourdhui()));
    std::fs::write(&chemin, texte_export).map_err(texte)?;
    Ok(chemin.display().to_string())
}

#[tauri::command]
fn donnees_importer(s: State<'_, Service>, contenu: String, mot_de_passe: String, fusion: bool) -> R<()> {
    s.au_repos()?;
    let import = stockage::importer(&contenu, &mot_de_passe).map_err(texte)?;
    s.ecrire(|d| {
        let actuel = std::mem::take(d);
        // La tâche planifiée est propre à cet ordinateur.
        let veille_hebdo = actuel.reglages.veille_hebdo;
        *d = if fusion { stockage::fusionner(actuel, import) } else { import };
        d.reglages.veille_hebdo = veille_hebdo;
        d.version = 1;
        Ok(())
    })
}

#[tauri::command]
fn tout_effacer(s: State<'_, Service>) -> R<()> {
    s.au_repos()?;
    hebdo::supprimer().map_err(texte)?;
    navigateur::retirer().map_err(texte)?;
    s.coffre.tout_effacer().map_err(texte)?;
    stockage::effacer_cles().map_err(texte)?;
    s.client.journal.vider();
    let mut d = s.donnees.lock().map_err(texte)?;
    *d = Donnees { version: 1, ..Default::default() };
    Ok(())
}

#[tauri::command]
fn rapport_enregistrer(s: State<'_, Service>, nom: String, html: String) -> R<String> {
    let chemin = dossier_documents(&s)?.join(format!("{}.html", nom_de_fichier(&nom)));
    std::fs::write(&chemin, html).map_err(texte)?;
    Ok(chemin.display().to_string())
}

#[tauri::command]
fn ouvrir_lien(app: tauri::AppHandle, adresse: String) -> R<()> {
    let u = url::Url::parse(&adresse).map_err(|_| "Adresse invalide".to_string())?;
    // http compris : une page trouvée peut être sur un vieux site, et le navigateur la protège.
    if !matches!(u.scheme(), "https" | "http" | "mailto") {
        return Err("Seules les adresses web s’ouvrent".into());
    }
    app.opener().open_url(u.as_str(), None::<&str>).map_err(texte)
}

#[tauri::command]
fn ouvrir_fichier(app: tauri::AppHandle, s: State<'_, Service>, chemin: String) -> R<()> {
    let p = PathBuf::from(&chemin);
    let dossier = dossier_documents(&s)?;
    if !p.starts_with(&dossier) {
        return Err("Fichier hors du dossier de Reflet".into());
    }
    app.opener().open_path(p.display().to_string(), None::<&str>).map_err(texte)
}

#[tauri::command]
fn montrer_dossier(app: tauri::AppHandle, s: State<'_, Service>) -> R<()> {
    let dossier = dossier_documents(&s)?;
    app.opener().open_path(dossier.display().to_string(), None::<&str>).map_err(texte)
}

#[tauri::command]
fn ping() -> &'static str {
    "ok"
}

/// Lance la fenêtre.
pub fn lancer() {
    let resultat = tauri::Builder::default()
        // Deux fenêtres écraseraient leurs données : la seconde ramène la première.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(f) = app.get_webview_window("principale") {
                let _ = f.unminimize();
                let _ = f.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let documents = app.path().document_dir().unwrap_or_else(|_| stockage::dossier_donnees());
            let mut verrou = prendre_la_main();
            let s = match service(documents.clone(), verrou.take()) {
                Ok(s) => s,
                Err(_) => {
                    // Données illisibles : mises de côté, jamais écrasées.
                    let f = stockage::dossier_donnees().join("donnees.bin");
                    if f.exists() {
                        std::fs::rename(&f, f.with_file_name(format!("donnees-illisibles-{}.bin", chrono_id())))?;
                    }
                    service(documents, stockage::verrou(&stockage::dossier_donnees()))?
                }
            };
            // Nouvelle version ou version portable déplacée : l'extension suit.
            if s.lire(|d| !d.reglages.moteurs.is_empty()).unwrap_or(false)
                && let Ok(exe) = std::env::current_exe()
            {
                let _ = navigateur::installer(&exe);
            }
            app.manage(s);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            etat_initial,
            terminer_premier_lancement,
            profil_enregistrer,
            fuites_verifier,
            fuites_liste,
            fuite_marquer,
            mot_de_passe_verifier,
            hygiene_lire,
            hygiene_marquer,
            recherches_lire,
            trouvailles_lire,
            trouvaille_enregistrer,
            trouvaille_supprimer,
            exposition_lire,
            telephone_ajouter,
            reconnaitre,
            entreprise_chercher,
            entreprise_fiche,
            domaine_enregistrement,
            domaine_dns,
            domaine_certificats,
            domaine_site,
            domaine_variantes,
            courriel_analyser,
            historique_effacer,
            reglages_lire,
            reglages_conservation,
            veille_lire,
            veille_ecarter,
            veille_oublier,
            tout_verifier,
            verification_arreter,
            demande_relire,
            demande_contact,
            veille_hebdo_regler,
            photos_lire,
            photos_comparer,
            photo_examiner,
            photo_suivre,
            photo_retirer,
            photo_nettoyer,
            navigateur_regler,
            navigateur_tester,
            navigateur_dossier,
            cle_firecrawl_enregistrer,
            cle_firecrawl_tester,
            version_chercher,
            journal_lire,
            journal_effacer,
            donnees_exporter,
            donnees_importer,
            tout_effacer,
            rapport_enregistrer,
            ouvrir_lien,
            ouvrir_fichier,
            montrer_dossier,
        ])
        .run(tauri::generate_context!());
    if let Err(e) = resultat {
        eprintln!("Reflet n’a pas pu démarrer : {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_disparue_jamais_a_relancer() {
        let mut t = Trouvaille {
            etat: "demandee".into(),
            demandee_le: "2020-01-01".into(),
            releve: "visible".into(),
            ..Default::default()
        };
        assert!(a_relancer(&t));
        t.releve = "disparue".into();
        assert!(!a_relancer(&t));
    }

    #[test]
    fn noms_de_fichiers_propres() {
        assert_eq!(nom_de_fichier("Fiche OPT : 0132720 / test"), "Fiche-OPT---0132720---test");
        assert!(!nom_de_fichier("../../etc").contains('/'));
    }
}
