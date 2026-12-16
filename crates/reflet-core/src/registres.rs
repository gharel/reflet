//! Registres d'entreprises au nom du profil (spec 015). Seul le nom du profil part, vers trois
//! registres publics sans clé. L'année de naissance publiée est comparée ici, jamais envoyée.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::entreprise::{BODACC, ODS_NC, RECHERCHE, SOURCE_BODACC, SOURCE_RIDET, SOURCE_SIRENE};
use crate::entreprise::{encoder, forme_juridique, lieu_nc, odsql, texte};
use crate::moi::Profil;
use crate::reseau::{Client, SOURCE_REGISTRES};
use crate::suivi::Suivi;
use crate::veille::{plier, reconnaitre};
use crate::{Erreur, maintenant};

/// Une entrée d'un registre au nom du profil, et ce qu'elle publie.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Inscription {
    pub registre: String,
    pub adresse: String,
    pub numero: String,
    /// Société ou activité ; vide si l'annonce porte sur quelqu'un d'autre.
    pub titre: String,
    /// « Entrepreneur individuel », « Gérant », « Vente de fonds »…
    pub role: String,
    pub lieu: String,
    pub montre: Vec<String>,
    /// Mêmes clés que les pages (« nom », « adresse »…).
    pub cles: Vec<String>,
    /// L'année de naissance publiée est celle du profil.
    pub confirme: bool,
    pub active: bool,
    pub date: String,
    pub vu_le: String,
    pub nouveau: bool,
}

/// Mots d'un nom, sans accents, casse ni trait d'union.
fn mots(s: &str) -> Vec<String> {
    plier(s).split(|c: char| !c.is_alphanumeric()).filter(|m| !m.is_empty()).map(str::to_string).collect()
}

/// Les mots du nom, puis ceux du premier prénom, figurent tous dans le texte.
fn nomme(p: &Profil, t: &str) -> bool {
    let t = mots(t);
    let n = [mots(&p.nom), mots(&p.prenom)].concat();
    !p.nom.is_empty() && !p.prenom.is_empty() && n.iter().all(|m| t.contains(m))
}

/// Le nom d'usage est parfois entre parenthèses : « DUPONT (MARTIN) ».
fn meme_personne(p: &Profil, nom: &str, prenoms: &str) -> bool {
    let (n, pr) = (mots(nom), mots(prenoms));
    let contient = |ou: &[String], quoi: &[String]| !quoi.is_empty() && ou.windows(quoi.len()).any(|w| w == quoi);
    contient(&n, &mots(&p.nom)) && contient(&pr, &mots(&p.prenom))
}

/// `None` : homonyme d'une autre année ; sinon, vrai si l'année confirme.
fn comparer_annee(p: &Profil, annee: &str) -> Option<bool> {
    let mienne = p.naissance.get(..4).unwrap_or_default();
    if mienne.is_empty() || annee.len() < 4 {
        return Some(false);
    }
    annee.starts_with(mienne).then_some(true)
}

fn adresse_du_profil(p: &Profil, adresse: &str) -> bool {
    p.adresse_postale.chars().count() >= 8 && {
        let (a, b) = (mots(adresse), mots(&p.adresse_postale));
        // Le registre écrit « 12 RUE X 98800 NOUMEA », le profil « 12 rue X, Nouméa ».
        b.iter().all(|m| a.contains(m))
    }
}

