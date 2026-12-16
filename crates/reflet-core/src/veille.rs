//! Recherche automatique (spec 011, ADR 0005 et 0006) : les questions viennent du profil seul,
//! partent à Firecrawl, gratuit et sans compte, puis Reflet lit chaque page trouvée une fois
//! pour dire quelles données du profil elle montre. Rien n'est enregistré.
//!
//! Un numéro n'est cherché qu'à côté du nom du profil (pas d'annuaire inversé), et un numéro absent
//! du profil est masqué dans les extraits. La date de naissance et l'adresse postale ne partent
//! jamais : elles sont seulement comparées, sur l'ordinateur, au texte des pages.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::StreamExt;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::exposition::noms;
use crate::moi::Profil;
use crate::reseau::{Autorisation, Client, SOURCE_PAGE, SOURCE_RECHERCHE};
use crate::{Erreur, maintenant, site, telephones};

const API: &str = "https://api.firecrawl.dev/v2/search";
/// Plafond de requêtes par recherche : l'accès sans compte est limité par jour.
pub const MAX_QUESTIONS: usize = 24;
const QUESTIONS_A_LA_FOIS: usize = 3;
/// Avec une clé gratuite : 10 requêtes par minute.
const PAUSE_AVEC_CLE: Duration = Duration::from_millis(6200);
/// Plafond de pages lues par recherche.
pub const MAX_PAGES: usize = 60;
const PAGES_A_LA_FOIS: usize = 6;
const DELAI_PAGE: Duration = Duration::from_secs(12);

/// Une page trouvée et ce qu'elle montre du profil.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Page {
    pub adresse: String,
    pub hote: String,
    pub titre: String,
    pub extrait: String,
    /// Données reconnues, avec les libellés des trouvailles (« Numéro de téléphone »…).
    pub montre: Vec<String>,
    /// Les mêmes, avec les clés de « Mes données exposées » (« tel:+687… », « nom »…).
    pub cles: Vec<String>,
    /// Numéro du profil publié par la page, lisible.
    pub numero: String,
    /// Un numéro absent du profil figure dans l'extrait, à côté du nom (masqué).
    pub autre_numero: bool,
    /// La page a pu être lue ; sinon seul l'extrait du moteur a été comparé.
    pub lue: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Bilan {
    pub pages: Vec<Page>,
    pub questions: usize,
    /// Pages proposées par le moteur où rien du profil n'a été reconnu.
    pub ecartees: usize,
    /// Pages au-delà du plafond, jugées sur l'extrait du moteur.
    pub non_lues: usize,
    /// Recherche interrompue (quota) ou incomplète : dit pourquoi.
    pub avertissement: String,
    pub le: String,
}

/// Questions tirées du profil, les plus parlantes d'abord.
pub fn questions(p: &Profil) -> Vec<String> {
    let noms = noms(p);
    let mut v = Vec::new();
    for n in &noms {
        v.push(format!("\"{n}\""));
    }
    for t in &p.telephones {
        let ou = telephones::ecritures(&t.numero).iter().map(|e| format!("\"{e}\"")).collect::<Vec<_>>().join(" OR ");
        for n in &noms {
            v.push(format!("\"{n}\" ({ou})"));
        }
    }
    for c in &p.courriels {
        v.push(format!("\"{c}\""));
    }
    for n in &noms {
        if !p.commune.is_empty() {
            v.push(format!("\"{n}\" {}", p.commune));
        }
        v.push(format!("\"{n}\" (tél OR téléphone OR portable OR contact)"));
        for ext in ["pdf", "xls"] {
            v.push(format!("\"{n}\" filetype:{ext}"));
        }
    }
    for s in &p.pseudos {
        v.push(format!("\"{s}\""));
    }
    v.truncate(MAX_QUESTIONS);
    v
}

/// Minuscules, sans accents, espaces réduites : pour comparer sans dépendre de la mise en page.
fn plier(s: &str) -> String {
    let mut sortie = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ÿ' => 'y',
            'ñ' => 'n',
            '’' => '\'',
            '\u{2010}' | '\u{2011}' => '-',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if c != ' ' || !sortie.ends_with(' ') {
            sortie.push(c);
        }
    }
    sortie
}

