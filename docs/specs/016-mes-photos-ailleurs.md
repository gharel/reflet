# 016 : Mes photos ailleurs

Statut : **codée (2.5.0)**, validée par l’utilisateur le 16 décembre 2026

**Objectif** : repérer où votre photo de profil est réutilisée, sans l’envoyer automatiquement à personne.

**Déroulé**
1. Reflet réunit les photos publiques des comptes à vos pseudos (Gravatar, GitHub, Bluesky…), ou un fichier que vous choisissez.
2. Il calcule leur empreinte visuelle sur l’ordinateur et la compare aux images des pages déjà trouvées. Une copie, même réduite, est signalée.
3. Pour le reste du web, il prépare la recherche inversée (Google Lens, Bing, TinEye). Vous l’ouvrez d’un clic : c’est ce clic qui transmet l’image.

**Règles**
- Aucune reconnaissance de visage : Reflet compare des images, pas des personnes. PimEyes et ses semblables sont exclus.
- Un fichier choisi n’est ni copié ni gardé ; seule son empreinte l’est, chiffrée.
- Avant publication : les données cachées d’une photo (position, appareil, date) sont montrées, et une copie nettoyée est proposée.

**Critères** : aucune image ne part sans clic ; une image redimensionnée est reconnue et une autre photo de la même personne ne l’est pas (tests du cœur).
