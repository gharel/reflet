# ADR 0006 : services entièrement gratuits, sans clé ni carte bancaire

- Statut : **accepté** le 16 décembre 2026, à la demande de l’utilisateur (« je veux du complètement gratuit »). Codé en 2.2.0. Remplace Have I Been Pwned (recherche par adresse) et Brave Search, choisi le même jour dans l’ADR 0005 et jamais publié.

## Contexte

La recherche par adresse de Have I Been Pwned demande un abonnement ; Brave Search demande une carte bancaire. Services lus et essayés le 16 décembre 2026 :

| Service | Accès | Retenu |
|---|---|---|
| XposedOrNot | Sans clé : 2 requêtes par seconde, 25 par heure, 100 par jour. Détail de chaque fuite. Citer la source, usage non commercial. Dit ne pas journaliser les adresses. | oui |
| LeakCheck, API publique | Sans clé : 1 requête par seconde. Accepte une empreinte tronquée de l’adresse. Nom et date des fuites seulement. Mention « Powered by LeakCheck ». Dit ne pas garder les requêtes. | oui |
| Firecrawl, recherche | Sans compte, plafonds quotidiens par adresse IP non publiés. Guillemets et `filetype:` documentés, `OR` constaté à l’essai. Clé gratuite facultative (1 000 crédits par mois, sans carte). | oui |
| Tavily | Accès sans compte annoncé, refusé dès la première requête depuis la connexion de l’utilisateur (429). | non |
| DuckDuckGo, Google, Bing | Pas d’API gratuite de résultats ; lire leurs pages irait contre leurs conditions. | non |

## Décision

- **Fuites** : XposedOrNot et LeakCheck ensemble, fusionnés. Si l’un est en panne, l’autre suffit et Reflet le dit.
- **Recherche** : Firecrawl sans compte. Une clé gratuite, facultative, ne sert qu’une fois la limite du jour atteinte.
- **Mots de passe** : Pwned Passwords reste (gratuit, sans clé, k-anonymat).

## Conséquences

- XposedOrNot reçoit l’adresse en clair. LeakCheck n’en reçoit que 24 caractères d’empreinte.
- Firecrawl (États-Unis) reçoit le nom, les numéros, les adresses de courriel et les pseudos du profil. Ses pages ne disent ni s’il garde les recherches, ni combien de temps. L’écran le dit avant le clic.
- Un service gratuit peut changer ou fermer : les recherches à la main restent disponibles.
- Les limites de l’ADR 0005 ne changent pas : profil seul, rien d’enregistré, numéros inconnus masqués.