/// `quoi` figure dans `ou`, sans lettre ni chiffre collé de part ou d'autre.
fn contient(ou: &str, quoi: &str) -> bool {
    let quoi = quoi.trim();
    !quoi.is_empty()
        && ou.match_indices(quoi).any(|(i, m)| {
            !ou[..i].chars().next_back().is_some_and(char::is_alphanumeric)
                && !ou[i + m.len()..].chars().next().is_some_and(char::is_alphanumeric)
        })
}

const MOIS: [&str; 12] = [
    "janvier",
    "fevrier",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "aout",
    "septembre",
    "octobre",
    "novembre",
    "decembre",
];

fn ecritures_date(iso: &str) -> Vec<String> {
    let m: Vec<&str> = iso.split('-').collect();
    let [a, mo, j] = m[..] else { return Vec::new() };
    let (Ok(n), Ok(jour)) = (mo.parse::<usize>(), j.parse::<u32>()) else { return Vec::new() };
    let Some(mois) = n.checked_sub(1).and_then(|i| MOIS.get(i)) else { return Vec::new() };
    let rang = if jour == 1 { "1er".to_string() } else { jour.to_string() };
    vec![
        iso.to_string(),
        format!("{j}/{mo}/{a}"),
        format!("{j}.{mo}.{a}"),
        format!("{j}-{mo}-{a}"),
        format!("{rang} {mois} {a}"),
    ]
}

#[derive(Debug, Default, PartialEq)]
struct Reconnu {
    montre: Vec<String>,
    cles: Vec<String>,
    numero: String,
}

/// Les données du profil présentes dans un texte. Numéro, date et adresse ne comptent que si le nom
/// du profil y figure aussi : six chiffres seuls ne prouvent rien.
fn reconnaitre(p: &Profil, texte: &str) -> Reconnu {
    let t = plier(texte);
    let mut r = Reconnu::default();
    let mut noter = |libelle: &str, cle: String| {
        if !r.montre.iter().any(|m| m == libelle) {
            r.montre.push(libelle.into());
        }
        if !cle.is_empty() {
            r.cles.push(cle);
        }
    };
    let mut tous = noms(p);
    if !p.prenom.is_empty() && !p.nom.is_empty() {
        tous.push(format!("{} {}", p.nom, p.prenom));
    }
    let nomme = tous.iter().any(|n| contient(&t, &plier(n)));
    let mut numero = String::new();
    if nomme {
        noter("Nom", "nom".into());
        for tel in &p.telephones {
            if telephones::ecritures(&tel.numero).iter().any(|e| contient(&t, &plier(e))) {
                let libelle = if tel.nature == "errone" { "Numéro erroné" } else { "Numéro de téléphone" };
                noter(libelle, format!("tel:{}", tel.numero));
                if numero.is_empty() || tel.nature == "errone" {
                    numero = telephones::lisible(&tel.numero);
                }
            }
        }
        if ecritures_date(&p.naissance).iter().any(|d| contient(&t, d)) {
            noter("Date de naissance", "naissance".into());
        }
        if p.adresse_postale.chars().count() >= 8 && contient(&t, &plier(&p.adresse_postale)) {
            noter("Adresse postale", "adresse".into());
        }
    }
    for c in &p.courriels {
        if contient(&t, &plier(c)) {
            noter("Adresse de courriel", format!("courriel:{c}"));
        }
    }
    for s in &p.pseudos {
        if contient(&t, &plier(s)) {
            noter("Pseudo", String::new());
        }
    }
    r.numero = numero;
    r
}

