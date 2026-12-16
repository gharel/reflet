//! Extension compagnon (spec 018, ADR 0008), désactivée par défaut. Le navigateur lance
//! `reflet-app.exe chrome-extension://…/`, un relais sans fenêtre ni donnée : il passe les messages
//! de l'extension au Reflet ouvert, par un canal nommé local. Aucun port, aucun serveur.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions};

use reflet_core::stockage;
use reflet_core::suivi::Arret;
use reflet_core::veille::Lien;

/// Identifiant fixé par la clé publique du manifeste.
const EXTENSION: &str = "kghdgeafomagknfkifgkncfiaagojnjh";
pub const ORIGINE: &str = "chrome-extension://";
const HOTE: &str = "io.github.gharel.reflet";
/// Brave lit la clé de Chrome (vérifié). Aussi dans `windows/hooks.nsh`, pour la désinstallation.
const REGISTRE: [&str; 2] = [
    r"HKCU\Software\Google\Chrome\NativeMessagingHosts\io.github.gharel.reflet",
    r"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\io.github.gharel.reflet",
];
const VERSION: &str = env!("CARGO_PKG_VERSION");
const FICHIERS: [(&str, &[u8]); 5] = [
    ("fond.js", include_bytes!("../../extension/fond.js")),
    ("lire.js", include_bytes!("../../extension/lire.js")),
    ("moteurs.js", include_bytes!("../../extension/moteurs.js")),
    ("icone-32.png", include_bytes!("../../extension/icone-32.png")),
    ("icone-128.png", include_bytes!("../../extension/icone-128.png")),
];
const MANIFESTE: &str = include_str!("../../extension/manifest.json");

/// Moteurs proposés : clé de l'extension, nom affiché.
pub const MOTEURS: [(&str, &str); 6] = [
    ("google", "Google"),
    ("bing", "Bing"),
    ("duckduckgo", "DuckDuckGo"),
    ("brave", "Brave Search"),
    ("qwant", "Qwant"),
    ("ecosia", "Ecosia"),
];

fn nom(moteur: &str) -> &str {
    MOTEURS.iter().find(|(m, _)| *m == moteur).map_or(moteur, |(_, n)| n)
}

pub fn dossier() -> PathBuf {
    stockage::dossier_donnees().join("extension")
}

fn fichier_hote() -> PathBuf {
    stockage::dossier_donnees().join("navigateur.json")
}

/// Écrit l'extension et la déclare aux navigateurs. Refait à chaque ouverture : la version suit.
pub fn installer(exe: &Path) -> io::Result<()> {
    let d = dossier();
    std::fs::create_dir_all(&d)?;
    for (n, octets) in FICHIERS {
        std::fs::write(d.join(n), octets)?;
    }
    std::fs::write(d.join("manifest.json"), MANIFESTE.replace("\"0.0.0\"", &format!("\"{VERSION}\"")))?;
    let hote = serde_json::json!({
        "name": HOTE,
        "description": "Reflet",
        "path": exe.display().to_string(),
        "type": "stdio",
        "allowed_origins": [format!("{ORIGINE}{EXTENSION}/")],
    });
    std::fs::write(fichier_hote(), hote.to_string())?;
    let chemin = fichier_hote().display().to_string();
    for cle in REGISTRE {
        let o = crate::hebdo::windows("reg.exe", &["add", cle, "/ve", "/d", &chemin, "/f"])?;
        if !o.status.success() {
            return Err(io::Error::other("Windows a refusé de déclarer l’extension"));
        }
    }
    Ok(())
}

