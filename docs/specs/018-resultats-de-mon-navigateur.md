# 018 : Résultats de Google et d’autres moteurs, depuis mon navigateur

Statut : **à valider** (demandée par l’utilisateur le 16 décembre 2026)

**Objectif** : profiter de Google, qui connaît des pages que Firecrawl ne propose pas, sans l’interroger par un robot.

**Contrainte** (lue le 16 décembre 2026) : `robots.txt` de Google, Bing et Qwant interdit les pages de résultats aux robots, et les conditions de Google interdisent l’accès automatisé contraire à ce fichier. Une extension qui lancerait les recherches seule serait dans ce cas, avec un risque de blocage du compte ou de la connexion. C’est donc vous qui ouvrez chaque recherche.

## Étape 1 : coller les résultats, sans rien installer

1. Reflet propose les recherches une par une (« Recherche 1 sur 6 ») et les ouvre dans votre navigateur.
2. Sur la page de résultats : Ctrl + A, Ctrl + C.
3. « Coller dans Reflet » : il garde les liens, lit chaque page et montre celles où vous figurez.

Un lien seul peut aussi être collé : Reflet le relit ensuite à chaque vérification.

## Étape 2, si l’étape 1 trouve nettement plus : l’extension compagnon

Un bouton remplace la copie : il transmet à Reflet les liens de la page affichée, à votre clic seulement. Droit demandé : l’onglet actif. Ni historique, ni accès permanent aux sites.

## Pourquoi ne pas transformer Reflet en extension

| | Application | Extension seule |
|---|---|---|
| Vérification chaque semaine | même navigateur fermé | navigateur ouvert seulement |
| Clé et données chiffrées | protégées par Windows | dans le profil du navigateur |
| Droit de lire tous les sites | inutile | nécessaire pour lire les pages trouvées |
| Recherche Google automatique | interdite | interdite aussi |
| Travail | existe | cœur et interface à réécrire en grande partie |

Décision proposée : garder l’application.

**Règles** : seuls les liens du presse-papiers sont lus, au clic, puis oubliés ; une page n’est gardée que si le profil y figure ; une page de contrôle de Google n’est jamais contournée.

**Critères** : une page Google, Bing ou DuckDuckGo copiée rend ses liens sans ceux du moteur (tests sur pages enregistrées) ; les liens déjà connus ne sont pas relus.
