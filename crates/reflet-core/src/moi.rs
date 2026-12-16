//! Volet Moi (spec 002) : un seul profil, le vôtre (ses fuites : `fuites.rs`) ;
//! mot de passe vérifié par k-anonymat (seuls 5 caractères de l'empreinte SHA-1 partent).

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::Erreur;
use crate::reseau::Client;

pub const SOURCE_MDP: &str = "Pwned Passwords";
pub const MAX_COURRIELS: usize = 5;
pub const MAX_PSEUDOS: usize = 5;
pub const MAX_GRAPHIES: usize = 2;

/// Services proposés dans le profil ; filtrent les fiches d'hygiène.
pub const SERVICES: &[(&str, &str)] = &[
    ("messagerie", "Messagerie (Gmail, Outlook, Lagoon…)"),
    ("google", "Google"),
    ("microsoft", "Microsoft"),
    ("apple", "Apple"),
    ("facebook", "Facebook"),
    ("instagram", "Instagram"),
    ("whatsapp", "WhatsApp"),
    ("linkedin", "LinkedIn"),
    ("x", "X (Twitter)"),
    ("tiktok", "TikTok"),
    ("snapchat", "Snapchat"),
    ("banque", "Banque en ligne"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Profil {
    pub prenom: String,
    pub nom: String,
    pub commune: String,
    pub courriels: Vec<String>,
    pub pseudos: Vec<String>,
    pub services: Vec<String>,
    /// « nc » ou « metropole ».
    pub territoire: String,
    /// Données à surveiller (spec 010) : autres graphies du nom, numéros, date de naissance et
    /// adresse postale. Les deux dernières n'entrent dans aucune requête ni recherche.
    pub graphies: Vec<String>,
    pub telephones: Vec<crate::telephones::Telephone>,
    pub naissance: String,
    pub adresse_postale: String,
}

impl Profil {
    /// Nettoie et vérifie le profil ; refuse au-delà des plafonds.
    pub fn valider(mut self) -> Result<Self, Erreur> {
        let propre = |l: Vec<String>| -> Vec<String> {
            let mut v: Vec<String> = l.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            v.dedup();
            v
        };
        self.courriels = propre(self.courriels).into_iter().map(|s| s.to_ascii_lowercase()).collect();
        self.pseudos = propre(self.pseudos);
        if self.courriels.len() > MAX_COURRIELS {
            return Err(Erreur::Refus(format!("{MAX_COURRIELS} adresses au plus dans le profil")));
        }
        if self.pseudos.len() > MAX_PSEUDOS {
            return Err(Erreur::Refus(format!("{MAX_PSEUDOS} pseudos au plus dans le profil")));
        }
        for c in &self.courriels {
            let ok = c.split_once('@').is_some_and(|(l, d)| !l.is_empty() && d.contains('.') && !c.contains(' '));
            if !ok {
                return Err(Erreur::Entree(format!("adresse de courriel invalide : {c}")));
            }
        }
        self.services.retain(|s| SERVICES.iter().any(|(id, _)| id == s));
        if self.territoire != "metropole" {
            self.territoire = "nc".into();
        }
        self.graphies = propre(self.graphies);
        if self.graphies.len() > MAX_GRAPHIES {
            return Err(Erreur::Refus(format!("{MAX_GRAPHIES} autres graphies du nom au plus")));
        }
        self.telephones = crate::telephones::valider(std::mem::take(&mut self.telephones), &self.territoire)?;
        self.naissance = self.naissance.trim().to_string();
        if !self.naissance.is_empty() && chrono::NaiveDate::parse_from_str(&self.naissance, "%Y-%m-%d").is_err() {
            return Err(Erreur::Entree("date de naissance invalide".into()));
        }
        self.adresse_postale = self.adresse_postale.trim().to_string();
        self.prenom = self.prenom.trim().to_string();
        self.nom = self.nom.trim().to_string();
        self.commune = self.commune.trim().to_string();
        Ok(self)
    }
}

/// Empreinte SHA-1 en majuscules, coupée en préfixe (5) et suffixe.
pub fn empreinte(mot_de_passe: &str) -> (String, String) {
    let h = hex::encode_upper(Sha1::digest(mot_de_passe.as_bytes()));
    (h[..5].to_string(), h[5..].to_string())
}

/// Nombre d'apparitions du suffixe dans une réponse de l'API par plage.
pub fn compter(reponse: &str, suffixe: &str) -> u64 {
    reponse
        .lines()
        .filter_map(|l| l.trim().split_once(':'))
        .find(|(s, _)| s.eq_ignore_ascii_case(suffixe))
        .and_then(|(_, n)| n.trim().parse().ok())
        .unwrap_or(0)
}

pub async fn mot_de_passe(client: &Client, mot_de_passe: &str) -> Result<u64, Erreur> {
    if mot_de_passe.is_empty() {
        return Err(Erreur::Entree("mot de passe vide".into()));
    }
    let (prefixe, suffixe) = empreinte(mot_de_passe);
    let r = client
        .get(
            SOURCE_MDP,
            &format!("https://api.pwnedpasswords.com/range/{prefixe}"),
            &[("Add-Padding", "true")],
            &Default::default(),
        )
        .await?;
    if r.statut != 200 {
        return Err(Erreur::Statut { origine: SOURCE_MDP.into(), statut: r.statut });
    }
    Ok(compter(&r.corps, &suffixe))
}

/// Une adresse ne se vérifie qu'une fois par 24 h (spec 002).
pub fn peut_verifier(derniere: Option<&str>) -> bool {
    let Some(d) = derniere else { return true };
    chrono::NaiveDateTime::parse_from_str(d, "%Y-%m-%dT%H:%M:%S")
        .map(|t| chrono::Local::now().naive_local() - t >= chrono::Duration::hours(24))
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k_anonymat() {
        let (p, s) = empreinte("password");
        assert_eq!(p, "5BAA6");
        assert_eq!(s.len(), 35);
        let rep = "1E4C9B93F3F0682250B6CF8331B7EE68FD8:3861493\r\n0018A45C4D1DEF81644B54AB7F969B88D65:0\r\n";
        assert_eq!(compter(rep, &s), 3_861_493);
    }

    #[test]
    fn profil_plafonne() {
        let p = Profil { courriels: (0..6).map(|i| format!("a{i}@x.nc")).collect(), ..Default::default() };
        assert!(p.valider().is_err());
        let p = Profil {
            courriels: vec![" A@X.NC ".into()],
            services: vec!["google".into(), "pirate".into()],
            ..Default::default()
        };
        let p = p.valider().unwrap();
        assert_eq!(p.courriels, vec!["a@x.nc"]);
        assert_eq!(p.services, vec!["google"]);
        assert_eq!(p.territoire, "nc");
    }

    #[test]
    fn donnees_a_surveiller() {
        let p = Profil { graphies: vec!["A".into(), "B".into(), "C".into()], ..Default::default() };
        assert!(p.valider().is_err());
        let p = Profil { naissance: "02/04/1990".into(), ..Default::default() };
        assert!(p.valider().is_err());
        let p = Profil {
            naissance: "1990-04-02".into(),
            telephones: vec![crate::telephones::Telephone { numero: "12 34 56".into(), nature: "errone".into() }],
            ..Default::default()
        };
        let p = p.valider().unwrap();
        assert_eq!(p.telephones[0].numero, "+687123456");
        assert_eq!(p.telephones[0].nature, "errone");
    }

    #[test]
    fn une_fois_par_jour() {
        assert!(peut_verifier(None));
        assert!(!peut_verifier(Some(&crate::maintenant())));
        assert!(peut_verifier(Some("2020-01-01T00:00:00")));
    }
}
