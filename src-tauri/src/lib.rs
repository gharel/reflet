//! Application Reflet : la fenêtre Tauri branchée sur `reflet-core`. Rien d'autre que de la colle :
//! chaque commande lit ou écrit le coffre et appelle le cœur.

#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

use reflet_core::courriel::{self, AnalyseCourriel};
use reflet_core::domaine;
use reflet_core::entreprise::{self, Candidat, FicheEntreprise};
use reflet_core::exposition::{self, Demarche};
use reflet_core::hygiene::{self, Courriers, Theme};
use reflet_core::moi::{self, Fuite, Profil};
use reflet_core::numeros::{self, Requete};
use reflet_core::recherches::{self, Recherche};
use reflet_core::reseau::{Client, EntreeJournal, Journal};
use reflet_core::stockage::{self, CleTrousseau, Coffre, Donnees, EnCache, EtatFiche, Historique, Trouvaille};
use reflet_core::veille::{self, Bilan};
use reflet_core::{maintenant, site, telephones, variantes};

struct Service {
    coffre: Coffre,
    donnees: Mutex<Donnees>,
    client: Client,
    documents: PathBuf,
}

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
    a_cle_hibp: bool,
    fuites_a_traiter: usize,
    derniere_verification: String,
    hygiene_faites: usize,
    hygiene_total: usize,
    historique: Vec<Historique>,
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
            a_cle_hibp: stockage::lire_cle_hibp().is_some(),
            fuites_a_traiter: d.fuites.iter().filter(|f| f.etat != "traitee").count(),
            derniere_verification: d.verifications.values().max().cloned().unwrap_or_default(),
            hygiene_faites: fiches.iter().filter(|f| d.hygiene.get(&f.id).is_some_and(|e| e.etat == "fait")).count(),
            hygiene_total: fiches.len(),
            historique: d.historique.clone(),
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
        d.profil = p.clone();
        Ok(p)
    })
}

#[derive(Serialize)]
struct ResultatVerification {
    courriel: String,
    /// « verifiee », « deja », « erreur », « sans-cle ».
    statut: String,
    message: String,
    nouvelles: usize,
}