/// Retire la déclaration et les fichiers ; ne fait rien s'ils n'existent pas.
pub fn retirer() -> io::Result<()> {
    for cle in REGISTRE {
        let _ = crate::hebdo::windows("reg.exe", &["delete", cle, "/f"]);
    }
    for r in [std::fs::remove_dir_all(dossier()), std::fs::remove_file(fichier_hote())] {
        match r {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

fn canal() -> String {
    let qui = std::env::var("USERNAME").unwrap_or_default();
    let qui: String = qui.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    format!(r"\\.\pipe\reflet-compagnon-{qui}")
}

// ---------- Relais lancé par le navigateur ----------

/// Un message du navigateur : sa longueur sur quatre octets, puis le JSON.
fn lire_message(entree: &mut impl Read) -> io::Result<String> {
    const MAX: usize = 4 * 1024 * 1024;
    let mut n = [0u8; 4];
    entree.read_exact(&mut n)?;
    let n = u32::from_le_bytes(n) as usize;
    if n > MAX {
        return Err(io::Error::other("message trop long"));
    }
    let mut v = vec![0; n];
    entree.read_exact(&mut v)?;
    String::from_utf8(v).map_err(io::Error::other)
}

fn ecrire_message(sortie: &mut impl Write, json: &str) -> io::Result<()> {
    let n = u32::try_from(json.len()).map_err(io::Error::other)?;
    sortie.write_all(&n.to_le_bytes())?;
    sortie.write_all(json.as_bytes())?;
    sortie.flush()
}

/// `reflet-app.exe chrome-extension://…/` : relie l'extension au Reflet ouvert, jusqu'à la
/// fermeture du navigateur.
pub fn relayer(origine: &str) {
    if origine.trim_end_matches('/') != format!("{ORIGINE}{EXTENSION}") {
        return;
    }
    let Ok(moteur) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
    let (dire, mut entendre) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        let mut entree = io::stdin().lock();
        while let Ok(m) = lire_message(&mut entree) {
            if dire.send(m).is_err() {
                break;
            }
        }
        // Navigateur fermé ou extension retirée.
        std::process::exit(0);
    });
    moteur.block_on(async {
        // Reflet désactive l'extension en retirant ce fichier : le relais s'arrête.
        while fichier_hote().exists() {
            let Ok(c) = ClientOptions::new().open(canal()) else {
                tokio::time::sleep(Duration::from_secs(1)).await;
                continue;
            };
            while entendre.try_recv().is_ok() {}
            let (lit, mut ecrit) = tokio::io::split(c);
            let mut lignes = BufReader::new(lit).lines();
            if ecrire_message(&mut io::stdout().lock(), r#"{"type":"bonjour"}"#).is_err() {
                return;
            }
            loop {
                tokio::select! {
                    l = lignes.next_line() => match l {
                        Ok(Some(l)) => {
                            if ecrire_message(&mut io::stdout().lock(), &l).is_err() {
                                return;
                            }
                        }
                        _ => break,
                    },
                    m = entendre.recv() => {
                        let Some(m) = m else { return };
                        // Un message par ligne.
                        if ecrit.write_all(format!("{}\n", m.replace('\n', " ")).as_bytes()).await.is_err() {
                            break;
                        }
                    }
                }
            }
            // Reflet fermé : des recherches en cours ne serviraient à personne.
            if ecrire_message(&mut io::stdout().lock(), r#"{"type":"arreter"}"#).is_err() {
                return;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

// ---------- Côté Reflet ----------

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Ordre {
    Recharger,
    Arreter,
    Chercher { moteurs: Vec<String>, questions: Vec<Question> },
}
#[derive(Serialize)]
struct Question {
    q: String,
    pages: usize,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Retour {
    Pret {
        version: String,
    },
    Etape {
        moteur: String,
        fait: usize,
        total: usize,
    },
    Liens {
        liens: Vec<Lien>,
    },
    Controle {
        moteur: String,
    },
    Repris {
        moteur: String,
    },
    Abandon {
        moteur: String,
    },
    Plafond {
        moteur: String,
    },
    Vide {
        moteur: String,
    },
    Fermee,
    Fin,
    #[serde(other)]
    Autre,
}

/// Ce que l'interface doit montrer pendant les recherches.
pub enum Nouvelle {
    Avance(usize, usize),
    /// Moteurs qui attendent que l'utilisateur passe leur contrôle.
    Controle(Vec<String>),
}

#[derive(Debug, Default)]
pub struct Recolte {
    pub liens: Vec<Lien>,
    pub avertissements: Vec<String>,
}

struct Liaison {
    lignes: tokio::io::Lines<BufReader<tokio::io::ReadHalf<NamedPipeServer>>>,
    ecrit: tokio::io::WriteHalf<NamedPipeServer>,
}

impl Liaison {
    async fn dire(&mut self, o: &Ordre) -> io::Result<()> {
        let l = serde_json::to_string(o).map_err(io::Error::other)?;
        self.ecrit.write_all(format!("{l}\n").as_bytes()).await?;
        self.ecrit.flush().await
    }
    async fn entendre(&mut self) -> Option<Retour> {
        let l = self.lignes.next_line().await.ok()??;
        Some(serde_json::from_str(&l).unwrap_or(Retour::Autre))
    }
}

/// Attend que l'extension réponde. Les recherches ne partent qu'ensuite : un programme qui ne fait
/// qu'écouter n'apprend rien.
async fn joindre(canal: &str, delai: Duration) -> Option<Liaison> {
    tokio::time::timeout(delai, async {
        let mut recharge = false;
        loop {
            let mut o = ServerOptions::new();
            let Ok(s) = o.first_pipe_instance(true).reject_remote_clients(true).create(canal) else {
                tokio::time::sleep(Duration::from_millis(300)).await;
                continue;
            };
            if s.connect().await.is_err() {
                continue;
            }
            let (lit, ecrit) = tokio::io::split(s);
            let mut l = Liaison { lignes: BufReader::new(lit).lines(), ecrit };
            match tokio::time::timeout(Duration::from_secs(3), l.entendre()).await {
                // L'extension d'avant la mise à jour relit ses fichiers, une fois.
                Ok(Some(Retour::Pret { version })) if version != VERSION && !recharge => {
                    recharge = true;
                    let _ = l.dire(&Ordre::Recharger).await;
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
                Ok(Some(Retour::Pret { .. })) => return l,
                _ => {}
            }
        }
    })
    .await
    .ok()
}

const PATIENCE: Duration = Duration::from_secs(12);

/// L'extension répond-elle ?
pub async fn tester() -> bool {
    joindre(&canal(), PATIENCE).await.is_some()
}

pub async fn chercher(
    moteurs: &[String],
    questions: Vec<(String, usize)>,
    arret: &Arret,
    dire: impl Fn(Nouvelle),
) -> Recolte {
    chercher_par(&canal(), moteurs, questions, arret, dire).await
}

async fn chercher_par(
    canal: &str,
    moteurs: &[String],
    questions: Vec<(String, usize)>,
    arret: &Arret,
    dire: impl Fn(Nouvelle),
) -> Recolte {
    let mut r = Recolte::default();
    let joint = tokio::select! {
        l = joindre(canal, PATIENCE) => l,
        () = arret.attendre() => return r,
    };
    let Some(mut l) = joint else {
        r.avertissements.push(
            "Navigateur : l’extension ne répond pas. Ouvrez votre navigateur, ou testez-la dans les Réglages.".into(),
        );
        return r;
    };
    let questions = questions.into_iter().map(|(q, pages)| Question { q, pages }).collect();
    if l.dire(&Ordre::Chercher { moteurs: moteurs.to_vec(), questions }).await.is_err() {
        r.avertissements.push("Navigateur : liaison perdue avant les recherches.".into());
        return r;
    }
    let mut avance: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut controles: Vec<String> = Vec::new();
    loop {
        let retour = tokio::select! {
            biased;
            () = arret.attendre() => {
                let _ = l.dire(&Ordre::Arreter).await;
                // Le temps que l'ordre parte avant de fermer le canal.
                tokio::time::sleep(Duration::from_millis(500)).await;
                break;
            }
            // Un contrôle laisse trois minutes à l'utilisateur.
            x = tokio::time::timeout(Duration::from_secs(300), l.entendre()) => x.ok().flatten(),
        };
        let Some(retour) = retour else {
            r.avertissements.push("Navigateur fermé pendant les recherches : résultats partiels.".into());
            break;
        };
        match retour {
            Retour::Etape { moteur, fait, total } => {
                avance.insert(moteur, (fait, total));
                let somme = avance.values().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
                dire(Nouvelle::Avance(somme.0, somme.1));
            }
            Retour::Liens { liens } => r.liens.extend(liens),
            Retour::Controle { moteur } => {
                controles.push(nom(&moteur).to_string());
                dire(Nouvelle::Controle(controles.clone()));
            }
            Retour::Repris { moteur } => {
                controles.retain(|m| m != nom(&moteur));
                dire(Nouvelle::Controle(controles.clone()));
            }
            Retour::Abandon { moteur } => {
                controles.retain(|m| m != nom(&moteur));
                dire(Nouvelle::Controle(controles.clone()));
                r.avertissements.push(format!("{} demande un contrôle : ses recherches sont arrêtées.", nom(&moteur)));
            }
            Retour::Plafond { moteur } => r
                .avertissements
                .push(format!("{} : 60 recherches faites aujourd’hui, la suite attend demain.", nom(&moteur))),
            Retour::Vide { moteur } => {
                r.avertissements.push(format!("{} n’a rendu aucun lien lisible.", nom(&moteur)));
            }
            Retour::Fermee => {
                r.avertissements.push("Fenêtre de recherche fermée : résultats partiels.".into());
            }
            Retour::Fin => break,
            Retour::Pret { .. } | Retour::Autre => {}
        }
    }
    r.avertissements.dedup();
    r
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn messages_du_navigateur() {
        let mut v = Vec::new();
        ecrire_message(&mut v, r#"{"type":"fin"}"#).unwrap();
        assert_eq!(v[..4], [14, 0, 0, 0]);
        assert_eq!(lire_message(&mut v.as_slice()).unwrap(), r#"{"type":"fin"}"#);
        assert!(lire_message(&mut [255u8, 255, 255, 255].as_slice()).is_err());
    }

    #[test]
    fn manifeste_sobre() {
        let m: serde_json::Value = serde_json::from_str(MANIFESTE).unwrap();
        assert_eq!(m["version"], "0.0.0");
        let droits: Vec<&str> = m["permissions"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
        assert_eq!(droits, ["nativeMessaging", "scripting", "alarms", "storage"]);
        assert!(m["host_permissions"].as_array().unwrap().iter().all(|h| !h.as_str().unwrap().contains("*://")));
    }

    #[tokio::test]
    async fn recherches_par_le_canal() {
        let canal = format!(r"\\.\pipe\reflet-test-{}", std::process::id());
        let faux = canal.clone();
        let extension = tokio::spawn(async move {
            let c = loop {
                if let Ok(c) = ClientOptions::new().open(&faux) {
                    break c;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            let (lit, mut ecrit) = tokio::io::split(c);
            ecrit.write_all(format!("{{\"type\":\"pret\",\"version\":\"{VERSION}\"}}\n").as_bytes()).await.unwrap();
            let demande = BufReader::new(lit).lines().next_line().await.unwrap().unwrap();
            for l in [
                r#"{"type":"etape","moteur":"google","fait":1,"total":2}"#,
                r#"{"type":"liens","moteur":"google","liens":[{"url":"https://x.example/a.pdf","titre":"A","extrait":"b"}]}"#,
                r#"{"type":"controle","moteur":"bing"}"#,
                r#"{"type":"inconnu"}"#,
                r#"{"type":"abandon","moteur":"bing"}"#,
                r#"{"type":"fin"}"#,
            ] {
                ecrit.write_all(format!("{l}\n").as_bytes()).await.unwrap();
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
            demande
        });
        let moteurs = ["google".to_string(), "bing".to_string()];
        let r = chercher_par(&canal, &moteurs, vec![("\"x\"".into(), 2)], &Arret::default(), |_| {}).await;
        assert_eq!(r.liens.len(), 1);
        assert_eq!(r.avertissements, ["Bing demande un contrôle : ses recherches sont arrêtées."]);
        let d: serde_json::Value = serde_json::from_str(&extension.await.unwrap()).unwrap();
        assert_eq!((d["type"].as_str(), d["questions"][0]["pages"].as_u64()), (Some("chercher"), Some(2)));
    }
}
