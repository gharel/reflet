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
  services: [string, string][]; a_cle_hibp: boolean;
  fuites_a_traiter: number; derniere_verification: string;
  hygiene_faites: number; hygiene_total: number; historique: Historique[];
}

export interface Fuite {
  courriel: string; nom: string; titre: string; domaine: string; date: string;
  donnees: string[]; description: string; verifiee: boolean; etat: "a-traiter" | "traitee" | string; vue_le: string;
}
export interface EtatFuites { fuites: Fuite[]; verifications: Record<string, string>; a_cle_hibp: boolean }
export interface ResultatVerification { courriel: string; statut: "verifiee" | "deja" | "erreur" | "sans-cle"; message: string; nouvelles: number }

export interface Fiche { id: string; titre: string; services: string[]; risque: string; geste: string; chemin: string; lien: string; verifie: string }
export interface Theme { id: string; titre: string; ordre: number; intro: string; fiches: Fiche[] }
export interface EtatFiche { etat: "fait" | "a-faire" | "sans-objet" | string; le: string }
export interface HygieneVue { themes: Theme[]; etats: Record<string, EtatFiche>; services: string[] }

export interface Recherche { groupe: string; titre: string; moteur: string; adresse: string }
export interface Trouvaille {
  id: string; adresse: string; montre: string[]; souhait: string; etat: string;
  demandee_le: string; notes: string; ajoutee_le: string; numero: string;
}
export interface Modele { id: string; titre: string; destinataire: string; objet: string; corps: string }
export interface Recours { territoire: string; titre: string; texte: string; lien: string; verifie: string }
export interface Courriers { fondement: { metropole: string; nc: string }; fondement_rectification: { metropole: string; nc: string }; modeles: Modele[]; recours: Recours[] }
export interface TrouvaillesVue { trouvailles: Trouvaille[]; courriers: Courriers; territoire: string; nom: string }

export interface PageTrouvee {
  adresse: string; hote: string; titre: string; extrait: string; montre: string[]; cles: string[];
  numero: string; autre_numero: boolean; lue: boolean;
}
export interface Bilan { pages: PageTrouvee[]; questions: number; ecartees: number; non_lues: number; avertissement: string; le: string }
export interface VeilleEtat { a_cle: boolean; questions: number }

export interface LigneDonnee {
  cle: string; genre: "nom" | "telephone" | "courriel" | "naissance" | "adresse" | string; libelle: string; valeur: string;
  nature: string; etat: "exposee" | "rien" | "" | string; le: string; fuites: number;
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

export interface ReglagesVue { conservation_jours: number; a_cle_hibp: boolean; a_cle_brave: boolean; taille: number; dossier: string; hotes: string[] }
export interface EntreeJournal { heure: string; source: string; adresse: string; resultat: string; duree_ms: number }