fn depuis_sirene(p: &Profil, r: &Value) -> Option<Inscription> {
    let siren = texte(r, "siren");
    let ei = r.pointer("/complements/est_entrepreneur_individuel").and_then(Value::as_bool).unwrap_or(false);
    let siege = r.get("siege").cloned().unwrap_or(Value::Null);
    let vides = Vec::new();
    let d = r
        .get("dirigeants")
        .and_then(Value::as_array)
        .unwrap_or(&vides)
        .iter()
        .filter(|d| texte(d, "type_dirigeant") != "personne morale")
        .filter(|d| meme_personne(p, &texte(d, "nom"), &texte(d, "prenoms")))
        .find_map(|d| comparer_annee(p, &texte(d, "annee_de_naissance")).map(|c| (d, c)));
    let (d, confirme) = d?;
    let mut montre = vec!["Nom".to_string()];
    let mut cles = vec!["nom".to_string()];
    if !texte(d, "annee_de_naissance").is_empty() {
        montre.push("Année de naissance".into());
    }
    let adresse = texte(&siege, "adresse");
    let diffusee = texte(r, "statut_diffusion") == "O" && adresse.chars().any(|c| c.is_ascii_digit());
    if diffusee && adresse_du_profil(p, &adresse) {
        montre.push("Adresse postale".into());
        cles.push("adresse".into());
    } else if diffusee && ei {
        montre.push("Adresse de l’activité".into());
    }
    let qualite = texte(d, "qualite");
    Some(Inscription {
        registre: SOURCE_SIRENE.into(),
        adresse: format!("https://annuaire-entreprises.data.gouv.fr/entreprise/{siren}"),
        numero: siren,
        titre: texte(r, "nom_complet"),
        role: if ei || qualite.is_empty() { forme_juridique(&texte(r, "nature_juridique")) } else { qualite },
        lieu: texte(&siege, "libelle_commune"),
        montre,
        cles,
        confirme,
        active: texte(r, "etat_administratif") == "A",
        date: texte(r, "date_creation"),
        ..Default::default()
    })
}

fn depuis_bodacc(p: &Profil, a: &Value) -> Option<Inscription> {
    let commercant = texte(a, "commercant");
    let personnes = texte(a, "listepersonnes");
    let tout: Vec<String> = a
        .as_object()?
        .values()
        .filter_map(Value::as_str)
        // Les listes sont du JSON dans du texte : les échappements gênent la lecture.
        .map(|s| serde_json::from_str::<Value>(s).map_or_else(|_| s.to_string(), |v| v.to_string()))
        .collect();
    let tout = tout.join(" \n ");
    let r = reconnaitre(p, &tout);
    if !r.cles.iter().any(|c| c == "nom") && !nomme(p, &commercant) && !nomme_de_pres(p, &tout) {
        return None;
    }
    let (mut montre, mut cles) = (r.montre, r.cles);
    if !cles.iter().any(|c| c == "nom") {
        montre.insert(0, "Nom".into());
        cles.insert(0, "nom".into());
    }
    // Jamais le nom d'une autre personne : une société, ou vous.
    let societe = personnes.contains("\"pm\"");
    let titre = if nomme(p, &commercant) || societe { commercant } else { String::new() };
    Some(Inscription {
        registre: SOURCE_BODACC.into(),
        adresse: format!(
            "https://www.bodacc.fr/pages/annonces-commerciales-detail/?q.id=id:{}",
            encoder(&texte(a, "id"))
        ),
        numero: String::new(),
        titre,
        role: texte(a, "familleavis_lib"),
        lieu: texte(a, "ville"),
        montre,
        cles,
        active: true,
        date: texte(a, "dateparution"),
        ..Default::default()
    })
}

/// « DUPONT Marie Anne » : nom puis prénom à deux mots près, dans un sens ou dans l'autre.
fn nomme_de_pres(p: &Profil, t: &str) -> bool {
    let (t, n, pr) = (mots(t), mots(&p.nom), mots(&p.prenom));
    if n.is_empty() || pr.is_empty() {
        return false;
    }
    let places = |q: &[String]| -> Vec<usize> {
        t.windows(q.len()).enumerate().filter(|(_, w)| *w == q).map(|(i, _)| i).collect()
    };
    let (a, b) = (places(&n), places(&pr));
    a.iter().any(|i| b.iter().any(|j| i.abs_diff(*j) <= n.len().max(pr.len()) + 1))
}

