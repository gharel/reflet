# 001 : Coque, premier lancement, navigation

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : ouvrir Reflet et savoir en dix secondes ce qu’il fait, ce qu’il ne fait pas, et par où commencer.

**Écrans**
- **Premier lancement** (trois étapes, passables) : ce que fait Reflet (les deux volets) ; ce qu’il ne fait pas (« Reflet ne cherche pas d’informations sur une autre personne ») ; ce qui part sur le réseau (liste des sources de `docs/PLAN.md` § 5, rien d’autre).
- **Accueil** : deux cartes, « Moi » (avancement du parcours d’hygiène, dernière vérification des fuites) et « Entreprises et domaines » (champ de recherche, cinq dernières fiches) ; « À traiter » en tête quand un constat attend un geste.
- **Coque** : barre du haut de 56 px (icône, nom, bouton de thème), barre latérale de 240 px (Accueil, Moi, Entreprises et domaines, Rapports), Réglages en icône ; pied « Vos données restent sur cet ordinateur. ».

**Règles**
- Socle shadcn copié sans modification, Inter, marque laiton (teinte 97), thème commun (`skazy-outils:theme`).
- Fenêtre de 960 × 640 px au moins ; contenu en colonne de 1100 px au plus.
- Aucune requête réseau au lancement, ni au premier lancement : seulement quand l’utilisateur lance une vérification.

**Données** : réglages dans `%APPDATA%\Reflet\reglages.json` ; profil et résultats dans un fichier chiffré, `donnees.bin` (ADR 0003).

**Critères d’acceptation**
- Clair et sombre à 960 et 1440 px de large : aucun défilement horizontal, aucun texte coupé.
- axe-core sans violation sur chaque écran (interface servie par Vite, testée dans Playwright Chromium muet).
- Aucune connexion sortante entre le lancement et la première action (vérifié par le journal des requêtes, spec 008).

**Hors champ** : compte en ligne, synchronisation, mises à jour automatiques (reprises de Clean, ADR 0012 de Clean, plus tard).
