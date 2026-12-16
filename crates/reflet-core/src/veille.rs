//! Recherche automatique (spec 011, ADR 0005 et 0006) : les questions viennent du profil seul,
//! partent à Firecrawl, gratuit et sans compte, puis Reflet lit chaque page trouvée une fois
//! pour dire quelles données du profil elle montre. Le bilan est gardé, chiffré (ADR 0007) ; le
//! texte des pages, jamais.
//!
//! Un numéro n'est cherché qu'à côté du nom du profil (pas d'annuaire inversé), et un numéro absent
//! du profil est masqué dans les extraits. La date de naissance et l'adresse postale ne partent
//! jamais : elles sont seulement comparées, sur l'ordinateur, au texte des pages.

use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use futures::StreamExt;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::exposition::noms;
use crate::moi::Profil;
use crate::reseau::{Autorisation, Client, SOURCE_LEGINOVA, SOURCE_PAGE, SOURCE_RECHERCHE, adresse_pdf};
use crate::suivi::Suivi;
use crate::{Erreur, maintenant, site, telephones};

const API: &str = "https://api.firecrawl.dev/v2/search";
/// Recherche du Journal officiel de la Nouvelle-Calédonie, ouverte aux logiciels (llms.txt du site).
const LEGINOVA: &str = "https://leginova.gouv.nc/api/recherche";
/// Plafond de requêtes par recherche : l'accès sans compte est limité par jour.
pub const MAX_QUESTIONS: usize = 30;
/// Plafond de la seconde passe.
const MAX_AFFINEES: usize = 8;
const QUESTIONS_A_LA_FOIS: usize = 3;
/// Avec une clé gratuite : 10 requêtes par minute.
const PAUSE_AVEC_CLE: Duration = Duration::from_millis(6200);
/// Plafond de pages lues par recherche.
pub const MAX_PAGES: usize = 300;
/// Pages connues relues quand le moteur ne les rend plus.
const MAX_RELUES: usize = 40;
/// Dit par le bilan quand le moteur refuse pour la journée.
pub const LIMITE_DU_JOUR: &str = "La limite gratuite du jour est atteinte pour votre connexion.";
/// Résultats demandés (10 coûtent 2 crédits) : davantage avec une clé, ou pour le nom seul, la
/// question la plus large.
fn combien(question: &str, cle: bool) -> usize {
    let question = question.strip_suffix(PDF).unwrap_or(question);
    if cle || question.matches('"').count() == 2 && question.ends_with('"') && question.contains(' ') { 30 } else { 10 }
}
const PAGES_A_LA_FOIS: usize = 10;
const DELAI_PAGE: Duration = Duration::from_secs(12);
const DELAI_PDF: Duration = Duration::from_secs(60);
/// Fin d'une question limitée aux PDF : remplacée à l'envoi par le filtre du moteur.
const PDF: &str = " filetype:pdf";
/// PDF liés depuis les pages qui citent le profil : par page, et en tout.
const LIES_PAR_PAGE: usize = 8;
const MAX_LIES: usize = 60;
/// Liens lus par vérification quand ils viennent de l'extension compagnon.
const MAX_LIENS: usize = 400;

/// Une page trouvée et ce qu'elle montre du profil.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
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
    /// Une adresse de courriel absente du profil figure à côté du nom, ou le porte (masquée).
    pub autre_courriel: bool,
    /// La page a pu être lue ; sinon seul l'extrait du moteur a été comparé.
    pub lue: bool,
    /// Les données figurent dans le texte lu, pas seulement dans l'extrait du moteur.
    pub dans_page: bool,
    /// Document PDF.
    pub pdf: bool,
    /// Jamais vue par une recherche précédente.
    pub nouvelle: bool,
    /// Date où elle a été vue la première fois.
    pub vue_le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Bilan {
    pub pages: Vec<Page>,
    pub questions: usize,
    /// Questions du profil que le moteur n'a encore jamais traitées (limite du jour).
    pub restantes: usize,
    /// Toutes les questions du profil, et celles qui ont eu une réponse cette fois.
    #[serde(skip)]
    pub attendues: Vec<String>,
    #[serde(skip)]
    pub posees: Vec<String>,
    /// Pages proposées par le moteur où rien du profil n'a été reconnu.
    pub ecartees: usize,
    /// Pages au-delà du plafond, jugées sur l'extrait du moteur.
    pub non_lues: usize,
    /// Pages connues qui ne montrent plus rien du profil, ou qui n'existent plus.
    pub disparues: Vec<String>,
    /// Recherche interrompue (quota) ou incomplète : dit pourquoi.
    pub avertissement: String,
    pub le: String,
}

/// Un annuaire ou une liste écrit souvent « Nom Prénom ».
fn inverse(p: &Profil) -> Option<String> {
    (!p.prenom.is_empty() && !p.nom.is_empty()).then(|| format!("{} {}", p.nom, p.prenom))
}

/// « ("Marie Exemple" OR "Exemple Marie") » : toutes les écritures du nom en une seule question, car
/// le moteur gratuit les compte.
fn nom_groupe(p: &Profil) -> Option<String> {
    let tous: Vec<String> = noms(p).into_iter().chain(inverse(p)).map(|n| format!("\"{n}\"")).collect();
    match tous.len() {
        0 => None,
        1 => tous.into_iter().next(),
        _ => Some(format!("({})", tous.join(" OR "))),
    }
}

/// Les écritures d'un numéro. Toujours envoyées avec le nom complet (ADR 0005).
fn numeros(t: &telephones::Telephone) -> String {
    format!(
        "({})",
        telephones::ecritures(&t.numero).iter().map(|e| format!("\"{e}\"")).collect::<Vec<_>>().join(" OR ")
    )
}

/// Genres de pages où un particulier figure sans le savoir.
const GENRES: [&str; 5] = [
    "(association OR bureau OR trésorier OR secrétaire OR \"compte rendu\" OR \"procès-verbal\")",
    "(gérant OR patenté OR artisan OR SARL OR RIDET OR SIRET)",
    "(annonce OR \"à vendre\" OR \"petites annonces\" OR forum OR avis)",
    "(résultats OR admis OR lauréats OR concours OR diplômés)",
    "(classement OR licence OR club OR course OR tournoi)",
];

/// Première passe : du général au particulier. Le nom, puis ce qui permet de joindre quelqu'un, puis
/// les documents, le territoire et les genres de pages. La limite du jour coupe par la fin.
pub fn questions(p: &Profil) -> Vec<String> {
    let nc = p.territoire != "metropole";
    let seuls: Vec<String> = noms(p).into_iter().chain(inverse(p)).map(|n| format!("\"{n}\"")).collect();
    let groupe = nom_groupe(p);
    let mut v = seuls.clone();
    if let Some(qui) = &groupe {
        v.extend(p.telephones.iter().map(|t| format!("{qui} {}", numeros(t))));
    }
    v.extend(p.courriels.iter().map(|c| format!("\"{c}\"")));
    if let Some(n) = &groupe {
        // Un numéro ou une adresse que le profil ne connaît pas, publiés à côté du nom.
        let indicatif = if nc { "+687" } else { "+33" };
        v.push(format!("{n} (tél OR téléphone OR portable OR mobile OR contact OR \"{indicatif}\")"));
        let boites = if nc {
            "\"@gmail.com\" OR \"@hotmail.com\" OR \"@lagoon.nc\" OR \"@mls.nc\" OR \"@canl.nc\" OR \"@offratel.nc\""
        } else {
            "\"@gmail.com\" OR \"@hotmail.com\" OR \"@orange.fr\" OR \"@free.fr\" OR \"@yahoo.fr\" OR \"@laposte.net\""
        };
        v.push(format!("{n} ({boites})"));
    }
    // Comptes rendus, programmes, listes officielles : beaucoup ne sont qu'en PDF.
    v.extend(seuls.iter().map(|n| format!("{n}{PDF}")));
    v.extend(p.pseudos.iter().map(|s| format!("\"{s}\"")));
    if let Some(n) = &groupe {
        // Journal officiel, listes électorales, registres : les sites du territoire, page ou PDF.
        let sites = if nc { "site:nc" } else { "site:gouv.fr" };
        v.push(format!("{n} {sites}"));
        v.push(format!("{n} {sites}{PDF}"));
        if !p.commune.is_empty() {
            v.push(format!("{n} {}", p.commune));
        }
        v.extend(GENRES.iter().map(|g| format!("{n} {g}")));
        v.push(format!("{n} (site:facebook.com OR site:linkedin.com OR site:instagram.com)"));
        v.push(format!("{n} filetype:xls"));
    }
    v.extend(p.pseudos.iter().map(|s| format!("\"{s}\"{PDF}")));
    v.truncate(MAX_QUESTIONS);
    v
}