/// Masque les numéros de téléphone absents du profil ; dit s'il y en avait.
fn masquer_inconnus(p: &Profil, texte: &str) -> (String, bool) {
    let Ok(re) = Regex::new(
        r"(?:\+|\b00)\d{1,3}(?:[ .\-]?\(?\d\)?)(?:[ .\-]?\d){5,10}\b|\b0\d(?:[ .\-]?\d{2}){4}\b|\b\d{2}[ .]\d{2}[ .]\d{2}\b",
    ) else {
        return (String::new(), false);
    };
    let chiffres = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let connus: Vec<String> =
        p.telephones.iter().flat_map(|t| telephones::ecritures(&t.numero)).map(|e| chiffres(&e)).collect();
    let mut autre = false;
    let propre = re.replace_all(texte, |c: &regex::Captures| {
        if connus.contains(&chiffres(&c[0])) {
            c[0].to_string()
        } else {
            autre = true;
            "[numéro masqué]".to_string()
        }
    });
    (propre.into_owned(), autre)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Reponse {
    data: Trouve,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Trouve {
    web: Vec<Resultat>,
}
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Resultat {
    title: String,
    url: String,
    description: String,
}

fn lire_resultats(corps: &str) -> Result<Vec<Resultat>, Erreur> {
    serde_json::from_str::<Reponse>(corps)
        .map(|r| r.data.web)
        .map_err(|e| Erreur::Format(format!("{SOURCE_RECHERCHE} : {e}")))
}

enum Echec {
    /// Plafond gratuit atteint.
    Plafond,
    CleRefusee,
    Autre(Erreur),
}

fn echec(statut: u16) -> Echec {
    match statut {
        402 | 429 => Echec::Plafond,
        401 | 403 => Echec::CleRefusee,
        s => Echec::Autre(Erreur::Statut { origine: SOURCE_RECHERCHE.into(), statut: s }),
    }
}

async fn interroger(client: &Client, cle: Option<&str>, question: &str) -> Result<Vec<Resultat>, Echec> {
    let jeton = cle.map(|c| format!("Bearer {c}"));
    let entetes: Vec<(&str, &str)> = jeton.iter().map(|j| ("authorization", j.as_str())).collect();
    let corps = serde_json::json!({ "query": question, "limit": 10, "country": "FR" });
    let r = client.post(SOURCE_RECHERCHE, API, &entetes, &corps).await.map_err(Echec::Autre)?;
    if r.statut != 200 {
        return Err(echec(r.statut));
    }
    lire_resultats(&r.corps).map_err(Echec::Autre)
}

/// Vérifie la clé par une requête neutre, sans donnée du profil.
pub async fn tester(client: &Client, cle: &str) -> Result<(), Erreur> {
    match interroger(client, Some(cle), "Nouméa").await {
        Ok(_) => Ok(()),
        Err(Echec::CleRefusee) => Err(Erreur::Refus("Clé refusée par Firecrawl".into())),
        Err(Echec::Plafond) => Err(Erreur::Refus("Clé reconnue, mais son crédit du mois est épuisé".into())),
        Err(Echec::Autre(e)) => Err(e),
    }
}

/// Retire les marques Markdown (images, liens, titres) des passages rendus par le moteur.
fn sans_markdown(s: &str) -> String {
    let passes = [(r"!\[[^\]]*\]\([^)]*\)", " "), (r"\[([^\]]*)\]\([^)]*\)", "$1"), (r"[#*|\\`]+|_{2,}|-{3,}", " ")];
    let t = passes.iter().fold(s.to_string(), |t, (motif, par)| {
        Regex::new(motif).map(|r| r.replace_all(&t, *par).into_owned()).unwrap_or(t)
    });
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Le passage où figure le nom, ou le début du texte : 260 caractères au plus.
fn passage(p: &Profil, texte: &str) -> String {
    const LONGUEUR: usize = 260;
    let car: Vec<char> = texte.chars().collect();
    if car.len() <= LONGUEUR {
        return texte.to_string();
    }
    // `plier` garde un caractère pour un caractère une fois les espaces réduites.
    let plie: Vec<char> = plier(texte).chars().collect();
    let cherches = noms(p).into_iter().chain(p.courriels.iter().cloned()).chain(p.pseudos.iter().cloned());
    let ou = cherches
        .filter_map(|n| {
            let n: Vec<char> = plier(&n).chars().collect();
            (!n.is_empty()).then(|| plie.windows(n.len()).position(|w| w == n)).flatten()
        })
        .min()
        .unwrap_or(0);
    let debut = ou.saturating_sub(80).min(car.len() - LONGUEUR);
    let extrait: String = car[debut..debut + LONGUEUR].iter().collect();
    format!(
        "{}{}{}",
        if debut > 0 { "…" } else { "" },
        extrait.trim(),
        if debut + LONGUEUR < car.len() { "…" } else { "" }
    )
}

/// Hôte d'une page publique : un nom de domaine, jamais une adresse IP ni un nom du réseau local.
fn hote_public(adresse: &str) -> Option<String> {
    let u = url::Url::parse(adresse).ok()?;
    if !matches!(u.scheme(), "https" | "http") || u.port().is_some() {
        return None;
    }
    let url::Host::Domain(h) = u.host()? else { return None };
    let h = h.trim_end_matches('.').to_ascii_lowercase();
    let local = [".local", ".localhost", ".internal", ".lan", ".home", ".arpa"].iter().any(|s| h.ends_with(s));
    (h.contains('.') && !local).then_some(h)
}

async fn lire_page(client: &Client, adresse: &str, hote: &str) -> Option<String> {
    let nu = hote.strip_prefix("www.").unwrap_or(hote).to_string();
    let autorisation = Autorisation::avec([hote.to_string(), format!("www.{nu}"), nu]);
    let lecture = client.get(SOURCE_PAGE, adresse, &[("accept", "text/html,text/plain")], &autorisation);
    let r = tokio::time::timeout(DELAI_PAGE, lecture).await.ok()?.ok()?;
    let texte = r.entete("content-type").is_none_or(|t| t.starts_with("text/") || t.contains("html"));
    (r.statut == 200 && texte).then(|| site::texte_brut(&r.corps))
}

/// Le moteur rend parfois un renvoi « google.com/goto » au lieu de la page.
fn est_renvoi(adresse: &str) -> bool {
    adresse.starts_with("https://www.google.com/goto?") || adresse.starts_with("https://www.google.com/url?")
}

/// Suit un renvoi simple. Si Google répond autre chose (page de contrôle), le lien reste tel quel,
/// à ouvrir dans le navigateur.
async fn resoudre(client: &Client, adresse: &str) -> Option<(String, String)> {
    let google = Autorisation::avec(["www.google.com".to_string()]);
    let envoi = client.get(SOURCE_PAGE, adresse, &[], &google);
    match tokio::time::timeout(DELAI_PAGE, envoi).await.ok()? {
        Err(Erreur::Redirection { vers }) => hote_public(&vers).map(|h| (vers, h)),
        _ => None,
    }
}

/// Retire les pages vues deux fois, une fois les renvois suivis.
fn sans_doublon(pages: Vec<Page>) -> Vec<Page> {
    let mut vues = std::collections::HashSet::new();
    pages.into_iter().filter(|p| vues.insert(p.adresse.trim_end_matches('/').to_string())).collect()
}

fn assembler(p: &Profil, r: &Resultat, hote: String, texte: Option<&str>) -> Option<Page> {
    let moteur = format!("{} {}", site::texte_brut(&r.title), sans_markdown(&site::texte_brut(&r.description)));
    // L'adresse compte aussi : un profil public porte souvent le pseudo dans son chemin.
    let tout = format!("{moteur} {} {}", r.url, texte.unwrap_or_default());
    let reconnu = reconnaitre(p, &tout);
    if reconnu.montre.is_empty() {
        return None;
    }
    let (titre, _) = masquer_inconnus(p, site::texte_brut(&r.title).trim());
    // Masquer avant de couper : un numéro tronqué échapperait au masque.
    let (extrait, autre) = masquer_inconnus(p, &sans_markdown(&site::texte_brut(&r.description)));
    let extrait = passage(p, &extrait);
    Some(Page {
        adresse: r.url.clone(),
        hote,
        titre,
        extrait,
        autre_numero: autre && reconnu.cles.iter().any(|c| c == "nom"),
        montre: reconnu.montre,
        cles: reconnu.cles,
        numero: reconnu.numero,
        lue: texte.is_some(),
    })
}

/// Les pages qui exposent le plus d'abord.
fn poids(p: &Page) -> usize {
    p.montre
        .iter()
        .map(|m| match m.as_str() {
            "Numéro de téléphone" | "Numéro erroné" | "Adresse postale" | "Date de naissance" => 10,
            "Adresse de courriel" => 6,
            _ => 1,
        })
        .sum::<usize>()
        + if p.autre_numero { 4 } else { 0 }
}

/// Lance toutes les questions, lit les pages trouvées et dit ce qu'elles montrent.
pub async fn chercher(client: &Client, p: &Profil, cle: Option<&str>) -> Result<Bilan, Erreur> {
    let questions = questions(p);
    if questions.is_empty() {
        return Err(Erreur::Refus("Ajoutez d’abord votre nom ou une adresse à votre profil".into()));
    }
    let mut bilan = Bilan { le: maintenant(), ..Default::default() };
    let mut trouves: BTreeMap<String, (usize, Resultat, String)> = BTreeMap::new();
    let mut echecs = 0;
    // D'abord sans compte ; la clé gratuite, s'il y en a une, ne sert qu'une fois le plafond atteint.
    let mut avec: Option<&str> = None;
    let mut i = 0;
    while i < questions.len() {
        let lot = if avec.is_some() { 1 } else { QUESTIONS_A_LA_FOIS };
        let fin = (i + lot).min(questions.len());
        let reponses = futures::future::join_all(questions[i..fin].iter().map(|q| interroger(client, avec, q))).await;
        let mut arret = None;
        for r in reponses {
            match r {
                Ok(liste) if arret.is_none() => {
                    bilan.questions += 1;
                    i += 1;
                    for r in liste {
                        let Some(hote) = hote_public(&r.url) else { continue };
                        let cle = r.url.split('#').next().unwrap_or_default().trim_end_matches('/').to_string();
                        let rang = trouves.len();
                        trouves.entry(cle).or_insert((rang, r, hote));
                    }
                }
                Err(Echec::Autre(e)) if arret.is_none() => {
                    i += 1;
                    echecs += 1;
                    if echecs >= 3 && bilan.questions == 0 {
                        return Err(e);
                    }
                }
                Err(e @ (Echec::Plafond | Echec::CleRefusee)) if arret.is_none() => arret = Some(e),
                _ => {}
            }
        }
        match arret {
            Some(Echec::Plafond) if avec.is_none() && cle.is_some() => avec = cle,
            Some(e) => {
                let motif = match e {
                    Echec::CleRefusee => "Clé refusée par Firecrawl : vérifiez-la dans les Réglages.",
                    _ if cle.is_some() => "Le crédit gratuit de votre clé Firecrawl est épuisé ou son rythme dépassé.",
                    _ => {
                        "La limite gratuite du jour est atteinte : réessayez demain, ou ajoutez une clé Firecrawl gratuite dans les Réglages."
                    }
                };
                if bilan.questions == 0 {
                    return Err(Erreur::Refus(motif.into()));
                }
                bilan.avertissement =
                    format!("{motif} Recherche incomplète : {} sur {}.", bilan.questions, questions.len());
                break;
            }
            None => {}
        }
        if avec.is_some() && i < questions.len() {
            tokio::time::sleep(PAUSE_AVEC_CLE).await;
        }
    }
    if bilan.questions == 0 {
        return Err(Erreur::Reseau("Firecrawl n’a répondu à aucune recherche".into()));
    }
    if echecs > 0 && bilan.avertissement.is_empty() {
        bilan.avertissement = format!("{echecs} recherche(s) sans réponse : résultats peut-être incomplets.");
    }
    let mut liste: Vec<_> = trouves.into_values().collect();
    liste.sort_by_key(|(rang, ..)| *rang);
    bilan.non_lues = liste.len().saturating_sub(MAX_PAGES);
    let pages: Vec<Option<Page>> = futures::stream::iter(liste.into_iter().enumerate())
        .map(|(i, (_, mut r, mut hote))| async move {
            let mut lisible = i < MAX_PAGES;
            if lisible && est_renvoi(&r.url) {
                match resoudre(client, &r.url).await {
                    Some((vers, h)) => (r.url, hote) = (vers, h),
                    None => lisible = false,
                }
            }
            let texte = if lisible { lire_page(client, &r.url, &hote).await } else { None };
            assembler(p, &r, hote, texte.as_deref())
        })
        .buffered(PAGES_A_LA_FOIS)
        .collect()
        .await;
    bilan.ecartees = pages.iter().filter(|x| x.is_none()).count();
    bilan.pages = sans_doublon(pages.into_iter().flatten().collect());
    bilan.pages.sort_by_key(|x| std::cmp::Reverse(poids(x)));
    Ok(bilan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telephones::Telephone;

    fn profil() -> Profil {
        Profil {
            prenom: "Marie".into(),
            nom: "Exemple".into(),
            commune: "Nouméa".into(),
            territoire: "nc".into(),
            courriels: vec!["marie@exemple.nc".into()],
            pseudos: vec!["marie98".into()],
            telephones: vec![
                Telephone { numero: "+687123456".into(), nature: "mien".into() },
                Telephone { numero: "+687987654".into(), nature: "errone".into() },
            ],
            naissance: "1990-04-02".into(),
            adresse_postale: "12 rue Fictive".into(),
            ..Default::default()
        }
    }

    #[test]
    fn questions_du_profil_seul() {
        let q = questions(&profil());
        assert!(q.len() <= MAX_QUESTIONS);
        assert!(q.iter().all(|x| !x.contains("1990") && !x.contains("Fictive")), "{q:?}");
        // Un numéro n'est jamais cherché seul : pas d'annuaire inversé.
        assert!(
            q.iter().filter(|x| x.contains("12 34 56") || x.contains("98 76 54")).all(|x| x.contains("Marie Exemple"))
        );
        assert!(q.iter().all(|x| x.chars().count() <= 600 && x.split_whitespace().count() <= 75));
        assert!(questions(&Profil::default()).is_empty());
    }

    #[test]
    fn reconnait_les_donnees() {
        let r =
            reconnaitre(&profil(), "Contact : EXEMPLE\n Marie, née le 2 avril 1990, tél. 98.76.54, marie@exemple.nc");
        assert_eq!(r.montre, ["Nom", "Numéro erroné", "Date de naissance", "Adresse de courriel"]);
        assert_eq!(r.numero, "+687 98 76 54");
        assert!(r.cles.contains(&"tel:+687987654".to_string()));
    }

    #[test]
    fn sans_le_nom_un_numero_ne_compte_pas() {
        assert!(reconnaitre(&profil(), "Référence 123456, garage du port, 12 34 56").montre.is_empty());
        assert!(reconnaitre(&profil(), "Marie Exemplette").montre.is_empty());
        assert_eq!(reconnaitre(&profil(), "Marie Exemple, réf. 9123456").montre, ["Nom"]);
    }

    #[test]
    fn numero_inconnu_masque() {
        let (t, autre) = masquer_inconnus(&profil(), "Marie Exemple +687 55 44 33 ou 06 11 22 33 44, 12 34 56");
        assert_eq!(t, "Marie Exemple [numéro masqué] ou [numéro masqué], 12 34 56");
        assert!(autre);
        assert!(!masquer_inconnus(&profil(), "le 16/12/2026, +687 12 34 56").1);
    }

    #[test]
    fn resultats_et_assemblage() {
        let corps = r#"{"success":true,"data":{"web":[
            {"title":"Club &amp; membres","url":"https://club.example/membres","description":"Marie Exemple, 98 76 54"},
            {"title":"Autre","url":"https://autre.example/","description":"Sans rapport"}]},"creditsUsed":2}"#;
        let r = lire_resultats(corps).unwrap();
        let p = assembler(&profil(), &r[0], "club.example".into(), None).unwrap();
        assert_eq!(p.titre, "Club & membres");
        assert!(p.montre.contains(&"Numéro erroné".to_string()) && !p.lue);
        assert!(assembler(&profil(), &r[1], "autre.example".into(), Some("rien")).is_none());
        assert!(assembler(&profil(), &r[1], "autre.example".into(), Some("Marie Exemple")).unwrap().lue);
        assert!(lire_resultats(r#"{"success":true,"data":{}}"#).unwrap().is_empty());
    }

    #[test]
    fn hotes_publics_seulement() {
        assert_eq!(hote_public("https://Club.example/a").as_deref(), Some("club.example"));
        for a in [
            "http://127.0.0.1/",
            "http://localhost/",
            "http://routeur.lan/",
            "http://[::1]/",
            "ftp://a.example/",
            "http://a.example:8080/",
        ] {
            assert!(hote_public(a).is_none(), "{a}");
        }
    }

    #[test]
    fn renvois_et_doublons() {
        assert!(est_renvoi("https://www.google.com/goto?url=abc"));
        assert!(!est_renvoi("https://www.google.com/maps"));
        let p = |a: &str| Page { adresse: a.into(), ..Default::default() };
        assert_eq!(
            sans_doublon(vec![p("https://a.example/x"), p("https://a.example/x/"), p("https://b.example/")]).len(),
            2
        );
    }

    #[test]
    fn echecs_distingues() {
        assert!(matches!(echec(429), Echec::Plafond));
        assert!(matches!(echec(401), Echec::CleRefusee));
        assert!(matches!(echec(500), Echec::Autre(_)));
    }

    #[test]
    fn passage_autour_du_nom() {
        let brut = format!(
            "{} ## [Marie Exemple](https://x.example/a) tél. 55.44.33 {}",
            "mot ".repeat(100),
            "fin ".repeat(100)
        );
        let (t, autre) = masquer_inconnus(&profil(), &sans_markdown(&brut));
        let x = passage(&profil(), &t);
        assert!(autre && x.contains("Marie Exemple tél. [numéro masqué]") && !x.contains('#'), "{x}");
        assert!(x.starts_with('…') && x.ends_with('…') && x.chars().count() <= 262);
    }
}
