# 010 : Mes données exposées (téléphone, courriel, données sensibles)

Statut : à valider (demandée le 16 décembre 2026). Dépend de l’ADR 0004, à valider en même temps.

**Objectif** : savoir où vos propres coordonnées et données sensibles sont exposées (fuites de données, pages web, annuaires), à partir de votre nom et prénom, puis les faire effacer quand c’est possible ou vous en protéger quand ce ne l’est pas.

**Écrans**
- **Mon profil** (spec 002) gagne une rubrique « Données à surveiller », facultative et à remplir seulement si vous le voulez :
  - nom et prénom, tels qu’ils apparaissent en ligne (2 graphies au plus, par exemple avec ou sans le nom d’usage) ;
  - numéros de téléphone (3 au plus), saisis au format international et reconnus quel que soit le format de saisie ;
  - commune ;
  - date de naissance et adresse postale, cochées « à surveiller » mais jamais envoyées nulle part (voir Règles).
  Le rappel fixe devient « Ces données doivent être les vôtres. Reflet ne cherche personne d’autre. ».
- **Mes données exposées**, nouvel écran du volet Moi, une rangée par donnée du profil, chacune avec son état (« Exposée », « Rien trouvé », « À vérifier dans le navigateur ») :
  - **Fuites de données** : vos adresses de courriel (spec 002, inchangé) et vos numéros de téléphone, auprès de Have I Been Pwned si son API accepte un numéro (**à vérifier** ; sinon le bouton ouvre la recherche du site dans le navigateur). Pour chaque fuite : le service, la date, ce qui a fuité avec le numéro ou l’adresse (nom, date de naissance, adresse, mot de passe).
  - **Pages web** : des recherches guidées ouvertes dans le navigateur, qui associent votre nom à chacune de vos données : nom et numéro (sous toutes ses écritures : `+687 12 34 56`, `12.34.56`, `0612345678`, `06 12 34 56 78`), nom et adresse de courriel, nom et commune, numéro seul entre guillemets, adresse de courriel seule entre guillemets. Moteurs : Google, Bing, DuckDuckGo, Qwant, et l’outil « Résultats vous concernant » de Google.
  - **Annuaires** : liens vers votre propre fiche dans les annuaires publics selon le territoire (Nouvelle-Calédonie : annuaire de l’OPT ; métropole : PagesBlanches), ouverts dans le navigateur (**à vérifier** : adresses et procédures exactes).
  - **Documents** : recherches guidées de vos nom et prénom avec `filetype:pdf`, `filetype:xls` et `filetype:doc` (listes d’adhérents, comptes rendus, procès-verbaux où figurent souvent téléphone, adresse ou date de naissance).
- **Ce que j’ai trouvé** : chaque page ou fiche notée rejoint les trouvailles de la spec 004, avec de nouvelles natures : numéro de téléphone, date de naissance, adresse postale, pièce d’identité, coordonnées bancaires, santé.
- **Effacer ou se protéger**, un geste par cas, chacun marqué « à relire » :
  - **page web** : courrier de retrait au site puis demande de déréférencement aux moteurs (modèles de la spec 004) ;
  - **annuaire** : demande d’inscription en liste rouge ou d’opposition auprès de l’opérateur ou de l’annuaire (**à vérifier** pour l’OPT) ;
  - **démarchage** : inscription à Bloctel en métropole (**à vérifier** pour la Nouvelle-Calédonie) ;
  - **fuite de données** : une base qui a fuité ne s’efface pas. Reflet le dit et propose les gestes de protection : pour un numéro, code PIN ou mot de passe auprès de l’opérateur contre le transfert frauduleux de la ligne (SIM swap), méfiance envers les SMS et appels qui citent la fuite ; pour une adresse, un alias pour les nouveaux comptes ; et une demande d’effacement au service fautif quand il existe encore ;
  - **pièce d’identité ou coordonnées bancaires** : la démarche officielle (opposition, signalement, plainte), avec les liens des services publics (**à vérifier**).

**Règles**
- Tout part du profil, jamais d’une saisie à la volée : l’écran n’a aucun champ de recherche libre.
- Un nom, un numéro ou une adresse postale retiré du profil ne peut être remplacé qu’après 7 jours, pour que Reflet ne serve pas à chercher plusieurs personnes l’une après l’autre.
- Les recherches web et les annuaires s’ouvrent dans le navigateur : Reflet ne lit aucune page de résultats et ne fait aucune requête aux moteurs ni aux annuaires (ADR 0002). Rien n’est collecté automatiquement : vous notez vous-même ce que vous trouvez.
- La date de naissance et l’adresse postale ne partent jamais vers une source, même Have I Been Pwned : elles servent seulement à cocher, dans une trouvaille, la nature de ce qui est exposé.
- Un numéro de téléphone ne part que vers Have I Been Pwned, une fois par 24 h au plus, comme une adresse de courriel ; il apparaît masqué dans le journal des requêtes (`+687 •• •• 56`).
- Aucun score ni aucune note d’exposition : un état par donnée et un geste par trouvaille.

**Données** : rubrique « Données à surveiller » du profil chiffré (nom, graphies, numéros, commune, date de naissance, adresse postale, date du dernier changement de chacun) ; résultats de fuite par numéro ; trouvailles enrichies des nouvelles natures ; état des démarches (liste rouge, Bloctel, opposition).

**Critères d’acceptation**
- Tests unitaires des écritures d’un numéro (Nouvelle-Calédonie à 6 chiffres, métropole à 10 chiffres, international) et des adresses de recherche construites.
- Le journal des requêtes reste vide pendant une recherche guidée ou l’ouverture d’un annuaire.
- La date de naissance et l’adresse postale n’apparaissent dans aucune requête (test du cœur sur toutes les sources).
- Changer un numéro moins de 7 jours après l’avoir retiré est refusé avec « Vous pourrez ajouter un autre numéro le … ».
- Tests Playwright muets et axe-core de l’écran à 960 et 1440 px, clair et sombre, en mode essai avec des données fictives.

**Hors champ** : annuaires inversés et recherche d’un numéro pour trouver son titulaire ; recherche sur une autre personne ; lecture automatique des résultats ; courtiers en données américains ; envoi des courriers par Reflet ; surveillance continue (spec 009).
