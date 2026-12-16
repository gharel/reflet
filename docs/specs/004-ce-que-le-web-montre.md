# 004 : Ce que le web montre de moi, demandes de retrait

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

Modifiée par la spec 011 (2.2.0) : la recherche automatique lit les résultats ; les recherches guidées ci-dessous restent, à la main.

**Objectif** : voir ce qu’un inconnu trouve en tapant votre nom ou vos pseudos, noter ce qui gêne, et en demander le retrait.

**Écrans**
- **Recherches guidées** : à partir du profil (spec 002), Reflet prépare des recherches et les ouvre dans le navigateur de l’utilisateur : nom entre guillemets sur plusieurs moteurs (Google, Bing, DuckDuckGo, Qwant), nom avec la commune, pseudos, adresse de courriel entre guillemets, recherche d’images inversée à partir d’une photo de profil choisie par l’utilisateur (Google Lens, Bing, TinEye), outil « Résultats vous concernant » de Google.
- **Mes trouvailles** : l’utilisateur colle l’adresse d’une page qui le gêne, choisit ce qu’elle montre (adresse, téléphone, photo, propos…) et ce qu’il veut (retirer, corriger, déréférencer). Suivi par trouvaille : « À demander », « Demandé le … », « Retiré », « Refusé ».
- **Demandes de retrait** : modèles de courrier prêts à copier (au site, puis au moteur de recherche pour le déréférencement), formulaires officiels des moteurs, et recours selon le territoire : RGPD (art. 17) en métropole ; en Nouvelle-Calédonie, loi Informatique et Libertés et CNIL (cadre exact **à vérifier** avant d’écrire les modèles).

**Règles**
- Reflet ne lit pas les pages de résultats et ne fait aucune requête aux moteurs : il ouvre le navigateur. Rien n’est collecté automatiquement.
- Les recherches ne partent que des identifiants du profil, jamais d’un nom saisi à la volée.
- Les modèles de courrier sont écrits pour Reflet et relus par l’utilisateur ; ils renvoient aux textes officiels.

**Données** : trouvailles (adresse de la page, nature, date, état, notes), dates des demandes.

**Critères d’acceptation**
- Chaque recherche guidée ouvre exactement l’adresse attendue (tests unitaires des adresses construites).
- Aucune requête réseau de Reflet pendant une recherche guidée (journal des requêtes vide).

**Hors champ** : collecte automatique des résultats ; courtiers en données américains ; envoi des courriers par Reflet.
