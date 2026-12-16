//! Vérification hebdomadaire (spec 014, ADR 0007), désactivée par défaut : une tâche planifiée du
//! compte de l'utilisateur, sans droits, lance `reflet-app.exe --veille`. Aucun processus ne reste
//! en mémoire entre deux vérifications.

use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::time::Duration;

use reflet_core::memoire::Resume;

/// Nom de la tâche (aussi dans `windows/hooks.nsh`, pour la désinstallation).
pub const TACHE: &str = "Reflet - veille hebdomadaire";
pub const ARGUMENT: &str = "--veille";
/// Identifiant que l'installateur donne au raccourci du menu Démarrer.
const APPLICATION: &str = "io.github.gharel.reflet";

fn echapper(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Chaque lundi à midi, ou dès que possible si l'ordinateur était éteint ; 20 minutes au plus.
fn definition(exe: &Path) -> String {
    let exe = echapper(&exe.display().to_string());
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Reflet : vérifie une fois par semaine les fuites et les pages qui montrent vos données. Se désactive dans les Réglages de Reflet.</Description>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger>
      <StartBoundary>2026-01-05T12:00:00</StartBoundary>
      <Enabled>true</Enabled>
      <ScheduleByWeek>
        <DaysOfWeek><Monday /></DaysOfWeek>
        <WeeksInterval>1</WeeksInterval>
      </ScheduleByWeek>
    </CalendarTrigger>
  </Triggers>
  <Principals>
    <Principal id="Utilisateur">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>true</RunOnlyIfNetworkAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <ExecutionTimeLimit>PT20M</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Utilisateur">
    <Exec>
      <Command>{exe}</Command>
      <Arguments>{ARGUMENT}</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

fn schtasks(arguments: &[&str]) -> io::Result<Output> {
    windows("schtasks.exe", arguments)
}

/// Nom affiché par les notifications : la version portable n'a pas de raccourci qui le donne.
const NOM_NOTIFICATIONS: &str = r"HKCU\Software\Classes\AppUserModelId\io.github.gharel.reflet";

pub(crate) fn windows(programme: &str, arguments: &[&str]) -> io::Result<Output> {
    use std::os::windows::process::CommandExt;
    const SANS_FENETRE: u32 = 0x0800_0000;
    Command::new(programme).args(arguments).creation_flags(SANS_FENETRE).output()
}

fn conclure(o: &Output) -> io::Result<()> {
    if o.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "Windows a refusé la tâche planifiée : {}",
        String::from_utf8_lossy(&o.stderr).trim()
    )))
}

pub fn creer(exe: &Path) -> io::Result<()> {
    let fichier = std::env::temp_dir().join(format!("reflet-veille-{}.xml", std::process::id()));
    // Le Planificateur lit le XML en UTF-16, avec sa marque d'ordre des octets.
    let mut octets = vec![0xFF, 0xFE];
    octets.extend(definition(exe).encode_utf16().flat_map(u16::to_le_bytes));
    std::fs::write(&fichier, octets)?;
    let r = schtasks(&["/Create", "/F", "/TN", TACHE, "/XML", &fichier.display().to_string()]);
    let _ = std::fs::remove_file(&fichier);
    conclure(&r?)?;
    // Sans ce nom, la notification s'affiche quand même : un échec ne compte pas.
    let _ = windows("reg.exe", &["add", NOM_NOTIFICATIONS, "/v", "DisplayName", "/d", "Reflet", "/f"]);
    Ok(())
}

/// Retire la tâche ; ne fait rien si elle n'existe pas.
pub fn supprimer() -> io::Result<()> {
    let _ = windows("reg.exe", &["delete", NOM_NOTIFICATIONS, "/f"]);
    if !schtasks(&["/Query", "/TN", TACHE])?.status.success() {
        return Ok(());
    }
    conclure(&schtasks(&["/Delete", "/F", "/TN", TACHE])?)
}

/// Texte de la notification, sans donnée personnelle ; `None` s'il n'y a rien de nouveau.
pub fn message(r: &Resume) -> Option<String> {
    let compte = |n: usize, un: &str, plusieurs: &str| match n {
        0 => None,
        1 => Some(format!("1 {un}")),
        _ => Some(format!("{n} {plusieurs}")),
    };
    let v: Vec<String> = [
        compte(r.nouvelles_fuites, "nouvelle fuite", "nouvelles fuites"),
        compte(r.nouvelles_pages, "nouvelle page avec vos coordonnées", "nouvelles pages avec vos coordonnées"),
        compte(r.nouveaux_comptes, "nouveau compte à votre pseudo", "nouveaux comptes à vos pseudos"),
        compte(r.nouveaux_registres, "nouvelle entrée dans un registre", "nouvelles entrées dans les registres"),
        compte(r.demandes_disparues, "page retirée", "pages retirées"),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!v.is_empty()).then(|| format!("{}.", v.join(", ")))
}

/// Montre la notification et attend une minute au plus ; vrai si elle a été cliquée.
pub fn notifier(texte: &str) -> bool {
    use tauri_winrt_notification::Toast;
    let (dire, entendre) = std::sync::mpsc::channel();
    let montrer = |id: &str| {
        let dire = dire.clone();
        Toast::new(id)
            .title("Reflet")
            .text1(texte)
            .sound(None)
            .on_activated(move |_| {
                let _ = dire.send(());
                Ok(())
            })
            .show()
    };
    // Version portable : Windows ne connaît pas l'application, la notification passe par PowerShell.
    if montrer(APPLICATION).is_err() && montrer(Toast::POWERSHELL_APP_ID).is_err() {
        return false;
    }
    entendre.recv_timeout(Duration::from_secs(60)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tache_sans_droits() {
        let x = definition(Path::new(r"C:\R&D\reflet-app.exe"));
        assert!(
            x.contains(r"<Command>C:\R&amp;D\reflet-app.exe</Command>")
                && x.contains("<Arguments>--veille</Arguments>")
        );
        assert!(x.contains("LeastPrivilege") && !x.contains("HighestAvailable") && !x.contains("<UserId>"));
    }

    #[test]
    fn notification_seulement_si_nouveau() {
        assert_eq!(message(&Resume::default()), None);
        let r = Resume { nouvelles_fuites: 1, nouvelles_pages: 2, ..Default::default() };
        assert_eq!(message(&r).unwrap(), "1 nouvelle fuite, 2 nouvelles pages avec vos coordonnées.");
    }
}
