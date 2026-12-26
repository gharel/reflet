// Types échangés avec le cœur (crates/reflet-core), tels que serde les sérialise.

export type Niveau = "a-traiter" | "a-surveiller" | "en-ordre" | "information";
export interface Constat { niveau: Niveau; titre: string; detail: string; source: string }

export interface Profil {
  prenom: string; nom: string; commune: string;
  courriels: string[]; pseudos: string[]; services: string[];
  territoire: "nc" | "metropole" | string;
  graphies: string[]; telephones: Telephone[]; naissance: string; adresse_postale: string;
}
export interface Telephone { numero: string; nature: "mien" | "ancien" | "errone" | string }

export interface Historique { genre: "entreprise" | "domaine" | string; cle: string; titre: string; le: string }

export interface EtatInitial {
  version: string; premier_lancement_fait: boolean; profil: Profil;
  services: [string, string][]; 
  fuites_a_traiter: number; derniere_verification: string;
  hygiene_faites: number; hygiene_total: number; historique: Historique[];
  pages_exposees: number; pages_nouvelles: number; pages_a_traiter: number; comptes: number;
  a_demander: number; a_relancer: number; a_confirmer: number; derniere: Resume | null; veille_hebdo: boolean;
}

export interface Fuite {
  courriel: string; nom: string; titre: string; domaine: string; date: string;
  donnees: string[]; description: string; verifiee: boolean; etat: "a-traiter" | "traitee" | string; vue_le: string; source: string;
}
export interface EtatFuites { fuites: Fuite[]; verifications: Record<string, string> }
export interface ResultatVerification { courriel: string; statut: "verifiee" | "deja" | "erreur"; message: string; nouvelles: number }

export interface Fiche { id: string; titre: string; services: string[]; risque: string; geste: string; detail?: string; chemin: string; lien: string; verifie: string }
export interface Theme { id: string; titre: string; ordre: number; intro: string; fiches: Fiche[] }
export interface EtatFiche { etat: "fait" | "a-faire" | "sans-objet" | string; le: string }
export interface HygieneVue { themes: Theme[]; etats: Record<string, EtatFiche>; services: string[] }

export interface Recherche { groupe: string; titre: string; moteur: string; adresse: string }
export interface Trouvaille {
  id: string; adresse: string; montre: string[]; souhait: string; etat: string;
  demandee_le: string; notes: string; ajoutee_le: string; numero: string;
  relancee_le: string; releve: "" | "visible" | "disparue" | "a-verifier" | "illisible" | string; releve_le: string; deja_lue: boolean; contact: Contact;
}
export interface Modele { id: string; titre: string; destinataire: string; objet: string; corps: string }
export interface Recours { territoire: string; titre: string; texte: string; lien: string; verifie: string }
export interface Courriers { fondement: { metropole: string; nc: string }; fondement_rectification: { metropole: string; nc: string }; modeles: Modele[]; recours: Recours[] }
export interface TrouvaillesVue { trouvailles: Trouvaille[]; courriers: Courriers; territoire: string; nom: string }

export interface PageTrouvee {
  adresse: string; hote: string; titre: string; extrait: string; montre: string[]; cles: string[];
  numero: string; autre_numero: boolean; autre_courriel: boolean; lue: boolean; dans_page: boolean; nouvelle: boolean; pdf: boolean; vue_le: string;
}
export interface Bilan { pages: PageTrouvee[]; questions: number; ecartees: number; non_lues: number; restantes: number; disparues: string[]; avertissement: string; le: string }
export interface Compte { service: string; identifiant: string; adresse: string; vu_le: string; nouveau: boolean; photo: string }
export interface Inscription {
  registre: string; adresse: string; numero: string; titre: string; role: string; lieu: string; montre: string[]; cles: string[];
  confirme: boolean; active: boolean; date: string; vu_le: string; nouveau: boolean;
}
export interface Photo { id: string; nom: string; image: string; compte: string; empreinte: string; ajoutee_le: string }
export interface Copie { photo: string; page: string; hote: string; titre: string; image: string; vu_le: string }
export interface Album { photos: Photo[]; copies: Copie[]; le: string; images: number; pages: number }
export interface Examen { empreinte: string; largeur: number; hauteur: number; cachees: [string, string][]; position: boolean }
export interface Resume {
  le: string; nouvelles_fuites: number; nouvelles_pages: number; nouveaux_comptes: number; nouveaux_registres: number; demandes_disparues: number;
  avertissements: string[]; arretee: boolean; limite: boolean;
}
export interface VeilleVue {
  questions: number; bilan: Bilan | null; ecartees: PageTrouvee[]; comptes: Compte[]; comptes_ecartes: Compte[];
  registres: Inscription[]; registres_ecartes: Inscription[]; registres_le: string;
  comptes_le: string; derniere: Resume | null; en_cours: boolean; moteurs: string[];
}
export interface Progression { etape: string; fait: number; total: number; page: PageTrouvee | null; controles?: string[] }
export interface Contact { courriels: string[]; formulaire: string; source: string; le: string }