fn depuis_ridet(p: &Profil, e: &Value) -> Option<Inscription> {
    let denomination = texte(e, "denomination");
    let enseigne = texte(e, "enseigne");
    if !nomme(p, &denomination) && !nomme(p, &enseigne) {
        return None;
    }
    let rid7 = texte(e, "rid7");
    Some(Inscription {
        registre: SOURCE_RIDET.into(),
        adresse: format!("https://data.gouv.nc/explore/dataset/entreprises-actives-au-ridet/table/?q={rid7}"),
        numero: rid7,
        titre: denomination,
        role: texte(e, "libelle_formjur"),
        lieu: lieu_nc(e),
        montre: vec!["Nom".into()],
        cles: vec!["nom".into()],
        active: true,
        ..Default::default()
    })
}

fn lignes(v: &Value) -> Vec<Value> {
    v.get("results").and_then(Value::as_array).cloned().unwrap_or_default()
}

async fn sirene(client: &Client, p: &Profil) -> Result<Vec<Inscription>, Erreur> {
    let a = format!(
        "{RECHERCHE}?nom_personne={}&prenoms_personne={}&type_personne=dirigeant&per_page=25",
        encoder(&p.nom),
        encoder(&p.prenom)
    );
    let v: Value = client.json(SOURCE_REGISTRES, &a, &[]).await?;
    Ok(lignes(&v).iter().filter_map(|r| depuis_sirene(p, r)).collect())
}

async fn bodacc(client: &Client, p: &Profil) -> Result<Vec<Inscription>, Erreur> {
    let filtre = format!("search(\"{}\") and search(\"{}\")", odsql(&p.nom), odsql(&p.prenom));
    let a = format!("{BODACC}?where={}&order_by=dateparution%20desc&limit=100", encoder(&filtre));
    let v: Value = client.json(SOURCE_REGISTRES, &a, &[]).await?;
    Ok(lignes(&v).iter().filter_map(|r| depuis_bodacc(p, r)).take(30).collect())
}

async fn ridet(client: &Client, p: &Profil) -> Result<Vec<Inscription>, Erreur> {
    let mut v: Vec<Inscription> = Vec::new();
    for (jeu, champ) in [
        ("entreprises-actives-au-ridet", "denomination"),
        ("etablissements-actifs-au-ridet", "denomination"),
        ("etablissements-actifs-au-ridet", "enseigne"),
    ] {
        let filtre = format!("search({champ}, \"{}\") and search({champ}, \"{}\")", odsql(&p.nom), odsql(&p.prenom));
        let a = format!("{ODS_NC}/{jeu}/records?where={}&limit=50", encoder(&filtre));
        let r: Value = client.json(SOURCE_REGISTRES, &a, &[]).await?;
        for i in lignes(&r).iter().filter_map(|e| depuis_ridet(p, e)) {
            if !v.iter().any(|x| x.numero == i.numero) {
                v.push(i);
            }
        }
    }
    Ok(v)
}

