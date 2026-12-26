// Notes de version montrées dans les Réglages : la nouvelle version en tête, écrite pour l'utilisateur.
// À chaque version publiée, ajouter son entrée ici (un test compare la première à la version de Cargo.toml).
import type { NoteVersion } from "./notes";

export const NOTES: NoteVersion[] = [
  {
    version: "2.7.1",
    date: "27 décembre 2026",
    points: [
      "« Mes demandes » : quand une page a disparu, Reflet ne propose plus de relance. Il vous reste à la marquer comme retirée.",
      "L’accueil et le menu ne comptent plus cette demande deux fois.",
      "Hygiène numérique : la fiche sur Windows est plus courte, les conditions de Windows 10 sont à part.",
      "Le fichier d’un bilan enregistré porte la date de votre ordinateur, même tôt le matin.",
      "Le journal des requêtes ne garde plus votre nom quand Reflet cherche dans Leginova.",
      "Sécurité : une faille d’un composant interne est corrigée.",
    ],
  },
  {
    version: "2.7.0",
    date: "24 décembre 2026",
    points: [
      "Depuis une fiche d’entreprise ou de domaine, « Rechercher » rouvre votre dernière recherche et sa liste de résultats.",
      "« Noter une page » : Reflet demande avant de quitter une saisie non enregistrée.",
      "Hygiène numérique : la fiche sur Windows dit comment continuer à recevoir les mises à jour de sécurité sous Windows 10.",
      "« Ce qui part, et vers qui » annonce aussi votre commune, envoyée avec votre nom au moteur de recherche.",
      "Carte : une page qui publie un numéro erroné propose « Demander la correction ».",
      "La page de présentation de Reflet se lit mieux sur ordinateur portable, tablette et téléphone.",
      "Ces notes de version s’ouvrent depuis les Réglages.",
    ],
  },
  {
    version: "2.6.3",
    date: "23 décembre 2026",
    points: ["Sécurité : le composant qui interroge les noms de domaine passe à une version corrigée. Rien ne change à l’écran."],
  },
  {
    version: "2.6.2",
    date: "23 décembre 2026",
    points: [
      "Hygiène numérique : 75 fiches sur 77 sont vérifiées sur leur source officielle, datées, avec le lien vers cette source.",
      "Les chemins dans les menus de Facebook, Instagram, TikTok, Snapchat, Android, Apple et Google sont corrigés.",
      "Phrase de passe : sept mots au moins, comme le demande la CNIL.",
    ],
  },
  {
    version: "2.6.1",
    date: "16 décembre 2026",
    points: [
      "La recherche va d’abord large, puis précise sur les sites où vous apparaissez.",
      "Reflet reconnaît votre numéro près de votre nom de famille ou d’un pseudo, même sans le prénom.",
      "Il signale une adresse de courriel inconnue publiée à côté de votre nom, sans la montrer.",
      "Une page supprimée n’est plus proposée.",
      "Les anciens liens du Journal officiel de la Nouvelle-Calédonie mènent au même numéro sur le site actuel.",
    ],
  },
  {
    version: "2.6.0",
    date: "16 décembre 2026",
    points: [
      "Accueil : une seule liste « À faire », avec la tâche par laquelle commencer.",
      "Profil : le bouton « Enregistrer » reste visible, et Reflet demande avant de quitter une saisie non enregistrée.",
      "Mes données exposées : un sommaire et un filtre « À traiter ».",
      "Le bilan reprend les pages, les registres, les comptes trouvés et ce qui les relie.",
      "Réglages rangés par usage, avec un bouton pour chercher une nouvelle version.",
      "Le premier lancement dit en entier ce qui part, et vers qui.",
      "Le journal des requêtes parle avec des mots et des secondes.",
    ],
  },
  {
    version: "2.5.0",
    date: "16 décembre 2026",
    points: [
      "« Tout vérifier » montre aussi ce que les registres d’entreprises publient à votre nom.",
      "Un nouvel onglet « Carte » montre quelles pages relient vos données, et lesquelles faire retirer en premier.",
      "Reflet compare vos photos aux images des pages trouvées, sur votre ordinateur.",
      "Il montre les données cachées d’une photo (lieu, appareil, date) et en enregistre une copie nettoyée.",
    ],
  },
  {
    version: "2.4.0",
    date: "16 décembre 2026",
    points: [
      "Une extension facultative pour Chrome, Brave et Edge fait les recherches de Reflet dans les moteurs de votre choix.",
      "Si un moteur demande un contrôle, Reflet vous prévient et ne le contourne pas.",
    ],
  },
  {
    version: "2.3.5",
    date: "16 décembre 2026",
    points: [
      "Reflet cherche directement votre nom au Journal officiel de la Nouvelle-Calédonie.",
      "Des recherches sont réservées aux sites du territoire.",
      "Un PDF s’ouvre à la page où vous figurez.",
    ],
  },
  {
    version: "2.3.4",
    date: "16 décembre 2026",
    points: [
      "Vos numéros sont reconnus dans toutes leurs écritures.",
      "Un numéro inconnu à côté de votre nom est signalé, masqué, avec la marche à suivre pour le faire corriger.",
    ],
  },
  {
    version: "2.3.3",
    date: "16 décembre 2026",
    points: [
      "Reflet cherche aussi les documents PDF à part, jusqu’à 60 Mo.",
      "Un PDF scanné est listé « à vérifier » au lieu d’être écarté.",
      "Un bouton n’affiche que les PDF.",
    ],
  },
];
