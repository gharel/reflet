#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    // Vérification hebdomadaire (spec 014), lancée par la tâche planifiée de l'utilisateur.
    if std::env::args().any(|a| a == reflet_app::ARGUMENT_VEILLE) {
        reflet_app::veiller();
    } else {
        reflet_app::lancer();
    }
}