/// Sites trop vastes, ou déjà interrogés à part : y chercher le nom à nouveau n'apprend rien.
const DEJA_VUS: [&str; 8] = [
    "facebook.com",
    "linkedin.com",
    "instagram.com",
    "leginova.gouv.nc",
    "google.com",
    "youtube.com",
    "x.com",
    "tiktok.com",
];

/// Seconde passe, tirée des pages où le profil figure : le reste de ces sites, puis le web sans eux.
pub fn affiner(p: &Profil, pages: &[Page]) -> Vec<String> {
    let Some(nom) = nom_groupe(p) else { return Vec::new() };
    let mut sites: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for x in pages.iter().filter(|x| x.dans_page) {
        let h = x.hote.strip_prefix("www.").unwrap_or(&x.hote);
        if h.is_empty() || DEJA_VUS.iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))) {
            continue;
        }
        let s = sites.entry(h).or_default();
        (s.0, s.1) = (s.0.max(poids(x)), s.1 + 1);
    }
    let mut liste: Vec<(&str, (usize, usize))> = sites.into_iter().collect();
    liste.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
    let mut v: Vec<String> = liste.iter().take(MAX_AFFINEES - 2).map(|(h, _)| format!("{nom} site:{h}")).collect();
    if liste.len() >= 2 {
        let sans: Vec<String> = liste.iter().take(6).map(|(h, _)| format!("-site:{h}")).collect();
        let sans = sans.join(" ");
        v.push(format!("{nom} {sans}"));
        if let Some(t) = p.telephones.first() {
            v.push(format!("{nom} {} {sans}", numeros(t)));
        }
    }
    v
}

/// Les deux passes pour l'extension compagnon, avec le nombre de pages de résultats à lire : deux pour
/// les documents à votre nom.
pub fn questions_navigateur(p: &Profil, pages: &[Page]) -> Vec<(String, usize)> {
    let du_nom: Vec<String> = noms(p).into_iter().chain(inverse(p)).map(|n| format!("\"{n}\"{PDF}")).collect();
    questions(p)
        .into_iter()
        .chain(affiner(p, pages))
        .map(|q| {
            let pages = if du_nom.contains(&q) { 2 } else { 1 };
            (q, pages)
        })
        .collect()
}

/// Lien lu par l'extension dans une page de résultats.
#[derive(Debug, Clone, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Lien {
    pub url: String,
    pub titre: String,
    pub extrait: String,
}