/// Interroge les trois registres ; rend aussi ceux qui n'ont pas répondu.
pub async fn chercher(client: &Client, p: &Profil, suivi: &Suivi) -> (Vec<Inscription>, Vec<String>) {
    let (mut v, mut muets) = (Vec::new(), Vec::new());
    // Un nom seul rendrait surtout des homonymes.
    if p.nom.is_empty() || p.prenom.is_empty() {
        return (v, muets);
    }
    suivi.avancer("registres", 0, 3, None);
    for (i, source) in [SOURCE_SIRENE, SOURCE_BODACC, SOURCE_RIDET].into_iter().enumerate() {
        let envoi = async {
            match i {
                0 => sirene(client, p).await,
                1 => bodacc(client, p).await,
                _ => ridet(client, p).await,
            }
        };
        let r = tokio::select! {
            biased;
            () = suivi.arret.attendre() => Err(Erreur::Refus("arrêt".into())),
            r = envoi => r,
        };
        match r {
            Ok(l) => v.extend(l),
            Err(_) => muets.push(source.to_string()),
        }
        suivi.avancer("registres", i + 1, 3, None);
    }
    for x in &mut v {
        x.vu_le = maintenant();
    }
    (v, muets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn profil() -> Profil {
        Profil {
            prenom: "Marie".into(),
            nom: "Exemple".into(),
            naissance: "1990-04-02".into(),
            adresse_postale: "12 rue des Essais, Nouméa".into(),
            ..Default::default()
        }
    }

    fn sirene_de(annee: &str, adresse: &str) -> Value {
        json!({
            "siren": "123456782", "nom_complet": "MARIE EXEMPLE", "nature_juridique": "1000",
            "etat_administratif": "A", "statut_diffusion": "O", "date_creation": "2020-01-02",
            "siege": {"adresse": adresse, "libelle_commune": "NOUMEA"},
            "complements": {"est_entrepreneur_individuel": true},
            "dirigeants": [
                {"nom": "AUTRE", "prenoms": "JEAN", "annee_de_naissance": "1950", "type_dirigeant": "personne physique"},
                {"nom": "EXEMPLE", "prenoms": "MARIE ANNE", "annee_de_naissance": annee, "type_dirigeant": "personne physique"}
            ]
        })
    }

    #[test]
    fn homonyme_ecarte_par_l_annee() {
        let i = depuis_sirene(&profil(), &sirene_de("1990", "12 RUE DES ESSAIS 98800 NOUMEA")).unwrap();
        assert!(i.confirme);
        assert_eq!(i.montre, ["Nom", "Année de naissance", "Adresse postale"]);
        assert_eq!(i.cles, ["nom", "adresse"]);
        assert!(depuis_sirene(&profil(), &sirene_de("1971", "")).is_none());
        // Sans date dans le profil, rien ne tranche : montré sans être confirmé.
        let p = Profil { naissance: String::new(), ..profil() };
        assert!(!depuis_sirene(&p, &sirene_de("1971", "")).unwrap().confirme);
        // L'adresse d'un autre lieu n'est pas dite « postale ».
        let i = depuis_sirene(&profil(), &sirene_de("1990", "3 RUE AUTRE 98800 NOUMEA")).unwrap();
        assert_eq!(i.montre[2], "Adresse de l’activité");
    }

    #[test]
    fn annonce_sans_nom_de_tiers() {
        let a = |commercant: &str, personnes: &str| json!({"id": "B1", "commercant": commercant, "listepersonnes": personnes, "familleavis_lib": "Ventes et cessions", "dateparution": "2024-01-02"});
        let pp = r#"{"personne": {"typePersonne": "pp", "nom": "TIERS", "prenom": "Paul"}, "vendeur": "EXEMPLE Anne Marie"}"#;
        let i = depuis_bodacc(&profil(), &a("TIERS Paul", pp)).unwrap();
        assert_eq!(i.titre, "");
        let pm = r#"{"personne": {"typePersonne": "pm", "administration": "Gérant : EXEMPLE Marie"}}"#;
        assert_eq!(depuis_bodacc(&profil(), &a("ATELIER FICTIF", pm)).unwrap().titre, "ATELIER FICTIF");
        // Nom et prénom portés par deux personnes différentes.
        let loin = r#"{"personne": {"typePersonne": "pm", "administration": "EXEMPLE Paul Henri nom d'usage : EXEMPLE, président ; TIERS Marie"}}"#;
        assert!(depuis_bodacc(&profil(), &a("X", loin)).is_none());
    }

    #[test]
    fn ridet_par_denomination() {
        let e = json!({"rid7": "1234567", "denomination": "EXEMPLE MARIE", "libelle_commune": "Nouméa"});
        assert_eq!(depuis_ridet(&profil(), &e).unwrap().numero, "1234567");
        let e = json!({"rid7": "1234567", "denomination": "EXEMPLE MARIELLE"});
        assert!(depuis_ridet(&profil(), &e).is_none());
    }
}
