# 018 : Google et d’autres moteurs, par une extension compagnon

Statut : **codée (2.4.0)**, validée le 16 décembre 2026 avec deux demandes : 20 à 40 secondes au hasard entre deux recherches, plusieurs moteurs au choix (demandée par l’utilisateur le 16 décembre 2026 ; le copier-coller proposé d’abord est refusé)

**Objectif** : profiter de Google, qui connaît des pages que Firecrawl ne propose pas, sans rien copier à la main.

## Déroulé

1. Réglages, « Connecter mon navigateur » : Reflet prépare l’extension et guide son installation, une seule fois (Chrome, Brave ou Edge).
2. « Tout vérifier » : si le navigateur est ouvert, l’extension ouvre une fenêtre à part, avec un onglet par moteur activé (Google, Bing, DuckDuckGo, Brave Search, Qwant, Ecosia). Chacun fait toutes les recherches du profil.
3. Elle transmet à Reflet les liens de chaque page de résultats. Reflet lit les pages et les PDF, et garde ceux où le profil figure.
4. La fenêtre se ferme. Une vingtaine de recherches par moteur, les moteurs avançant en même temps : 10 à 20 minutes, en arrière-plan.

## Règles

- **Désactivée par défaut**. Avant l’activation, Reflet dit que les conditions de Google interdisent l’accès automatisé contraire à `robots.txt`, qui exclut `/search` (lu le 16 décembre 2026), et que Google peut demander un contrôle ou limiter la connexion. L’utilisateur choisit.
- **Peu et lentement** : 60 recherches par jour et par moteur au plus, une à la fois, espacées de 20 à 40 secondes. L’espacement limite la charge ; l’extension ne se déguise pas (ni faux clics, ni identité de navigateur modifiée, ni changement d’adresse IP).
- **Contrôle de Google** : l’extension s’arrête et le dit. L’utilisateur le passe s’il le veut, dans les trois minutes ; sinon ce moteur est laissé de côté. Jamais de contournement.
- **Droits réduits** : pages des six moteurs seulement. Ni historique, ni cookies, ni autres sites.
- **Liaison locale** : messagerie native du navigateur, réservée à l’identifiant de l’extension. Aucun port ouvert, aucun serveur.
- Les questions restent celles du profil (ADR 0005). Les liens des autres résultats sont oubliés après lecture.
- Firecrawl reste utilisé à chaque fois. La vérification de chaque semaine n’ouvre jamais de fenêtre : elle n’utilise pas l’extension.

## Pourquoi garder l’application

L’extension cherche ; l’application lit, chiffre, compare et surveille, navigateur fermé compris. Une extension seule devrait pouvoir lire tous les sites et garder vos données dans le profil du navigateur.

## Critères

- Liens extraits sans ceux du moteur, sur des pages de résultats enregistrées ; aucune requête réelle dans les tests.
- Page de contrôle enregistrée : arrêt immédiat, message clair, résultats déjà trouvés gardés.
- Désactiver retire la liaison avec le navigateur ; « Tout effacer » et la désinstallation aussi.

**Hors champ** : publication sur les boutiques d’extensions, Firefox, recherches au nom d’un tiers.
