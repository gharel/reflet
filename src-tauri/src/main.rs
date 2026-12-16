#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    if let Some(origine) = std::env::args().nth(1).filter(|a| a.starts_with(reflet_app::ORIGINE_EXTENSION)) {
        // Relais de l'extension compagnon (spec 018), lancé par le navigateur.
        reflet_app::relayer(&origine);
    // Vérification hebdomadaire (spec 014), lancée par la tâche planifiée de l'utilisateur.
    } else if std::env::args().any(|a| a == reflet_app::ARGUMENT_VEILLE) {
        reflet_app::veiller();
    } else {
        reflet_app::lancer();
    }
}