/// Minuscules, sans accents, espaces réduites : pour comparer sans dépendre de la mise en page.
pub(crate) fn plier(s: &str) -> String {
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
pub(crate) struct Reconnu {
    pub montre: Vec<String>,
    pub cles: Vec<String>,
    pub numero: String,
}

/// Les données du profil présentes dans un texte. Numéro, date et adresse ne comptent que si le nom
/// du profil y figure aussi : six chiffres seuls ne prouvent rien.
pub(crate) fn reconnaitre(p: &Profil, texte: &str) -> Reconnu {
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
    // « Jean-Pierre » et « Jean Pierre » sont le même prénom.
    let sans_trait = t.replace('-', " ");
    let nomme = noms_plies(p).iter().any(|n| contient(&sans_trait, n));
    let mut numero = String::new();
    if nomme {
        noter("Nom", "nom".into());
        let reperes = telephones::reperer(&t);
        // « 01 12 34 56 78 » ne contient pas le numéro 12 34 56.
        let mut sans_longs = t.clone();
        for r in reperes.iter().rev().filter(|r| r.place.len() > 8 && !connu(p, &r.numero)) {
            sans_longs.replace_range(r.place.clone(), "#");
        }
        for tel in &p.telephones {
            if reperes.iter().any(|r| r.numero.starts_with(&tel.numero))
                || telephones::ecritures(&tel.numero).iter().any(|e| contient(&sans_longs, &plier(e)))
            {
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
    if !nomme {
        // Une petite annonce dit souvent le nom de famille ou le pseudo seul, tout près du numéro.
        for tel in &p.telephones {
            let pres = telephones::reperer(&t).iter().any(|r| {
                r.numero.starts_with(&tel.numero) && autour(&t, &r.place, 60).is_some_and(|z| porte_un_nom(p, z))
            });
            if pres {
                let libelle = if tel.nature == "errone" { "Numéro erroné" } else { "Numéro de téléphone" };
                noter(libelle, format!("tel:{}", tel.numero));
                if numero.is_empty() {
                    numero = telephones::lisible(&tel.numero);
                }
            }
        }
    }
    for c in &p.courriels {
        if contient(&t, &plier(c)) {
            noter("Adresse de courriel", format!("courriel:{c}"));
        }
    }
    for s in &p.pseudos {
        if contient(&t, &plier(s)) {
            noter("Pseudo", format!("pseudo:{s}"));
        }
    }
    r.numero = numero;
    r
}

/// Le texte autour d'un repère, à `n` octets près, sans couper un caractère.
fn autour<'a>(t: &'a str, place: &Range<usize>, n: usize) -> Option<&'a str> {
    let mut a = place.start.saturating_sub(n);
    let mut b = (place.end + n).min(t.len());
    while !t.is_char_boundary(a) {
        a -= 1;
    }
    while !t.is_char_boundary(b) {
        b += 1;
    }
    t.get(a..b)
}

/// Nom de famille ou pseudo du profil, assez longs pour ne pas être un mot quelconque.
fn porte_un_nom(p: &Profil, zone: &str) -> bool {
    let assez = |x: &&String, n: usize| x.chars().count() >= n;
    std::iter::once(&p.nom)
        .filter(|x| assez(x, 3))
        .chain(p.pseudos.iter().filter(|x| assez(x, 4)))
        .any(|x| contient(zone, &plier(x)))
}

static COURRIEL: std::sync::LazyLock<Option<Regex>> =
    std::sync::LazyLock::new(|| Regex::new(r"(?i)[a-z0-9][a-z0-9._%+-]*@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}").ok());

/// Adresses de courriel d'un texte qui ne sont pas au profil.
fn courriels_inconnus<'a>(p: &'a Profil, texte: &'a str) -> impl Iterator<Item = regex::Match<'a>> {
    COURRIEL
        .as_ref()
        .into_iter()
        .flat_map(move |re| re.find_iter(texte))
        .filter(|m| !p.courriels.iter().any(|c| c.eq_ignore_ascii_case(m.as_str())))
}

/// Une adresse absente du profil suit le nom de près, ou porte le prénom et le nom : sans doute une
/// vieille adresse de l'utilisateur. Dite, jamais montrée (ADR 0005).
fn courriel_a_cote(p: &Profil, texte: &str) -> bool {
    const APRES: usize = 60;
    let t = plier(texte);
    let sans_trait = t.replace('-', " ");
    let fins: Vec<usize> = noms_plies(p)
        .iter()
        .flat_map(|n| sans_trait.match_indices(n.as_str()).map(|(i, m)| i + m.len()).collect::<Vec<_>>())
        .collect();
    let (prenom, nom) = (plier(&p.prenom), plier(&p.nom));
    let entier = prenom.len() >= 2 && nom.len() >= 3;
    !fins.is_empty()
        && courriels_inconnus(p, &t).any(|m| {
            let avant = m.as_str().split('@').next().unwrap_or_default();
            (entier && avant.contains(&prenom) && avant.contains(&nom))
                || fins.iter().any(|f| m.start() >= *f && m.start() - f <= APRES)
        })
}

/// Le numéro est celui du profil ; l'écriture internationale peut avaler les chiffres qui suivent.
fn connu(p: &Profil, numero: &str) -> bool {
    p.telephones.iter().any(|t| numero.starts_with(&t.numero))
}

/// Masque les numéros de téléphone absents du profil ; dit s'il y en avait.
fn masquer_inconnus(p: &Profil, texte: &str) -> (String, bool) {
    let mut sans_courriel = texte.to_string();
    for m in courriels_inconnus(p, texte).collect::<Vec<_>>().into_iter().rev() {
        sans_courriel.replace_range(m.range(), COURRIEL_MASQUE);
    }
    let texte = sans_courriel.as_str();
    let mut propre = String::with_capacity(texte.len());
    let (mut fin, mut autre) = (0, false);
    for r in telephones::reperer(texte) {
        // Par paires, mais peut-être une date : masqué par prudence, sans être signalé.
        let paires = r.place.len() == 8 && !texte[r.place.clone()].contains('/');
        if connu(p, &r.numero) || !(r.sur || paires) {
            continue;
        }
        autre |= r.sur;
        propre.push_str(&texte[fin..r.place.start]);
        propre.push_str(MASQUE);
        fin = r.place.end;
    }
    propre.push_str(&texte[fin..]);
    (propre, autre)
}

const MASQUE: &str = "[numéro masqué]";
const COURRIEL_MASQUE: &str = "[adresse masquée]";

/// Écritures du nom du profil, comparables à un texte plié sans trait d'union.
fn noms_plies(p: &Profil) -> Vec<String> {
    let mut tous = noms(p);
    if let Some(n) = inverse(p) {
        tous.push(n);
        tous.push(format!("{}, {}", p.nom, p.prenom));
    }
    tous.iter().map(|n| plier(n).replace('-', " ")).filter(|n| !n.trim().is_empty()).collect()
}

/// Un numéro absent du profil suit le nom de près, ou le précède : dit même si le profil n'a aucun
/// numéro. Un autre numéro connu entre les deux n'empêche rien.
fn numero_a_cote(p: &Profil, texte: &str) -> bool {
    const APRES: usize = 90;
    const AVANT: usize = 40;
    let t = plier(texte);
    let sans_trait = t.replace('-', " ");
    let places: Vec<Range<usize>> =
        noms_plies(p).iter().flat_map(|n| sans_trait.match_indices(n.as_str()).map(|(i, m)| i..i + m.len())).collect();
    !places.is_empty()
        && telephones::reperer(&t).iter().filter(|r| r.sur && !connu(p, &r.numero)).any(|r| {
            places.iter().any(|n| {
                (r.place.start >= n.end && r.place.start - n.end <= APRES)
                    || (n.start >= r.place.end && n.start - r.place.end <= AVANT)
            })
        })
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
    /// Rendue sans guillemets possibles : gardée seulement si le profil y figure.
    #[serde(skip)]
    a_prouver: bool,
}

fn lire_resultats(corps: &str) -> Result<Vec<Resultat>, Erreur> {
    serde_json::from_str::<Reponse>(corps)
        .map(|r| r.data.web)
        .map_err(|e| Erreur::Format(format!("{SOURCE_RECHERCHE} : {e}")))
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct ReponseLeginova {
    list_resultat: Vec<ActeLeginova>,
    list_meilleure_correspondance: Vec<ActeLeginova>,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct ActeLeginova {
    jonc_numero: Option<String>,
    jonc_date_publication: Option<String>,
}

/// Les numéros du Journal officiel rendus par Leginova, chacun une fois.
fn lire_leginova(corps: &str) -> Result<Vec<Resultat>, Erreur> {
    let r: ReponseLeginova =
        serde_json::from_str(corps).map_err(|e| Erreur::Format(format!("{SOURCE_LEGINOVA} : {e}")))?;
    let mut v: Vec<Resultat> = Vec::new();
    for a in r.list_meilleure_correspondance.into_iter().chain(r.list_resultat) {
        let Some(n) = a.jonc_numero.filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) else {
            continue;
        };
        let url = format!("https://leginova.gouv.nc/api/jonc/{n}/pdf");
        if v.iter().any(|x| x.url == url) {
            continue;
        }
        let date = a.jonc_date_publication.unwrap_or_default();
        let date = date.get(..10).map(|d| d.split('-').rev().collect::<Vec<_>>().join("/")).unwrap_or_default();
        let title = format!("Journal officiel de la Nouvelle-Calédonie n° {n} {date}");
        v.push(Resultat { title: title.trim_end().into(), url, a_prouver: true, ..Default::default() });
    }
    Ok(v)
}

async fn interroger_leginova(client: &Client, nom: &str) -> Result<Vec<Resultat>, Erreur> {
    let q: String = url::form_urlencoded::byte_serialize(nom.as_bytes()).collect();
    // Les mots vont sans guillemets : avec, Leginova ne rend pas les annonces légales.
    let adresse = format!("{LEGINOVA}?query={q}&page=0&size=20");
    let r = client.get(SOURCE_LEGINOVA, &adresse, &[("accept", "application/json")], &Autorisation::default()).await?;
    if r.statut != 200 {
        return Err(Erreur::Statut { origine: SOURCE_LEGINOVA.into(), statut: r.statut });
    }
    lire_leginova(&r.corps)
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

async fn interroger(
    client: &Client,
    cle: Option<&str>,
    question: &str,
    combien: usize,
) -> Result<Vec<Resultat>, Echec> {
    let jeton = cle.map(|c| format!("Bearer {c}"));
    let entetes: Vec<(&str, &str)> = jeton.iter().map(|j| ("authorization", j.as_str())).collect();
    let mut corps = serde_json::json!({ "query": question, "limit": combien, "country": "FR" });
    if let Some(q) = question.strip_suffix(PDF) {
        corps["query"] = q.into();
        corps["categories"] = serde_json::json!(["pdf"]);
    }
    let mut r = client.post(SOURCE_RECHERCHE, API, &entetes, &corps).await.map_err(Echec::Autre)?;
    if r.statut == 400 && question.ends_with(PDF) {
        // Filtre retiré par le moteur un jour : la question part avec l'opérateur habituel.
        let corps = serde_json::json!({ "query": question, "limit": combien, "country": "FR" });
        r = client.post(SOURCE_RECHERCHE, API, &entetes, &corps).await.map_err(Echec::Autre)?;
    }
    if r.statut != 200 {
        return Err(echec(r.statut));
    }
    lire_resultats(&r.corps).map_err(Echec::Autre)
}

/// Vérifie la clé par une requête neutre, sans donnée du profil.
pub async fn tester(client: &Client, cle: &str) -> Result<(), Erreur> {
    match interroger(client, Some(cle), "Nouméa", 10).await {
        Ok(_) => Ok(()),
        Err(Echec::CleRefusee) => Err(Erreur::Refus("Clé refusée par Firecrawl".into())),
        Err(Echec::Plafond) => Err(Erreur::Refus("Clé reconnue, mais son crédit du mois est épuisé".into())),
        Err(Echec::Autre(e)) => Err(e),
    }
}

/// Retire les marques Markdown (images, liens, titres) des passages rendus par le moteur.
fn sans_markdown(s: &str) -> String {
    let passes =
        [(r"!\[[^\]]*\]\([^)]*\)", " "), (r"\[([^\]]*)\]\([^)]*\)", "$1"), (r"[#*|\\`]+|_{2,}|-{3,}|\.{4,}", " ")];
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
    let premier = |v: Vec<String>| {
        v.iter()
            .filter_map(|n| {
                let n: Vec<char> = plier(n).chars().collect();
                (!n.is_empty()).then(|| plie.windows(n.len()).position(|w| w == n)).flatten()
            })
            .min()
    };
    // Autour du numéro ou de l'adresse d'abord : c'est ce qui gêne.
    let coordonnees = p.telephones.iter().flat_map(|t| telephones::ecritures(&t.numero)).chain(p.courriels.clone());
    let ou = premier(coordonnees.collect())
        .or_else(|| {
            // Puis là où un numéro inconnu côtoie le nom.
            let masque: Vec<char> = plier(MASQUE).chars().collect();
            let places = |q: &[char]| {
                plie.windows(q.len()).enumerate().filter(|(_, w)| *w == q).map(|(i, _)| i).collect::<Vec<_>>()
            };
            let m = places(&masque);
            noms_plies(p)
                .iter()
                .flat_map(|n| places(&n.chars().collect::<Vec<_>>()))
                .filter(|i| m.iter().any(|j| i.abs_diff(*j) <= 130))
                .min()
        })
        .or_else(|| premier(noms(p).into_iter().chain(p.pseudos.clone()).collect()))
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
pub fn hote_public(adresse: &str) -> Option<String> {
    let u = url::Url::parse(adresse).ok()?;
    if !matches!(u.scheme(), "https" | "http") || u.port().is_some() {
        return None;
    }
    let url::Host::Domain(h) = u.host()? else { return None };
    let h = h.trim_end_matches('.').to_ascii_lowercase();
    let local = [".local", ".localhost", ".internal", ".lan", ".home", ".arpa"].iter().any(|s| h.ends_with(s));
    (h.contains('.') && !local).then_some(h)
}

/// Ce que donne la lecture d'une page.
#[derive(Debug, Clone, PartialEq)]
pub enum Lecture {
    Texte(String),
    /// La page n'existe plus (404 ou 410).
    Absente,
    Illisible,
}

impl Lecture {
    fn texte(&self) -> Option<&str> {
        if let Self::Texte(t) = self { Some(t) } else { None }
    }
}

/// Texte d'un PDF. La bibliothèque peut paniquer sur un fichier abîmé : c'est alors « illisible ».
async fn texte_pdf(octets: Vec<u8>) -> Option<String> {
    let tache = tokio::task::spawn_blocking(move || {
        // Un saut de page entre deux pages : il sert à ouvrir le document au bon endroit.
        pdf_extract::extract_text_from_mem_by_pages(&octets).ok().map(|p| p.join("\u{c}"))
    });
    let t = tokio::time::timeout(DELAI_PDF, tache).await.ok()?.ok()??;
    // Un PDF fait d'images n'a pas de texte.
    (!t.trim().is_empty()).then(|| defaire_ligatures(&t))
}

/// Les PDF collent souvent deux lettres en un signe (« ﬁ »), posent l'accent à part ou coupent les mots.
fn defaire_ligatures(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars().take(4_000_000) {
        match c {
            '\u{fb00}' => s.push_str("ff"),
            '\u{fb01}' => s.push_str("fi"),
            '\u{fb02}' => s.push_str("fl"),
            '\u{fb03}' => s.push_str("ffi"),
            '\u{fb04}' => s.push_str("ffl"),
            '\u{ad}' | '\u{200b}' | '\u{300}'..='\u{36f}' => {}
            c => s.push(c),
        }
    }
    s
}

/// PDF du même site vers lesquels une page pointe.
fn pdf_lies(html: &str, adresse: &str, hote: &str) -> Vec<String> {
    let (Ok(re), Ok(base)) =
        (Regex::new(r#"(?i)href\s*=\s*["']([^"']+\.pdf(?:[?#][^"']*)?)["']"#), url::Url::parse(adresse))
    else {
        return Vec::new();
    };
    let nu = |h: &str| h.strip_prefix("www.").unwrap_or(h).to_string();
    let mut v: Vec<String> = Vec::new();
    for c in re.captures_iter(html) {
        let Ok(mut u) = base.join(&c[1].replace("&amp;", "&")) else { continue };
        u.set_fragment(None);
        let a = u.to_string();
        if hote_public(&a).is_some_and(|h| nu(&h) == nu(hote)) && !v.contains(&a) {
            v.push(a);
        }
        if v.len() >= LIES_PAR_PAGE {
            break;
        }
    }
    v
}

/// Prénom et nom figurent dans le texte à peu de distance : colonnes d'un tableau, second prénom.
fn noms_proches(p: &Profil, texte: &str) -> bool {
    const ECART: usize = 60;
    if p.prenom.is_empty() || p.nom.is_empty() {
        return false;
    }
    let t = plier(texte).replace('-', " ");
    let places = |quoi: &str| {
        let q = plier(quoi).replace('-', " ");
        t.match_indices(q.as_str())
            .filter(|(i, m)| {
                !t[..*i].chars().next_back().is_some_and(char::is_alphanumeric)
                    && !t[i + m.len()..].chars().next().is_some_and(char::is_alphanumeric)
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    let b = places(&p.nom);
    places(&p.prenom).iter().any(|i| b.iter().any(|j| i.abs_diff(*j) <= ECART))
}

/// Une page lue, si c'est un PDF, et les PDF vers lesquels elle pointe.
struct Lue {
    lecture: Lecture,
    pdf: bool,
    lies: Vec<String>,
}

pub async fn lire_page(client: &Client, adresse: &str, hote: &str) -> Lecture {
    let (adresse, hote) = actuelle(adresse.into(), hote.into());
    lire(client, &adresse, &hote).await.lecture
}

async fn lire(client: &Client, adresse: &str, hote: &str) -> Lue {
    let mut lue = Lue { lecture: Lecture::Illisible, pdf: adresse_pdf(adresse), lies: Vec::new() };
    let nu = hote.strip_prefix("www.").unwrap_or(hote).to_string();
    let autorisation = Autorisation::avec([hote.to_string(), format!("www.{nu}"), nu]);
    let entetes = [("accept", "text/html,text/plain,application/pdf")];
    let lecture = client.get(SOURCE_PAGE, adresse, &entetes, &autorisation);
    let delai = if lue.pdf { DELAI_PDF } else { DELAI_PAGE };
    let Ok(Ok(r)) = tokio::time::timeout(delai, lecture).await else { return lue };
    let texte = match r.statut {
        404 | 410 => {
            lue.lecture = Lecture::Absente;
            return lue;
        }
        200 => match r.pdf {
            Some(octets) => {
                lue.pdf = true;
                texte_pdf(octets).await
            }
            None => r.entete("content-type").is_none_or(|t| t.starts_with("text/") || t.contains("html")).then(|| {
                lue.lies = pdf_lies(&r.corps, &r.adresse_finale, hote);
                site::texte_brut(&r.corps)
            }),
        },
        _ => None,
    };
    if let Some(t) = texte {
        lue.lecture = Lecture::Texte(t);
    }
    lue
}

/// Adresse actuelle d'un document déménagé. Juridoc a fermé, et les moteurs rendent encore ses
/// liens : le même numéro du Journal officiel se lit sur Leginova.
fn demenagee(adresse: &str) -> Option<String> {
    let u = url::Url::parse(adresse).ok()?;
    let h = u.host_str()?;
    if !h.ends_with("juridoc.gouv.nc") {
        return None;
    }
    let chemin = u.path().to_ascii_lowercase();
    let n = chemin.contains("/jdjonc.nsf/").then(|| chemin.rsplit('/').next())??.strip_suffix(".pdf")?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .then(|| format!("https://leginova.gouv.nc/api/jonc/{n}/pdf"))
}

/// L'adresse et l'hôte à lire et à montrer.
fn actuelle(adresse: String, hote: String) -> (String, String) {
    match demenagee(&adresse) {
        Some(a) => (a, "leginova.gouv.nc".into()),
        None => (adresse, hote),
    }
}

/// Clé d'une page : sans protocole, « www. », ancre ni barre finale. Un document déménagé garde la
/// même clé sous ses deux adresses.
pub fn cle_page(adresse: &str) -> String {
    let nouvelle = demenagee(adresse);
    let adresse = nouvelle.as_deref().unwrap_or(adresse);
    let a = adresse.split('#').next().unwrap_or_default().trim_end_matches('/');
    let a = a.strip_prefix("https://").or_else(|| a.strip_prefix("http://")).unwrap_or(a);
    a.strip_prefix("www.").unwrap_or(a).to_string()
}

/// La page montre des coordonnées, pas seulement un nom ou un pseudo.
pub fn sensible(p: &Page) -> bool {
    p.autre_numero || p.autre_courriel || p.montre.iter().any(|m| m != "Nom" && m != "Pseudo")
}

/// Le moteur rend parfois un renvoi « google.com/goto » au lieu de la page.
pub(crate) fn est_renvoi(adresse: &str) -> bool {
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
    pages.into_iter().filter(|p| vues.insert(cle_page(&p.adresse))).collect()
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
    let mut brut = sans_markdown(&site::texte_brut(&r.description));
    let dans_texte = texte.map(|t| reconnaitre(p, t)).unwrap_or_default();
    // L'extrait du moteur ne montre pas toujours ce que la page contient (documents surtout).
    if let Some(t) = texte
        && (dans_texte.montre.len() > reconnaitre(p, &brut).montre.len()
            || (numero_a_cote(p, t) && !numero_a_cote(p, &brut)))
    {
        brut = sans_markdown(t);
    }
    let autre = numero_a_cote(p, &brut) || texte.is_some_and(|t| numero_a_cote(p, t));
    let autre_courriel = courriel_a_cote(p, &brut) || texte.is_some_and(|t| courriel_a_cote(p, t));
    let (propre, _) = masquer_inconnus(p, &brut);
    let extrait = passage(p, &propre);
    Some(Page {
        adresse: r.url.clone(),
        hote,
        titre,
        extrait,
        autre_numero: autre,
        autre_courriel,
        montre: reconnu.montre,
        cles: reconnu.cles,
        numero: reconnu.numero,
        lue: texte.is_some(),
        dans_page: !dans_texte.montre.is_empty(),
        ..Default::default()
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
        + if p.autre_courriel { 3 } else { 0 }
}

/// Les pages qui exposent le plus d'abord.
pub(crate) fn trier(pages: &mut [Page]) {
    pages.sort_by_key(|x| std::cmp::Reverse(poids(x)));
}

/// Page trouvée par une question entre guillemets, mais que Reflet n'a pas pu lire (réseau social,
/// accès refusé) : gardée à part, l'utilisateur la vérifie.
fn a_verifier(p: &Profil, r: &Resultat, hote: String) -> Page {
    let masquer = |s: &str| masquer_inconnus(p, &sans_markdown(&site::texte_brut(s))).0;
    Page {
        adresse: r.url.clone(),
        hote,
        titre: masquer(&r.title),
        extrait: passage(p, &masquer(&r.description)),
        ..Default::default()
    }
}

/// PDF scanné : presque pas de texte, le nom peut figurer dans l'image.
fn scanne(texte: &str) -> bool {
    texte.chars().filter(|c| c.is_alphanumeric()).count() < 400
}

/// Ce que Reflet garde d'une page proposée par le moteur ou liée depuis une autre.
fn retenir(p: &Profil, r: &Resultat, hote: String, lue: &Lue, proposee: bool) -> Option<Page> {
    // Le moteur garde longtemps l'extrait d'une page supprimée : son lien ne mène plus à rien.
    if lue.lecture == Lecture::Absente {
        return None;
    }
    let mut page = assembler(p, r, hote.clone(), lue.lecture.texte()).or_else(|| match &lue.lecture {
        Lecture::Illisible => proposee.then(|| a_verifier(p, r, hote)),
        Lecture::Texte(t) if lue.pdf && noms_proches(p, t) => Some(Page { lue: true, ..a_verifier(p, r, hote) }),
        Lecture::Texte(t) if lue.pdf && proposee && scanne(t) => Some(a_verifier(p, r, hote)),
        _ => None,
    })?;
    page.pdf = lue.pdf;
    if let (true, Some(n)) = (lue.pdf, lue.lecture.texte().and_then(|t| page_du_profil(p, t))) {
        page.adresse = format!("{}#page={n}", page.adresse.split('#').next().unwrap_or_default());
    }
    Some(page)
}

/// La page d'un PDF qui en dit le plus sur le profil, à partir de 2.
fn page_du_profil(p: &Profil, texte: &str) -> Option<usize> {
    let noms = noms_plies(p);
    let mut mieux: Option<(usize, usize)> = None;
    for (i, t) in texte.split('\u{c}').enumerate() {
        let plie = plier(t).replace('-', " ");
        let cite = noms.iter().any(|n| contient(&plie, n))
            || p.pseudos.iter().chain(&p.courriels).any(|s| contient(&plie, &plier(s).replace('-', " ")));
        if cite {
            let n = reconnaitre(p, t).montre.len();
            if mieux.is_none_or(|(_, m)| n > m) {
                mieux = Some((i + 1, n));
            }
        }
    }
    mieux.map(|(i, _)| i).filter(|i| *i > 1)
}

/// Nom de fichier lisible, pour un PDF dont le moteur ne donne pas le titre.
fn nom_de_fichier(adresse: &str) -> String {
    let nom = adresse.split(['?', '#']).next().unwrap_or_default().rsplit('/').next().unwrap_or_default();
    nom.replace("%20", " ").replace(['_', '+'], " ")
}

/// Relit une page connue que le moteur n'a pas rendue ; `None` si elle ne montre plus rien.
fn revoir(p: &Profil, ancienne: &Page, l: &Lecture) -> Option<Page> {
    let mut n = ancienne.clone();
    match l {
        Lecture::Absente => None,
        Lecture::Illisible => Some(n),
        Lecture::Texte(t) => {
            let r = reconnaitre(p, t);
            if r.montre.is_empty() {
                // Jamais lue avec la donnée : le moteur l'avait vue, la page ne prouve rien.
                // Un PDF « à vérifier » le reste.
                return (!ancienne.dans_page && (ancienne.pdf || !ancienne.montre.is_empty())).then_some(n);
            }
            if ancienne.dans_page || ancienne.montre.is_empty() {
                (n.montre, n.cles, n.numero) = (r.montre, r.cles, r.numero);
            }
            n.autre_numero = numero_a_cote(p, t) || (n.autre_numero && !ancienne.dans_page);
            n.autre_courriel = courriel_a_cote(p, t) || (n.autre_courriel && !ancienne.dans_page);
            n.lue = true;
            n.dans_page = true;
            Some(n)
        }
    }
}

enum Alire {
    Neuve(Resultat, String),
    Connue(Page),
}

/// Lance toutes les questions, lit les pages trouvées, relit celles que Reflet connaissait, et dit
/// ce qu'elles montrent. Sur arrêt, rend ce qui est déjà trouvé.
pub async fn chercher(
    client: &Client,
    p: &Profil,
    cle: Option<&str>,
    connues: &[Page],
    posees: &BTreeMap<String, String>,
    suivi: &Suivi,
) -> Result<Bilan, Erreur> {
    let mut questions = questions(p);
    if questions.is_empty() {
        return Err(Erreur::Refus("Ajoutez d’abord votre nom ou une adresse à votre profil".into()));
    }
    // Les précisions tirées des pages déjà connues prennent rang avec les autres : jamais posées, elles
    // passent avant les questions générales de la fois précédente.
    questions.extend(affiner(p, connues));
    let mut bilan = Bilan { le: maintenant(), attendues: questions.clone(), ..Default::default() };
    // Les questions jamais traitées d'abord, puis les plus anciennes : si la limite du jour coupe la
    // recherche, la suivante reprend là où celle-ci s'arrête.
    questions.sort_by_key(|q| posees.get(q).cloned().unwrap_or_default());
    let mut trouves: BTreeMap<String, (usize, Resultat, String)> = BTreeMap::new();
    let mut echecs = 0;
    // D'abord sans compte ; la clé gratuite, s'il y en a une, ne sert qu'une fois le plafond atteint.
    let mut avec: Option<&str> = None;
    let mut i = 0;
    while i < questions.len() {
        let lot = if avec.is_some() { 1 } else { QUESTIONS_A_LA_FOIS };
        let fin = (i + lot).min(questions.len());
        suivi.avancer("recherche", i, questions.len(), None);
        let envoi = futures::future::join_all(
            questions[i..fin].iter().map(|q| interroger(client, avec, q, combien(q, cle.is_some()))),
        );
        let reponses = tokio::select! {
            biased;
            () = suivi.arret.attendre() => break,
            r = envoi => r,
        };
        let mut arret = None;
        for r in reponses {
            match r {
                Ok(liste) if arret.is_none() => {
                    bilan.questions += 1;
                    bilan.posees.push(questions[i].clone());
                    i += 1;
                    for r in liste {
                        let Some(hote) = hote_public(&r.url) else { continue };
                        let rang = trouves.len();
                        trouves.entry(cle_page(&r.url)).or_insert((rang, r, hote));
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
                    _ => LIMITE_DU_JOUR,
                };
                if bilan.questions == 0 {
                    return Err(Erreur::Refus(motif.into()));
                }
                bilan.avertissement = format!("{motif} {} recherches faites sur {}.", bilan.questions, questions.len());
                break;
            }
            None => {}
        }
        if avec.is_some() && i < questions.len() {
            tokio::select! {
                () = suivi.arret.attendre() => break,
                () = tokio::time::sleep(PAUSE_AVEC_CLE) => {}
            }
        }
    }
    if bilan.questions == 0 && suivi.arret.demande() {
        return Err(Erreur::Refus("Recherche arrêtée avant le premier résultat".into()));
    }
    if bilan.questions == 0 {
        return Err(Erreur::Reseau("Firecrawl n’a répondu à aucune recherche".into()));
    }
    if echecs > 0 && bilan.avertissement.is_empty() {
        bilan.avertissement = format!("{echecs} recherche(s) sans réponse : résultats peut-être incomplets.");
    }
    if p.territoire != "metropole" && !suivi.arret.demande() {
        for n in noms(p).iter().take(3) {
            let envoi = interroger_leginova(client, n);
            let r = tokio::select! {
                biased;
                () = suivi.arret.attendre() => break,
                r = envoi => r,
            };
            match r {
                Ok(liste) => {
                    for r in liste {
                        let rang = trouves.len();
                        trouves.entry(cle_page(&r.url)).or_insert((rang, r, "leginova.gouv.nc".into()));
                    }
                }
                Err(_) if bilan.avertissement.is_empty() => {
                    bilan.avertissement = "Le Journal officiel de la Nouvelle-Calédonie n’a pas répondu.".into();
                }
                Err(_) => {}
            }
        }
    }
    let connues: Vec<Page> = connues
        .iter()
        .filter(|x| !est_renvoi(&x.adresse) && !trouves.contains_key(&cle_page(&x.adresse)))
        .cloned()
        .collect();
    let deja: std::collections::HashSet<String> =
        trouves.keys().cloned().chain(connues.iter().map(|x| cle_page(&x.adresse))).collect();
    let mut liste: Vec<_> = trouves.into_values().collect();
    liste.sort_by_key(|(rang, ..)| *rang);
    bilan.non_lues = liste.len().saturating_sub(MAX_PAGES);
    let a_lire: Vec<(bool, Alire)> = liste
        .into_iter()
        .enumerate()
        .map(|(i, (_, r, hote))| (i < MAX_PAGES, Alire::Neuve(r, hote)))
        .chain(connues.iter().enumerate().map(|(i, x)| (i < MAX_RELUES, Alire::Connue(x.clone()))))
        .collect();
    let total = a_lire.len();
    let mut flux = futures::stream::iter(a_lire.into_iter().enumerate())
        .map(|(rang, (mut lisible, quoi))| async move {
            match quoi {
                Alire::Neuve(mut r, mut hote) => {
                    if lisible && est_renvoi(&r.url) {
                        match resoudre(client, &r.url).await {
                            Some((vers, h)) => (r.url, hote) = (vers, h),
                            None => lisible = false,
                        }
                    }
                    (r.url, hote) = actuelle(r.url, hote);
                    let lue = if lisible {
                        lire(client, &r.url, &hote).await
                    } else {
                        Lue { lecture: Lecture::Illisible, pdf: adresse_pdf(&r.url), lies: Vec::new() }
                    };
                    let page = retenir(p, &r, hote, &lue, lisible && !r.a_prouver);
                    // Seule une page où le profil figure vraiment mène à ses documents.
                    let lies = if page.as_ref().is_some_and(|x| x.dans_page) { lue.lies } else { Vec::new() };
                    (rang, page, None, lies)
                }
                Alire::Connue(mut x) => {
                    (x.adresse, x.hote) = actuelle(x.adresse, x.hote);
                    let l = if lisible { lire_page(client, &x.adresse, &x.hote).await } else { Lecture::Illisible };
                    let vue = revoir(p, &x, &l);
                    let partie = (vue.is_none() && !x.montre.is_empty()).then_some(x.adresse);
                    (rang, vue, partie, Vec::new())
                }
            }
        })
        .buffer_unordered(PAGES_A_LA_FOIS);
    let mut pages: Vec<(usize, Page)> = Vec::new();
    let mut fait = 0;
    let mut lies: Vec<String> = Vec::new();
    loop {
        let suivant = tokio::select! {
            biased;
            () = suivi.arret.attendre() => break,
            x = flux.next() => x,
        };
        let Some((rang, page, partie, documents)) = suivant else { break };
        fait += 1;
        lies.extend(documents);
        suivi.avancer("lecture", fait, total, page.clone().filter(sensible));
        match (page, partie) {
            (Some(x), _) => pages.push((rang, x)),
            (None, Some(a)) => bilan.disparues.push(a),
            (None, None) => bilan.ecartees += 1,
        }
    }
    drop(flux);
    // Les PDF liés depuis une page qui cite le profil : gardés seulement si le profil y figure.
    lies.retain(|a| !deja.contains(&cle_page(a)));
    let mut vus = std::collections::HashSet::new();
    lies.retain(|a| vus.insert(cle_page(a)));
    lies.truncate(MAX_LIES);
    let total = total + lies.len();
    let mut flux = futures::stream::iter(lies)
        .map(|url| async move {
            let hote = hote_public(&url)?;
            let lue = lire(client, &url, &hote).await;
            let r = Resultat { title: nom_de_fichier(&url), url, ..Default::default() };
            retenir(p, &r, hote, &lue, false).filter(|x| x.lue)
        })
        .buffer_unordered(PAGES_A_LA_FOIS);
    loop {
        let suivant = tokio::select! {
            biased;
            () = suivi.arret.attendre() => break,
            x = flux.next() => x,
        };
        let Some(page) = suivant else { break };
        fait += 1;
        suivi.avancer("lecture", fait, total, page.clone().filter(sensible));
        if let Some(x) = page {
            pages.push((usize::MAX, x));
        }
    }
    pages.sort_by_key(|(rang, _)| *rang);
    bilan.pages = pages.into_iter().map(|(_, x)| x).collect();
    if !suivi.arret.demande() && bilan.avertissement.is_empty() {
        preciser(client, p, cle, avec, &mut bilan, &deja, suivi).await;
    }
    if suivi.arret.demande() {
        bilan.avertissement = "Recherche arrêtée à votre demande : résultats partiels.".into();
        // Les pages connues pas encore relues restent.
        bilan.pages.extend(connues.into_iter().filter(|x| !bilan.disparues.contains(&x.adresse)));
    }
    bilan.pages = sans_doublon(std::mem::take(&mut bilan.pages));
    trier(&mut bilan.pages);
    Ok(bilan)
}

/// Seconde passe : affine d'après les pages que la première vient de trouver.
async fn preciser(
    client: &Client,
    p: &Profil,
    cle: Option<&str>,
    mut avec: Option<&str>,
    bilan: &mut Bilan,
    deja: &std::collections::HashSet<String>,
    suivi: &Suivi,
) {
    let neuves: Vec<String> = affiner(p, &bilan.pages).into_iter().filter(|q| !bilan.attendues.contains(q)).collect();
    let mut liens: Vec<Lien> = Vec::new();
    let mut i = 0;
    while let Some(q) = neuves.get(i) {
        suivi.avancer("precision", i, neuves.len(), None);
        if avec.is_some() {
            tokio::select! {
                () = suivi.arret.attendre() => return,
                () = tokio::time::sleep(PAUSE_AVEC_CLE) => {}
            }
        }
        let r = tokio::select! {
            biased;
            () = suivi.arret.attendre() => return,
            r = interroger(client, avec, q, combien(q, cle.is_some())) => r,
        };
        match r {
            Ok(l) => {
                bilan.questions += 1;
                bilan.attendues.push(q.clone());
                bilan.posees.push(q.clone());
                liens.extend(l.into_iter().filter(|r| !deja.contains(&cle_page(&r.url))).map(|r| Lien {
                    url: r.url,
                    titre: r.title,
                    extrait: r.description,
                }));
            }
            Err(Echec::Plafond) if avec.is_none() && cle.is_some() => {
                avec = cle;
                continue;
            }
            Err(Echec::Autre(_)) => {}
            Err(_) => {
                bilan.avertissement = format!("{LIMITE_DU_JOUR} Les recherches de précision restent à faire.");
                bilan.attendues.extend(neuves[i..].iter().cloned());
                break;
            }
        }
        i += 1;
    }
    let trouvees = lire_liens(client, p, liens, &bilan.pages, "precision", suivi).await;
    bilan.pages.extend(trouvees);
}

/// Lit les liens rendus par l'extension compagnon ou par la seconde passe, et garde les pages où le profil figure. Les pages
/// déjà gardées ne sont pas relues.
pub async fn lire_liens(
    client: &Client,
    p: &Profil,
    liens: Vec<Lien>,
    connues: &[Page],
    etape: &str,
    suivi: &Suivi,
) -> Vec<Page> {
    let mut vus: std::collections::HashSet<String> = connues.iter().map(|x| cle_page(&x.adresse)).collect();
    let mut a_lire: Vec<(Resultat, String)> = liens
        .into_iter()
        .filter_map(|l| {
            let hote = hote_public(&l.url)?;
            // Un moteur oublie parfois les guillemets : illisible, seul un PDF reste à vérifier.
            let a_prouver = !adresse_pdf(&l.url);
            vus.insert(cle_page(&l.url))
                .then_some((Resultat { title: l.titre, url: l.url, description: l.extrait, a_prouver }, hote))
        })
        .take(MAX_LIENS)
        .collect();
    let mut pages = Vec::new();
    // Deux tours : les pages, puis les PDF vers lesquels elles pointent.
    for tour in 0..2 {
        let total = a_lire.len();
        let mut lies: Vec<String> = Vec::new();
        let mut flux = futures::stream::iter(a_lire)
            .map(|(mut r, ancien)| async move {
                let hote;
                (r.url, hote) = actuelle(r.url, ancien);
                let lue = lire(client, &r.url, &hote).await;
                let page = retenir(p, &r, hote, &lue, !r.a_prouver);
                let lies = if tour == 0 && page.as_ref().is_some_and(|x| x.dans_page) { lue.lies } else { Vec::new() };
                (page, lies)
            })
            .buffer_unordered(PAGES_A_LA_FOIS);
        let mut fait = 0;
        loop {
            let suivant = tokio::select! {
                biased;
                () = suivi.arret.attendre() => return pages,
                x = flux.next() => x,
            };
            let Some((page, l)) = suivant else { break };
            fait += 1;
            suivi.avancer(etape, fait, total, page.clone().filter(sensible));
            pages.extend(page);
            lies.extend(l);
        }
        drop(flux);
        a_lire = lies
            .into_iter()
            .filter(|a| vus.insert(cle_page(a)))
            .take(MAX_LIES)
            .filter_map(|url| {
                let hote = hote_public(&url)?;
                Some((Resultat { title: nom_de_fichier(&url), url, a_prouver: true, ..Default::default() }, hote))
            })
            .collect();
    }
    sans_doublon(pages)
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
    fn nom_inverse_et_trait_d_union() {
        assert!(questions(&profil()).contains(&"\"Exemple Marie\"".to_string()));
        assert_eq!(
            (
                combien("\"Marie Exemple\"", false),
                combien("\"Marie Exemple\" Nouméa", false),
                combien("\"marie98\"", false)
            ),
            (30, 10, 10)
        );
        assert_eq!(combien("\"marie98\"", true), 30);
        let p = Profil { prenom: "Jean-Paul".into(), nom: "Exemple".into(), ..Default::default() };
        for t in ["Jean Paul EXEMPLE", "Exemple, Jean-Paul", "EXEMPLE Jean-Paul"] {
            assert_eq!(reconnaitre(&p, t).montre, ["Nom"], "{t}");
        }
    }

    #[test]
    fn page_illisible_gardee_a_part() {
        let r = Resultat {
            title: "Profil".into(),
            url: "https://reseau.example/x".into(),
            description: "Tél 55 44 33".into(),
            ..Default::default()
        };
        let x = a_verifier(&profil(), &r, "reseau.example".into());
        assert!(x.montre.is_empty() && !x.lue && !sensible(&x) && x.extrait.contains("[numéro masqué]"));
        let l = |t: &str| revoir(&profil(), &x, &Lecture::Texte(t.into()));
        assert!(l("Rien ici").is_none());
        assert_eq!(l("Marie Exemple").unwrap().montre, ["Nom"]);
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
    fn page_connue_revue() {
        let p = profil();
        let vue =
            Page { montre: vec!["Nom".into(), "Numéro de téléphone".into()], dans_page: true, ..Default::default() };
        let texte = |t: &str| Lecture::Texte(t.into());
        assert!(revoir(&p, &vue, &Lecture::Absente).is_none());
        assert!(revoir(&p, &vue, &texte("Rien ici")).is_none());
        assert_eq!(revoir(&p, &vue, &texte("Marie Exemple, trésorière")).unwrap().montre, ["Nom"]);
        assert_eq!(revoir(&p, &vue, &Lecture::Illisible).unwrap(), vue);
        // Vue seulement par le moteur : une page sans la donnée ne prouve pas sa disparition.
        let extrait = Page { dans_page: false, ..vue.clone() };
        assert!(revoir(&p, &extrait, &texte("Rien ici")).is_some());
    }

    #[test]
    fn extrait_tire_de_la_page() {
        let r = Resultat {
            title: "Liste".into(),
            url: "https://x.example/l.pdf".into(),
            description: "Document".into(),
            ..Default::default()
        };
        let texte = "Membres\n Marie  Exemple 12 34 56\n Paul 44 55 66";
        let p = assembler(&profil(), &r, "x.example".into(), Some(texte)).unwrap();
        assert!(p.dans_page && p.extrait.contains("Marie Exemple 12 34 56"), "{}", p.extrait);
        assert!(!p.extrait.contains("44 55 66"));
    }

    #[tokio::test]
    async fn pdf_abime_illisible() {
        assert!(texte_pdf(b"%PDF-1.4 nimporte quoi".to_vec()).await.is_none());
    }

    #[test]
    fn faux_numero_a_cote_du_nom() {
        // Aucun numéro dans le profil : il est signalé quand même, et jamais montré.
        let p = Profil { telephones: Vec::new(), ..profil() };
        assert!(questions(&p).iter().any(|q| q.starts_with("(\"Marie Exemple\" OR \"Exemple Marie\") (tél OR")));
        let r = Resultat {
            url: "https://x.example/l".into(),
            description: "Marie Exemple, tatoueuse".into(),
            ..Default::default()
        };
        for n in ["55 44 33", "55.44.33", "+687554433", "Tél. 554433", "55-44-33", "06 11 22 33 44"] {
            let t = format!("{} Marie Exemple, Nouméa {n} {}", "mot ".repeat(200), "fin ".repeat(200));
            let x = assembler(&p, &r, "x.example".into(), Some(&t)).unwrap();
            assert!(x.autre_numero && x.extrait.contains(MASQUE), "{n} : {}", x.extrait);
            assert!(!x.extrait.contains("44") && !x.extrait.contains("33"), "{n}");
        }
        // Le standard du site, loin du nom, n'est pas le numéro de la personne.
        let loin = format!("Marie Exemple {} Tél. 55 44 33", "mot ".repeat(100));
        assert!(!assembler(&p, &r, "x.example".into(), Some(&loin)).unwrap().autre_numero);
        // Le numéro du profil n'est pas « inconnu », et une partie d'un autre numéro n'est pas le sien.
        assert!(!numero_a_cote(&profil(), "Marie Exemple +687123456"));
        assert!(reconnaitre(&profil(), "Marie Exemple +687123456").montre.len() == 2);
        assert_eq!(reconnaitre(&profil(), "Marie Exemple 01 12 34 56 78").montre, ["Nom"]);
    }

    #[test]
    fn pdf_cherches_et_gardes() {
        let p = profil();
        let q = questions(&p);
        for x in ["\"Marie Exemple\" filetype:pdf", "\"Exemple Marie\" filetype:pdf", "\"marie98\" filetype:pdf"] {
            assert!(q.iter().any(|y| y == x), "{x}");
        }
        assert_eq!(combien("\"Marie Exemple\" filetype:pdf", false), 30);

        let r = Resultat { url: "https://x.example/l.pdf".into(), title: "Liste".into(), ..Default::default() };
        let garde = |t: Lecture, proposee| {
            let lue = Lue { lecture: t, pdf: true, lies: Vec::new() };
            retenir(&p, &r, "x.example".into(), &lue, proposee)
        };
        let texte = |t: &str| Lecture::Texte(format!("{t} {}", "mot ".repeat(300)));
        assert!(garde(texte("Présents : EXEMPLE Marie"), true).is_some_and(|x| x.pdf && x.montre == ["Nom"]));
        // Colonnes éloignées, scan sans texte : à vérifier ; document lu sans le nom : écarté.
        assert!(garde(texte("Marie, née à Nouméa, Exemple"), true).is_some_and(|x| x.lue && x.montre.is_empty()));
        assert!(garde(Lecture::Texte("Page 1".into()), true).is_some_and(|x| !x.lue && x.montre.is_empty()));
        assert!(garde(Lecture::Texte("Page 1".into()), false).is_none());
        assert!(garde(texte("Rien ici"), true).is_none());
        // Page supprimée : écartée même si l'extrait du moteur montre encore le profil.
        let r = Resultat { title: "Marie Exemple, 12 34 56".into(), ..r.clone() };
        let morte = Lue { lecture: Lecture::Absente, pdf: true, lies: Vec::new() };
        assert!(retenir(&p, &r, "x.example".into(), &morte, true).is_none());
        let muette = Lue { lecture: Lecture::Illisible, ..morte };
        assert!(retenir(&p, &r, "x.example".into(), &muette, true).is_some());
        assert_eq!(defaire_ligatures("o\u{fb03}ce Andre\u{301} cou\u{ad}pe"), "office Andre coupe");
    }

    #[test]
    fn questions_pour_le_navigateur() {
        let q = questions_navigateur(&profil(), &[]);
        assert_eq!(q.len(), questions(&profil()).len());
        assert!(q.contains(&("\"Exemple Marie\" filetype:pdf".into(), 2)));
        // Vingt minutes au plus par moteur, à une recherche toutes les 30 secondes.
        assert!(q.iter().map(|(_, n)| n).sum::<usize>() <= 40);
    }

    #[test]
    fn journal_officiel() {
        let corps = r#"{"listResultat":[{"joncNumero":"10527","joncDatePublication":"2023-02-17T00:00:00"},
            {"joncNumero":"10527"},{"slugTexteConsolide":"x"},{"joncNumero":"../x"}],"listMeilleureCorrespondance":[]}"#;
        let v = lire_leginova(corps).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].url, "https://leginova.gouv.nc/api/jonc/10527/pdf");
        assert_eq!(v[0].title, "Journal officiel de la Nouvelle-Calédonie n° 10527 17/02/2023");
        assert!(adresse_pdf(&v[0].url));
        let p = profil();
        assert!(questions(&p).iter().any(|q| q.ends_with("\"Exemple Marie\") site:nc filetype:pdf")));
        // Le PDF s'ouvre à la page du profil.
        let texte = format!("Sommaire {}\u{c}Page 2\u{c}Nouveau : EXEMPLE Marie, gérante", "mot ".repeat(300));
        let lue = Lue { lecture: Lecture::Texte(texte), pdf: true, lies: Vec::new() };
        let x = retenir(&p, &v[0], "leginova.gouv.nc".into(), &lue, false).unwrap();
        assert!(x.adresse.ends_with("/10527/pdf#page=3"));
        assert_eq!(cle_page(&x.adresse), cle_page(&v[0].url));
    }

    #[test]
    fn du_general_au_precis() {
        let p = profil();
        let q = questions(&p);
        assert_eq!(q[0], "\"Marie Exemple\"");
        // Numéros et adresses avant les documents : la limite du jour coupe par la fin.
        let rang = |x: &str| q.iter().position(|y| y.contains(x)).unwrap();
        assert!(rang("@gmail.com") < rang("filetype:pdf") && rang("(tél OR") < rang("filetype:pdf"));
        for t in &p.telephones {
            let e = &telephones::ecritures(&t.numero)[0];
            for x in q.iter().filter(|x| x.contains(e.as_str())) {
                assert!(x.contains("\"Marie Exemple\""), "un numéro ne part jamais seul : {x}");
            }
        }
        assert!(affiner(&p, &[]).is_empty());
        let vue = |h: &str, n: &str| Page {
            hote: h.into(),
            adresse: format!("https://{h}/{n}"),
            montre: vec![n.into()],
            dans_page: true,
            ..Default::default()
        };
        let v = affiner(
            &p,
            &[
                vue("www.club.example", "Nom"),
                vue("fr.linkedin.com", "Nom"),
                vue("annonces.example", "Numéro de téléphone"),
            ],
        );
        assert_eq!(v[0], "(\"Marie Exemple\" OR \"Exemple Marie\") site:annonces.example");
        assert!(v[1].ends_with(" site:club.example") && !v.iter().any(|x| x.contains("linkedin")));
        assert!(v[2].ends_with("-site:annonces.example -site:club.example"));
        assert!(v.len() <= MAX_AFFINEES);
        // Vue seulement dans l'extrait du moteur : rien ne prouve que le site parle de vous.
        assert!(affiner(&p, &[Page { dans_page: false, ..vue("x.example", "Nom") }]).is_empty());
    }

    #[test]
    fn numero_pres_du_nom_de_famille_ou_du_pseudo() {
        let p = profil();
        let n = telephones::lisible(&p.telephones[0].numero);
        assert!(
            reconnaitre(&p, &format!("Vélo à vendre, Mme Exemple, {n}")).montre.contains(&"Numéro de téléphone".into())
        );
        assert!(
            reconnaitre(&p, &format!("Vélo à vendre, marie98, {n}")).montre.contains(&"Numéro de téléphone".into())
        );
        assert!(reconnaitre(&p, &format!("Vélo à vendre, {n}")).montre.is_empty());
        let loin = format!("Mme Exemple {} {n}", "mot ".repeat(50));
        assert!(reconnaitre(&p, &loin).montre.is_empty());
    }

    #[test]
    fn adresse_inconnue_dite_et_masquee() {
        let p = profil();
        let r =
            Resultat { url: "https://x.example/l".into(), description: "Marie Exemple".into(), ..Default::default() };
        let page = |t: &str| assembler(&p, &r, "x.example".into(), Some(t)).unwrap();
        let x = page("Trésorière : Marie Exemple, ancienne@boite.example, depuis 2019");
        assert!(x.autre_courriel && sensible(&x) && !x.extrait.contains("ancienne@"), "{}", x.extrait);
        assert!(page(&format!("marie.exemple@boite.example {} Marie Exemple", "mot ".repeat(80))).autre_courriel);
        assert!(!page(&format!("Marie Exemple {} contact@club.example", "mot ".repeat(80))).autre_courriel);
        assert!(!page(&format!("Marie Exemple, {}", p.courriels[0])).autre_courriel);
    }

    #[test]
    fn juridoc_mene_a_leginova() {
        let vieux = "https://mobi-juridoc.gouv.nc/juridoc/jdjonc.nsf/221BD167EB09CD69/$file/9481.pdf?openelement";
        let neuf = "https://leginova.gouv.nc/api/jonc/9481/pdf";
        assert_eq!(demenagee(vieux).as_deref(), Some(neuf));
        assert_eq!(cle_page(vieux), cle_page(neuf));
        assert_eq!(demenagee("https://juridoc.gouv.nc/JuriDoc/JdTextes.nsf/x/$file/9481.pdf"), None);
        assert_eq!(demenagee("https://juridoc.gouv.nc/juridoc/jdjonc.nsf/x/$file/table.pdf"), None);
        assert_eq!(demenagee("https://x.example/jdjonc.nsf/9481.pdf"), None);
    }

    #[test]
    fn pdf_lies_du_meme_site() {
        let html = r#"<a href="/doc/ag.pdf#page=2">x</a><a href='https://www.x.example/b.PDF?v=1&amp;w=2'>y</a>
            <a href="/doc/ag.pdf">z</a><a href="https://autre.example/c.pdf">a</a><a href="/page">b</a>"#;
        assert_eq!(
            pdf_lies(html, "https://x.example/actu/", "x.example"),
            ["https://x.example/doc/ag.pdf", "https://www.x.example/b.PDF?v=1&w=2"]
        );
        assert_eq!(nom_de_fichier("https://x.example/a/Compte_rendu%202026.pdf?x=1"), "Compte rendu 2026.pdf");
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
