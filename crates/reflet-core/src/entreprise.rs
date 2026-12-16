//! Fiche entreprise (spec 005) : RIDET (Nouvelle-Calédonie), Recherche d'entreprises de l'État
//! (SIRENE et RNE), BODACC. Les dirigeants s'affichent tels que publiés, sans date de naissance,
//! et l'adresse d'un entrepreneur individuel se limite à la commune (ADR 0002).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::constats::{Constat, Niveau, jours_depuis, trier};
use crate::numeros::{Requete, siren_valide, siret_valide};
use crate::reseau::Client;
use crate::{Erreur, maintenant};

pub const SOURCE_RIDET: &str = "RIDET (ISEE, data.gouv.nc)";
pub const SOURCE_SIRENE: &str = "Recherche d’entreprises (État)";
pub const SOURCE_BODACC: &str = "BODACC (DILA)";

pub(crate) const ODS_NC: &str = "https://data.gouv.nc/api/explore/v2.1/catalog/datasets";
pub(crate) const RECHERCHE: &str = "https://recherche-entreprises.api.gouv.fr/search";
pub(crate) const BODACC: &str =
    "https://bodacc-datadila.opendatasoft.com/api/explore/v2.1/catalog/datasets/annonces-commerciales/records";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Etablissement {
    pub numero: String,
    pub libelle: String,
    pub lieu: String,
    pub actif: bool,
    pub siege: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Dirigeant {
    pub nom: String,
    pub qualite: String,
    pub personne_morale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Annonce {
    pub date: String,
    pub famille: String,
    pub nature: String,
    pub tribunal: String,
    pub lien: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SourceLue {
    pub nom: String,
    pub lien: String,
    pub lu_le: String,
    /// Vide si la source a répondu.
    pub erreur: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct FicheEntreprise {
    /// « nc » ou « france ».
    pub pays: String,
    pub numero: String,
    pub denomination: String,
    pub sigle: String,
    pub enseignes: Vec<String>,
    pub forme: String,
    pub date_creation: String,
    pub date_fermeture: String,
    /// « active », « fermée », « absente des entreprises actives ».
    pub etat: String,
    pub activite: String,
    pub lieu: String,
    pub effectif: String,
    pub entrepreneur_individuel: bool,
    pub etablissements: Vec<Etablissement>,
    pub dirigeants: Vec<Dirigeant>,
    pub annonces: Vec<Annonce>,
    pub sources: Vec<SourceLue>,
    pub constats: Vec<Constat>,
    pub lu_le: String,
}

/// Résultat court d'une recherche par nom.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Candidat {
    pub pays: String,
    pub numero: String,
    pub denomination: String,
    pub lieu: String,
    pub activite: String,
    pub actif: bool,
}

pub(crate) fn texte(v: &Value, cle: &str) -> String {
    match v.get(cle) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

pub(crate) fn encoder(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Échappe une chaîne pour une requête ODSQL.
pub(crate) fn odsql(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

// ---------- RIDET ----------

async fn ridet_records(client: &Client, jeu: &str, filtre: &str, limite: u32) -> Result<Vec<Value>, Erreur> {
    let adresse = format!("{ODS_NC}/{jeu}/records?where={}&limit={limite}", encoder(filtre));
    let v: Value = client.json(SOURCE_RIDET, &adresse, &[]).await?;
    Ok(v.get("results").and_then(Value::as_array).cloned().unwrap_or_default())
}

pub async fn fiche_ridet(client: &Client, rid7: &str) -> FicheEntreprise {
    let mut fiche =
        FicheEntreprise { pays: "nc".into(), numero: rid7.to_string(), lu_le: maintenant(), ..Default::default() };
    let filtre = format!("rid7=\"{}\"", odsql(rid7));
    let mut source = SourceLue {
        nom: SOURCE_RIDET.into(),
        lien: "https://data.gouv.nc/explore/dataset/entreprises-actives-au-ridet/".into(),
        lu_le: maintenant(),
        erreur: String::new(),
    };
    match ridet_records(client, "entreprises-actives-au-ridet", &filtre, 1).await {
        Ok(liste) => {
            if let Some(e) = liste.first() {
                fiche.denomination = texte(e, "denomination");
                fiche.forme = texte(e, "libelle_formjur");
                fiche.activite = format!("{} ({})", texte(e, "libelle_naf"), texte(e, "code_ape"));
                fiche.lieu = lieu_nc(e);
                fiche.etat = "active".into();
                fiche.entrepreneur_individuel = texte(e, "code_formjur") == "10" || texte(e, "code_formjur") == "1000";
            } else {
                fiche.etat = "absente des entreprises actives".into();
            }
        }
        Err(e) => source.erreur = e.to_string(),
    }
    if source.erreur.is_empty() {
        match ridet_records(client, "etablissements-actifs-au-ridet", &filtre, 50).await {
            Ok(liste) => {
                for e in &liste {
                    let enseigne = texte(e, "enseigne");
                    if !enseigne.is_empty() && !fiche.enseignes.contains(&enseigne) {
                        fiche.enseignes.push(enseigne.clone());
                    }
                    let sigle = texte(e, "sigle");
                    if fiche.sigle.is_empty() && !sigle.is_empty() {
                        fiche.sigle = sigle;
                    }
                    let num = texte(e, "ndegetablissement");
                    fiche.etablissements.push(Etablissement {
                        numero: format!("{rid7}.{num}"),
                        libelle: if enseigne.is_empty() { texte(e, "libelle_naf") } else { enseigne },
                        lieu: lieu_nc(e),
                        actif: true,
                        siege: num == "001",
                    });
                }
                fiche.etablissements.sort_by(|a, b| a.numero.cmp(&b.numero));
            }
            Err(e) => source.erreur = e.to_string(),
        }
    }
    fiche.sources.push(source);
    fiche.constats = constats_entreprise(&fiche);
    fiche
}

pub(crate) fn lieu_nc(e: &Value) -> String {
    let commune = texte(e, "libelle_commune");
    let province = texte(e, "province");
    match (commune.is_empty(), province.is_empty()) {
        (false, false) => format!("{commune}, {province}"),
        (false, true) => commune,
        _ => province,
    }
}

pub async fn chercher_ridet(client: &Client, nom: &str) -> Result<Vec<Candidat>, Erreur> {
    let filtre = format!("search(denomination, \"{}\")", odsql(nom));
    let liste = ridet_records(client, "entreprises-actives-au-ridet", &filtre, 15).await?;
    Ok(liste
        .iter()
        .map(|e| Candidat {
            pays: "nc".into(),
            numero: texte(e, "rid7"),
            denomination: texte(e, "denomination"),
            lieu: lieu_nc(e),
            activite: texte(e, "libelle_naf"),
            actif: true,
        })
        .collect())
}

// ---------- France ----------

/// Libellés des formes juridiques les plus courantes (catégories juridiques de l'Insee).
pub fn forme_juridique(code: &str) -> String {
    let libelle = match code {
        "1000" => "Entrepreneur individuel",
        "5499" => "Société à responsabilité limitée (SARL)",
        "5498" => "SARL unipersonnelle (EURL)",
        "5710" => "Société par actions simplifiée (SAS)",
        "5720" => "Société par actions simplifiée unipersonnelle (SASU)",
        "5599" | "5505" | "5510" | "5515" | "5520" | "5522" | "5525" | "5530" | "5531" | "5532" | "5542" | "5543"
        | "5546" | "5547" | "5548" | "5551" | "5552" | "5553" | "5554" | "5555" | "5558" | "5559" | "5560" | "5585"
        | "5605" | "5610" | "5615" | "5620" | "5622" | "5625" | "5630" | "5631" | "5632" | "5642" | "5643" | "5646"
        | "5647" | "5648" | "5651" | "5652" | "5653" | "5654" | "5655" | "5658" | "5659" | "5660" | "5685" | "5699" => {
            "Société anonyme (SA)"
        }
        "6540" => "Société civile immobilière (SCI)",
        "6599" => "Société civile",
        "9220" => "Association déclarée",
        "9210" => "Association non déclarée",
        "7220" => "Département",
        "7210" => "Commune",
        "7389" => "Établissement public national à caractère administratif",
        "4110" => "Établissement public national à caractère industriel ou commercial",
        _ => "",
    };
    if libelle.is_empty() { format!("Catégorie juridique {code}") } else { libelle.to_string() }
}

fn effectif(code: &str) -> String {
    match code {
        "00" => "0 salarié",
        "01" => "1 ou 2 salariés",
        "02" => "3 à 5 salariés",
        "03" => "6 à 9 salariés",
        "11" => "10 à 19 salariés",
        "12" => "20 à 49 salariés",
        "21" => "50 à 99 salariés",
        "22" => "100 à 199 salariés",
        "31" => "200 à 249 salariés",
        "32" => "250 à 499 salariés",
        "41" => "500 à 999 salariés",
        "42" => "1 000 à 1 999 salariés",
        "51" => "2 000 à 4 999 salariés",
        "52" => "5 000 à 9 999 salariés",
        "53" => "10 000 salariés et plus",
        _ => "",
    }
    .to_string()
}

fn nom_dirigeant(d: &Value) -> Dirigeant {
    let morale = texte(d, "type_dirigeant") == "personne morale";
    let nom = if morale {
        texte(d, "denomination")
    } else {
        let prenoms = texte(d, "prenoms");
        let premier = prenoms.split_whitespace().next().unwrap_or_default();
        format!("{} {}", titre_casse(premier), texte(d, "nom")).trim().to_string()
    };
    Dirigeant { nom, qualite: texte(d, "qualite"), personne_morale: morale }
}

fn titre_casse(s: &str) -> String {
    let mut sortie = String::new();
    let mut debut = true;
    for c in s.chars() {
        if debut {
            sortie.extend(c.to_uppercase());
        } else {
            sortie.extend(c.to_lowercase());
        }
        debut = c == '-' || c == ' ';
    }
    sortie
}

fn fiche_depuis_sirene(r: &Value) -> FicheEntreprise {
    let siege = r.get("siege").cloned().unwrap_or(Value::Null);
    let ei = r.pointer("/complements/est_entrepreneur_individuel").and_then(Value::as_bool).unwrap_or(false);
    let diffusible = texte(r, "statut_diffusion") == "O";
    let lieu = if ei || !diffusible {
        format!("{} {}", texte(&siege, "code_postal"), texte(&siege, "libelle_commune")).trim().to_string()
    } else {
        texte(&siege, "adresse")
    };
    let mut enseignes: Vec<String> = siege
        .get("liste_enseignes")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let commercial = texte(&siege, "nom_commercial");
    if !commercial.is_empty() && !enseignes.contains(&commercial) {
        enseignes.push(commercial);
    }
    let dirigeants = r
        .get("dirigeants")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(nom_dirigeant).filter(|d| !d.nom.is_empty()).collect())
        .unwrap_or_default();
    let etat = match texte(r, "etat_administratif").as_str() {
        "A" => "active",
        "C" => "fermée",
        _ => "inconnue",
    };
    FicheEntreprise {
        pays: "france".into(),
        numero: texte(r, "siren"),
        denomination: texte(r, "nom_complet"),
        sigle: texte(r, "sigle"),
        enseignes,
        forme: forme_juridique(&texte(r, "nature_juridique")),
        date_creation: texte(r, "date_creation"),
        date_fermeture: texte(r, "date_fermeture"),
        etat: etat.into(),
        activite: texte(r, "activite_principale"),
        lieu,
        effectif: effectif(&texte(r, "tranche_effectif_salarie")),
        entrepreneur_individuel: ei,
        etablissements: vec![Etablissement {
            numero: texte(&siege, "siret"),
            libelle: "Siège".into(),
            lieu: String::new(),
            actif: texte(&siege, "etat_administratif") == "A",
            siege: true,
        }],
        dirigeants,
        lu_le: maintenant(),
        ..Default::default()
    }
}

async fn recherche_etat(client: &Client, q: &str, par_page: u32) -> Result<Vec<Value>, Erreur> {
    let adresse = format!("{RECHERCHE}?q={}&per_page={par_page}", encoder(q));
    let v: Value = client.json(SOURCE_SIRENE, &adresse, &[]).await?;
    Ok(v.get("results").and_then(Value::as_array).cloned().unwrap_or_default())
}

pub async fn annonces_bodacc(client: &Client, siren: &str) -> Result<Vec<Annonce>, Erreur> {
    let filtre = format!("registre like \"{}\"", odsql(siren));
    let adresse = format!("{BODACC}?where={}&order_by=dateparution%20desc&limit=20", encoder(&filtre));
    let v: Value = client.json(SOURCE_BODACC, &adresse, &[]).await?;
    let liste = v.get("results").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(liste
        .iter()
        .map(|a| {
            let nature = a
                .get("jugement")
                .and_then(Value::as_str)
                .and_then(|j| serde_json::from_str::<Value>(j).ok())
                .map(|j| texte(&j, "nature"))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| texte(a, "typeavis_lib"));
            Annonce {
                date: texte(a, "dateparution"),
                famille: texte(a, "familleavis_lib"),
                nature,
                tribunal: texte(a, "tribunal"),
                lien: format!(
                    "https://www.bodacc.fr/pages/annonces-commerciales-detail/?q.id=id:{}",
                    encoder(&texte(a, "id"))
                ),
            }
        })
        .collect())
}

pub async fn fiche_france(client: &Client, siren: &str) -> FicheEntreprise {
    let mut source = SourceLue {
        nom: SOURCE_SIRENE.into(),
        lien: format!("https://annuaire-entreprises.data.gouv.fr/entreprise/{siren}"),
        lu_le: maintenant(),
        erreur: String::new(),
    };
    let mut fiche = match recherche_etat(client, siren, 1).await {
        Ok(liste) => match liste.iter().find(|r| texte(r, "siren") == siren) {
            Some(r) => fiche_depuis_sirene(r),
            None => FicheEntreprise {
                pays: "france".into(),
                numero: siren.into(),
                etat: "introuvable".into(),
                lu_le: maintenant(),
                ..Default::default()
            },
        },
        Err(e) => {
            source.erreur = e.to_string();
            FicheEntreprise { pays: "france".into(), numero: siren.into(), lu_le: maintenant(), ..Default::default() }
        }
    };
    fiche.sources.push(source);
    let mut bodacc = SourceLue {
        nom: SOURCE_BODACC.into(),
        lien: format!("https://www.bodacc.fr/pages/annonces-commerciales/?q.registre={siren}"),
        lu_le: maintenant(),
        erreur: String::new(),
    };
    match annonces_bodacc(client, siren).await {
        Ok(a) => fiche.annonces = a,
        Err(e) => bodacc.erreur = e.to_string(),
    }
    fiche.sources.push(bodacc);
    fiche.constats = constats_entreprise(&fiche);
    fiche
}

pub async fn chercher_france(client: &Client, nom: &str) -> Result<Vec<Candidat>, Erreur> {
    let liste = recherche_etat(client, nom, 15).await?;
    Ok(liste
        .iter()
        .map(|r| {
            let f = fiche_depuis_sirene(r);
            Candidat {
                pays: "france".into(),
                numero: f.numero,
                denomination: f.denomination,
                lieu: if f.entrepreneur_individuel {
                    f.lieu
                } else {
                    f.lieu.rsplit_once(' ').map(|(_, v)| v.to_string()).unwrap_or(f.lieu.clone())
                },
                activite: f.activite,
                actif: f.etat == "active",
            }
        })
        .collect())
}

/// Constats d'une fiche entreprise.
pub fn constats_entreprise(f: &FicheEntreprise) -> Vec<Constat> {
    let source = f.sources.first().map(|s| s.nom.clone()).unwrap_or_default();
    let mut c = Vec::new();
    match f.etat.as_str() {
        "fermée" => c.push(Constat::nouveau(
            Niveau::ATraiter,
            if f.date_fermeture.is_empty() {
                "Entreprise fermée".to_string()
            } else {
                format!("Entreprise fermée depuis le {}", date_fr(&f.date_fermeture))
            },
            "L’état administratif au répertoire est « cessée ». Un contrat ou un paiement à son nom est suspect.",
            &source,
        )),
        "absente des entreprises actives" => c.push(Constat::nouveau(
            Niveau::ATraiter,
            "Absente des entreprises actives du RIDET",
            "Ce numéro ne figure pas dans la liste des entreprises actives publiée par l’ISEE : radiée, en sommeil, ou numéro erroné.",
            &source,
        )),
        "introuvable" => c.push(Constat::nouveau(
            Niveau::ATraiter,
            "Numéro introuvable",
            "Aucune entreprise ne porte ce numéro au répertoire.",
            &source,
        )),
        "active" => c.push(Constat::nouveau(
            Niveau::EnOrdre,
            "Entreprise active",
            "Elle figure parmi les entreprises actives du répertoire.",
            &source,
        )),
        _ => {}
    }
    if let Some(j) = jours_depuis(&f.date_creation)
        && (0..183).contains(&j)
    {
        c.push(Constat::nouveau(
            Niveau::ASurveiller,
            format!("Créée il y a {j} jours"),
            "Une entreprise de moins de 6 mois n’a pas encore d’historique : demandez des références.",
            &source,
        ));
    }
    let procedures: Vec<&Annonce> = f
        .annonces
        .iter()
        .filter(|a| a.famille.to_lowercase().contains("procédure") || a.famille.to_lowercase().contains("collective"))
        .collect();
    if let Some(p) = procedures.first() {
        let recente = jours_depuis(&p.date).is_some_and(|j| j < 3 * 365);
        c.push(Constat::nouveau(
            if recente { Niveau::ATraiter } else { Niveau::ASurveiller },
            format!("Procédure collective publiée le {}", date_fr(&p.date)),
            format!("{} : {}. Vérifiez où en est la procédure avant de payer d’avance.", p.famille, p.nature),
            SOURCE_BODACC,
        ));
    }
    trier(&mut c);
    c
}

/// `2026-12-15` → `15/12/2026`.
pub fn date_fr(iso: &str) -> String {
    let p: Vec<&str> = iso.get(..10).unwrap_or(iso).split('-').collect();
    if p.len() == 3 { format!("{}/{}/{}", p[2], p[1], p[0]) } else { iso.to_string() }
}

/// Fiche selon la saisie reconnue (RIDET, SIREN, SIRET).
pub async fn fiche(client: &Client, requete: &Requete) -> Result<FicheEntreprise, Erreur> {
    match requete {
        Requete::Ridet { entreprise, .. } => Ok(fiche_ridet(client, entreprise).await),
        Requete::Siren(s) => {
            if !siren_valide(s) {
                return Err(Erreur::Entree("ce SIREN a une clé de contrôle fausse".into()));
            }
            Ok(fiche_france(client, s).await)
        }
        Requete::Siret(s) => {
            if !siret_valide(s) {
                return Err(Erreur::Entree("ce SIRET a une clé de contrôle fausse".into()));
            }
            Ok(fiche_france(client, &s[..9]).await)
        }
        _ => Err(Erreur::Entree("ce n’est pas un numéro d’entreprise".into())),
    }
}

/// Recherche par nom, en Nouvelle-Calédonie et en France ; une source en panne n'arrête pas l'autre.
pub async fn chercher(client: &Client, nom: &str) -> (Vec<Candidat>, Vec<String>) {
    let (nc, fr) = tokio::join!(chercher_ridet(client, nom), chercher_france(client, nom));
    let mut candidats = Vec::new();
    let mut erreurs = Vec::new();
    match nc {
        Ok(l) => candidats.extend(l),
        Err(e) => erreurs.push(format!("{SOURCE_RIDET} : {e}")),
    }
    match fr {
        Ok(l) => candidats.extend(l),
        Err(e) => erreurs.push(format!("{SOURCE_SIRENE} : {e}")),
    }
    (candidats, erreurs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sirene_sans_date_de_naissance_ni_adresse_d_ei() {
        let r: Value = serde_json::json!({
            "siren": "123456789", "nom_complet": "JEAN DUPONT", "etat_administratif": "A",
            "statut_diffusion": "O", "nature_juridique": "1000", "date_creation": "2010-01-01",
            "siege": {"adresse": "12 RUE DES LILAS 75011 PARIS", "code_postal": "75011", "libelle_commune": "PARIS", "siret": "12345678900011", "etat_administratif": "A"},
            "complements": {"est_entrepreneur_individuel": true},
            "dirigeants": [{"nom": "DUPONT", "prenoms": "JEAN PIERRE", "annee_de_naissance": "1970", "date_de_naissance": "1970-01", "qualite": "", "type_dirigeant": "personne physique"}]
        });
        let f = fiche_depuis_sirene(&r);
        assert_eq!(f.lieu, "75011 PARIS");
        assert_eq!(f.dirigeants[0].nom, "Jean DUPONT");
        let json = serde_json::to_string(&f).unwrap();
        assert!(!json.contains("1970"));
        assert!(!json.contains("LILAS"));
    }

    #[test]
    fn constats_fermee_et_procedure() {
        let f = FicheEntreprise {
            etat: "fermée".into(),
            date_fermeture: "2021-01-16".into(),
            annonces: vec![Annonce {
                date: "2020-02-01".into(),
                famille: "Procédures collectives".into(),
                nature: "Jugement d’ouverture".into(),
                tribunal: String::new(),
                lien: String::new(),
            }],
            ..Default::default()
        };
        let c = constats_entreprise(&f);
        assert_eq!(c[0].niveau, Niveau::ATraiter);
        assert!(c[0].titre.contains("16/01/2021"));
        assert!(c.iter().any(|x| x.titre.contains("Procédure")));
    }
}