#[tauri::command]
async fn fuites_verifier(s: State<'_, Service>) -> R<Vec<ResultatVerification>> {
    let (courriels, verifications) = s.lire(|d| (d.profil.courriels.clone(), d.verifications.clone()))?;
    let Some(cle) = stockage::lire_cle_hibp() else {
        return Ok(courriels
            .into_iter()
            .map(|c| ResultatVerification {
                courriel: c,
                statut: "sans-cle".into(),
                message: "Aucune clé d’API : vérifiez sur le site de Have I Been Pwned".into(),
                nouvelles: 0,
            })
            .collect());
    };
    let mut sortie = Vec::new();
    for (i, c) in courriels.iter().enumerate() {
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
            // Limite de la clé gratuite la plus basse de HIBP : 10 requêtes par minute.
            tokio::time::sleep(std::time::Duration::from_millis(6500)).await;
        }
        match moi::fuites(&s.client, c, &cle).await {
            Ok(trouvees) => {
                let nouvelles = s.ecrire(|d| {
                    let mut n = 0;
                    for f in trouvees {
                        if !d.fuites.iter().any(|x| x.courriel == f.courriel && x.nom == f.nom) {
                            d.fuites.push(f);
                            n += 1;
                        }
                    }
                    d.verifications.insert(c.clone(), maintenant());
                    Ok(n)
                })?;
                sortie.push(ResultatVerification {
                    courriel: c.clone(),
                    statut: "verifiee".into(),
                    message: String::new(),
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
    a_cle_hibp: bool,
}

#[tauri::command]
fn fuites_liste(s: State<'_, Service>) -> R<EtatFuites> {
    s.lire(|d| {
        let mut f = d.fuites.clone();
        f.sort_by(|a, b| (a.etat == "traitee").cmp(&(b.etat == "traitee")).then(b.date.cmp(&a.date)));
        EtatFuites {
            fuites: f,
            verifications: d.verifications.clone(),
            a_cle_hibp: stockage::lire_cle_hibp().is_some(),
        }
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
    /// « exposee », « rien » ou vide (à vérifier dans le navigateur).
    etat: String,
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
    let etat = |cle: &str| d.exposition.get(cle).cloned().unwrap_or_default();
    let ligne = |cle: String, genre: &str, libelle: &str, valeur: String, nature: &str, fuites: usize| {
        let e = etat(&cle);
        let auto = if e.etat.is_empty() && fuites > 0 { "exposee".to_string() } else { e.etat };
        LigneDonnee {
            cle,
            genre: genre.into(),
            libelle: libelle.into(),
            valeur,
            nature: nature.into(),
            etat: auto,
            le: e.le,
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

#[tauri::command]
fn exposition_marquer(s: State<'_, Service>, cle: String, etat: String) -> R<()> {
    if !["exposee", "rien", ""].contains(&etat.as_str()) {
        return Err("état inconnu".into());
    }
    s.ecrire(|d| {
        if !cles_exposition(&d.profil).contains(&cle) {
            return Err("donnée absente du profil".into());
        }
        if etat.is_empty() {
            d.exposition.remove(&cle);
        } else {
            d.exposition.insert(cle, EtatFiche { etat, le: maintenant() });
        }
        Ok(())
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
struct VeilleEtat {
    a_cle: bool,
    /// Nombre de requêtes qu'une recherche envoie au plus.
    questions: usize,
}

#[tauri::command]
fn veille_etat(s: State<'_, Service>) -> R<VeilleEtat> {
    s.lire(|d| VeilleEtat {
        a_cle: stockage::lire_cle_brave().is_some(),
        questions: veille::questions(&d.profil).len(),
    })
}

/// Le bilan va à l'écran et nulle part ailleurs : ni base, ni cache.
#[tauri::command]
async fn veille_chercher(s: State<'_, Service>) -> R<Bilan> {
    let cle = stockage::lire_cle_brave().ok_or("Ajoutez votre clé Brave Search dans les Réglages")?;
    let profil = s.lire(|d| d.profil.clone())?;
    let r = veille::chercher(&s.client, &profil, &cle).await.map_err(texte);
    s.ecrire(|_| Ok(()))?;
    r
}

#[tauri::command]
fn cle_brave_enregistrer(cle: String) -> R<()> {
    stockage::ecrire_cle_brave(&cle).map_err(texte)
}

#[tauri::command]
async fn cle_brave_tester(s: State<'_, Service>) -> R<String> {
    let cle = stockage::lire_cle_brave().ok_or("Aucune clé enregistrée")?;
    let r = veille::tester(&s.client, &cle).await.map_err(texte);
    s.ecrire(|_| Ok(()))?;
    r.map(|()| "Clé valide".to_string())
}

// ---------- Réglages, journal, données ----------

#[derive(Serialize)]
struct ReglagesVue {
    conservation_jours: u32,
    a_cle_hibp: bool,
    a_cle_brave: bool,
    taille: u64,
    dossier: String,
    hotes: Vec<String>,
}

#[tauri::command]
fn reglages_lire(s: State<'_, Service>) -> R<ReglagesVue> {
    s.lire(|d| ReglagesVue {
        conservation_jours: d.reglages.conservation_jours,
        a_cle_hibp: stockage::lire_cle_hibp().is_some(),
        a_cle_brave: stockage::lire_cle_brave().is_some(),
        taille: s.coffre.taille(),
        dossier: s.coffre.chemin().display().to_string(),
        hotes: reflet_core::reseau::HOTES_FIXES.iter().map(|h| (*h).to_string()).collect(),
    })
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
fn cle_hibp_enregistrer(cle: String) -> R<()> {
    stockage::ecrire_cle_hibp(&cle).map_err(texte)
}

#[tauri::command]
async fn cle_hibp_tester(s: State<'_, Service>) -> R<String> {
    let cle = stockage::lire_cle_hibp().ok_or("Aucune clé enregistrée")?;
    let r = s
        .client
        .get(
            moi::SOURCE_HIBP,
            "https://haveibeenpwned.com/api/v3/subscription/status",
            &[("hibp-api-key", cle.as_str())],
            &Default::default(),
        )
        .await
        .map_err(texte)?;
    s.ecrire(|_| Ok(()))?;
    match r.statut {
        200 => {
            let v: Value = serde_json::from_str(&r.corps).unwrap_or(Value::Null);
            let offre = v.get("SubscriptionName").and_then(Value::as_str).unwrap_or("active");
            Ok(format!("Clé valide (offre {offre})"))
        }
        401 => Err("Clé refusée par Have I Been Pwned".into()),
        x => Err(format!("Have I Been Pwned a répondu {x}")),
    }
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
    let import = stockage::importer(&contenu, &mot_de_passe).map_err(texte)?;
    s.ecrire(|d| {
        let actuel = std::mem::take(d);
        *d = if fusion { stockage::fusionner(actuel, import) } else { import };
        d.version = 1;
        Ok(())
    })
}

#[tauri::command]
fn tout_effacer(s: State<'_, Service>) -> R<()> {
    s.coffre.tout_effacer().map_err(texte)?;
    stockage::ecrire_cle_hibp("").map_err(texte)?;
    stockage::ecrire_cle_brave("").map_err(texte)?;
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
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let journal = Journal::default();
            let client = Client::nouveau(journal.clone()).map_err(|e| e.to_string())?;
            let coffre = Coffre::nouveau(stockage::dossier_donnees(), Box::new(CleTrousseau));
            let donnees = coffre.lire().unwrap_or_else(|_| Donnees { version: 1, ..Default::default() });
            journal.remplacer(donnees.journal.clone());
            let documents = app.path().document_dir().unwrap_or_else(|_| stockage::dossier_donnees());
            app.manage(Service { coffre, donnees: Mutex::new(donnees), client, documents });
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
            exposition_marquer,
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
            cle_hibp_enregistrer,
            cle_hibp_tester,
            veille_etat,
            veille_chercher,
            cle_brave_enregistrer,
            cle_brave_tester,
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
    fn noms_de_fichiers_propres() {
        assert_eq!(nom_de_fichier("Fiche OPT : 0132720 / test"), "Fiche-OPT---0132720---test");
        assert!(!nom_de_fichier("../../etc").contains('/'));
    }
}
