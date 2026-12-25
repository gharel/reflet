# 011 : Recherche automatique

Modifiée par la spec 012 (2.3.0) : lancée par « Tout vérifier », et le bilan est gardé (ADR 0007).

Statut : codée (2.2.0), demandée par l’utilisateur le 16 décembre 2026. Dépend des ADR 0005 et 0006.

**Objectif** : un clic au lieu de dizaines de recherches à la main. Reflet cherche, lit les pages et montre celles qui exposent vos données.

**Écrans**
- Carte « Recherche automatique » en tête de **Ce que le web montre** et de **Mes données exposées** (même bilan) : bouton « Tout chercher », puis les pages qui montrent vos coordonnées, les plus graves d’abord. Les pages qui ne citent que votre nom ou un pseudo sont repliées (homonymes possibles).
- Par page : titre, adresse, ce qu’elle montre, extrait, « Ouvrir la page », et « Demander le retrait » (ou « la correction » pour un numéro erroné), qui ajoute la page à vos demandes et ouvre le courrier rempli.
- **Réglages** : clé Firecrawl facultative et gratuite (enregistrer, tester, retirer), utile seulement si la limite du jour est atteinte, rangée dans le Gestionnaire d’identification de Windows.
- Les recherches à la main restent, repliées, pour Google, Bing, les annuaires et les photos.

**Règles**
- 24 requêtes et 60 pages lues au plus par recherche ; 12 secondes par page, 6 à la fois.
- Un numéro, une date ou une adresse ne comptent que si le nom du profil figure aussi dans la page.
- Une page illisible (accès refusé, PDF, réseau social) est jugée sur l’extrait du moteur, et Reflet le dit.
- Rien n’est gardé : le bilan disparaît à la fermeture (remplacé par l’ADR 0007 : le bilan est gardé, chiffré). Le journal ne note que les hôtes.
- Limite du jour atteinte en cours de route : bilan partiel, signalé.
- Un renvoi simple de Google est suivi ; une page de contrôle ne l’est jamais, le lien reste à ouvrir dans le navigateur.

**Critères d’acceptation**
- Aucune question ne contient la date de naissance ou l’adresse postale, ni un numéro sans le nom (tests du cœur).
- Un numéro absent du profil n’apparaît pas dans les extraits (test du cœur).
- Playwright et axe-core : recherche, courrier, bilan vide après rechargement.

**Essayé en réel** le 16 décembre 2026, sans clé, avec un profil neutre (un établissement public et son numéro) : 6 recherches, 42 pages, 29 secondes, numéro retrouvé.

**Non vérifié** : le nombre de recherches que Firecrawl accepte par jour sans compte ; la clé facultative.

**Hors champ** : lecture du texte des PDF ; réseaux sociaux fermés ; annuaires ; surveillance continue (spec 009).