export interface LigneDonnee {
  cle: string; genre: "nom" | "telephone" | "courriel" | "naissance" | "adresse" | string; libelle: string; valeur: string;
  nature: string; etat: "exposee" | "rien" | "" | string; registres: number; pages: number; le: string; fuites: number;
}
export interface Demarche { id: string; cas: string; territoire: string; titre: string; texte: string; lien: string; verifie: string }
export interface ExpositionVue { lignes: LigneDonnee[]; recherches: Recherche[]; demarches: Demarche[]; territoire: string }

export type Requete =
  | { type: "ridet"; valeur: { entreprise: string; etablissement: string | null } }
  | { type: "siren" | "siret" | "domaine" | "courriel" | "en-tetes" | "nom"; valeur: string };

export interface Candidat { pays: string; numero: string; denomination: string; lieu: string; activite: string; actif: boolean }
export interface ResultatRecherche { candidats: Candidat[]; erreurs: string[] }
export interface Etablissement { numero: string; libelle: string; lieu: string; actif: boolean; siege: boolean }
export interface Dirigeant { nom: string; qualite: string; personne_morale: boolean }
export interface Annonce { date: string; famille: string; nature: string; tribunal: string; lien: string }
export interface SourceLue { nom: string; lien: string; lu_le: string; erreur: string }
export interface FicheEntreprise {
  pays: string; numero: string; denomination: string; sigle: string; enseignes: string[]; forme: string;
  date_creation: string; date_fermeture: string; etat: string; activite: string; lieu: string; effectif: string;
  entrepreneur_individuel: boolean; etablissements: Etablissement[]; dirigeants: Dirigeant[]; annonces: Annonce[];
  sources: SourceLue[]; constats: Constat[]; lu_le: string;
}

export interface Enregistrement {
  source: string; creation: string; expiration: string; mise_a_jour: string; registraire: string; titulaire: string;
  serveurs_noms: string[]; statuts: string[]; constats: Constat[]; lu_le: string;
}
export interface Dns {
  ipv4: string[]; ipv6: string[]; mx: string[]; ns: string[]; spf: string; dmarc: string; caa: string[];
  hebergeur: string; constats: Constat[]; lu_le: string;
}
export interface Certificat { noms: string; emetteur: string; debut: string; fin: string }
export interface Certificats { nombre: number; premier_vu: string; recents: Certificat[]; sous_domaines: string[]; constats: Constat[]; lu_le: string }
export interface CertificatSite { emetteur: string; sujet: string; debut: string; fin: string; noms: string[] }
export interface EnTete { nom: string; present: boolean; valeur: string; role: string }
export interface NumeroCite { genre: string; valeur: string; valide: boolean }
export interface Site {
  adresse: string; adresse_finale: string; statut: number; https: boolean; http_redirige: boolean | null;
  redirection_externe: string; titre: string; certificat: CertificatSite | null; en_tetes: EnTete[];
  mentions_legales: string; numeros: NumeroCite[]; constats: Constat[]; lu_le: string;
}
export interface Variante { domaine: string; genre: string; ipv4: string[] }
export interface AnalyseCourriel {
  expediteur: string; domaine: string; repondre_a: string; chemin_retour: string;
  spf: string; dkim: string; dmarc: string; relais: number; constats: Constat[];
}

export interface ReglagesVue { conservation_jours: number; veille_hebdo: boolean;  a_cle_firecrawl: boolean; moteurs: string[]; moteurs_proposes: [string, string][]; dossier_extension: string; taille: number; dossier: string; hotes: string[] }
export interface Nouveaute { version: string; plus_recente: boolean }
export interface EntreeJournal { heure: string; source: string; adresse: string; resultat: string; duree_ms: number }
