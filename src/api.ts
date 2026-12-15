// Accès au cœur par les commandes Tauri. En mode essai, Vite remplace ce module par api-simulee.ts.
import { invoke } from "@tauri-apps/api/core";
import type * as T from "./types";

export const api = {
  etatInitial: () => invoke<T.EtatInitial>("etat_initial"),
  terminerPremierLancement: () => invoke<void>("terminer_premier_lancement"),
  profilEnregistrer: (profil: T.Profil) => invoke<T.Profil>("profil_enregistrer", { profil }),
  fuitesVerifier: () => invoke<T.ResultatVerification[]>("fuites_verifier"),
  fuitesListe: () => invoke<T.EtatFuites>("fuites_liste"),
  fuiteMarquer: (courriel: string, nom: string, etat: string) => invoke<void>("fuite_marquer", { courriel, nom, etat }),
  motDePasseVerifier: (motDePasse: string) => invoke<number>("mot_de_passe_verifier", { motDePasse }),
  hygieneLire: () => invoke<T.HygieneVue>("hygiene_lire"),
  hygieneMarquer: (id: string, etat: string) => invoke<void>("hygiene_marquer", { id, etat }),
  recherchesLire: () => invoke<T.Recherche[]>("recherches_lire"),
  trouvaillesLire: () => invoke<T.TrouvaillesVue>("trouvailles_lire"),
  trouvailleEnregistrer: (trouvaille: T.Trouvaille) => invoke<T.Trouvaille>("trouvaille_enregistrer", { trouvaille }),
  trouvailleSupprimer: (id: string) => invoke<void>("trouvaille_supprimer", { id }),
  reconnaitre: (saisie: string) => invoke<T.Requete>("reconnaitre", { saisie }),
  entrepriseChercher: (nom: string) => invoke<T.ResultatRecherche>("entreprise_chercher", { nom }),
  entrepriseFiche: (saisie: string, forcer = false) => invoke<T.FicheEntreprise>("entreprise_fiche", { saisie, forcer }),
  domaineEnregistrement: (domaine: string, forcer = false) => invoke<T.Enregistrement>("domaine_enregistrement", { domaine, forcer }),
  domaineDns: (domaine: string, forcer = false) => invoke<T.Dns>("domaine_dns", { domaine, forcer }),
  domaineCertificats: (domaine: string, forcer = false) => invoke<T.Certificats>("domaine_certificats", { domaine, forcer }),
  domaineSite: (domaine: string, forcer = false) => invoke<T.Site>("domaine_site", { domaine, forcer }),
  domaineVariantes: (domaine: string, forcer = false) => invoke<T.Variante[]>("domaine_variantes", { domaine, forcer }),
  courrielAnalyser: (saisie: string) => invoke<T.AnalyseCourriel>("courriel_analyser", { saisie }),
  historiqueEffacer: () => invoke<void>("historique_effacer"),
  reglagesLire: () => invoke<T.ReglagesVue>("reglages_lire"),
  reglagesConservation: (jours: number) => invoke<void>("reglages_conservation", { jours }),
  cleHibpEnregistrer: (cle: string) => invoke<void>("cle_hibp_enregistrer", { cle }),
  cleHibpTester: () => invoke<string>("cle_hibp_tester"),
  journalLire: () => invoke<T.EntreeJournal[]>("journal_lire"),
  journalEffacer: () => invoke<void>("journal_effacer"),
  donneesExporter: (motDePasse: string) => invoke<string>("donnees_exporter", { motDePasse }),
  donneesImporter: (contenu: string, motDePasse: string, fusion: boolean) =>
    invoke<void>("donnees_importer", { contenu, motDePasse, fusion }),
  toutEffacer: () => invoke<void>("tout_effacer"),
  rapportEnregistrer: (nom: string, html: string) => invoke<string>("rapport_enregistrer", { nom, html }),
  ouvrirLien: (adresse: string) => invoke<void>("ouvrir_lien", { adresse }),
  ouvrirFichier: (chemin: string) => invoke<void>("ouvrir_fichier", { chemin }),
  montrerDossier: () => invoke<void>("montrer_dossier"),
};
export type Api = typeof api;
