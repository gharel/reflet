# ADR 0008 : extension compagnon et moteurs de recherche

- Statut : **accepté** le 16 décembre 2026 par l’utilisateur, informé des conditions de Google (codé en 2.4.0).

## Contexte

Firecrawl, gratuit, ne propose pas des pages et des PDF que Google connaît. `robots.txt` de Google, Bing, DuckDuckGo et Qwant exclut les pages de résultats, et les conditions de Google interdisent l’accès automatisé contraire à ce fichier. L’utilisateur refuse le copier-coller.

## Décision

- Une extension Chrome, Brave et Edge, désactivée par défaut, lance les recherches du profil dans le navigateur de l’utilisateur et rend les liens à Reflet. La mise en garde précède l’activation.
- Elle ne se déguise pas et ne contourne aucun contrôle : elle s’arrête et prévient.
- Liaison par la messagerie native du navigateur, puis un canal nommé local, fermé aux autres ordinateurs. Les recherches ne partent qu’après réponse de l’extension.
- L’extension se charge depuis un dossier écrit par Reflet. Pas de boutique : Reflet ne publie pas un outil contraire aux conditions de Google chez Google.

## Conséquences

- Les moteurs voient les recherches avec les comptes ouverts dans ce navigateur. L’écran le dit.
- Une mise en page qui change chez un moteur peut réduire les liens lus, jusqu’à une mise à jour de Reflet.
- Un petit processus Reflet, sans donnée, reste actif tant que le navigateur est ouvert.
