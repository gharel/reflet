# 020 : Recherches en deux passes

Statut : **codée (2.6.1, à publier)**, demandée par l’utilisateur le 16 décembre 2026 (« requête généraliste puis tu affines au fur et à mesure avec des requêtes plus précises, pour trouver email ou numéro de tel »)

**Constat** : la limite du jour de Firecrawl coupait la recherche après les questions sur le nom. Les numéros et les adresses, posés ensuite, ne partaient pas.

**Première passe, du général au précis**
1. Le nom, dans les deux sens.
2. Chaque numéro, sous toutes ses écritures, avec le nom complet. Chaque adresse de courriel.
3. Un numéro ou une adresse que le profil ne connaît pas, à côté du nom : mots « tél », « contact », indicatif, puis boîtes courantes du territoire.
4. Les PDF, les pseudos, les sites du territoire (`site:nc` ou `site:gouv.fr`), la commune.
5. Les genres de pages : associations, métiers, annonces et forums, résultats et concours, sport. Puis les réseaux sociaux et les tableurs.

Les écritures du nom sont réunies par `OR` en une seule question : le moteur les compte.

**Seconde passe, d’après les trouvailles** : 8 questions au plus.
- `site:` sur les sites où le profil figure dans le texte de la page, les plus gênants d’abord.
- `-site:` pour chercher le nom, puis le premier numéro, partout ailleurs.

Les précisions tirées des pages déjà connues passent en tête à la vérification suivante. L’extension compagnon fait les deux passes.

**Règles** (ADR 0005, complément 2.6.1)
- Un numéro ne part jamais sans le nom complet du profil.
- Dans une page lue, le numéro du profil compte aussi s’il est tout près du nom de famille ou d’un pseudo du profil.
- Un numéro ou une adresse absents du profil sont signalés et masqués ; Reflet donne la page à ouvrir.
- Aucun nom lu dans une page ne sert de question : seuls les noms de sites reviennent.

**Critères** : tests du cœur sur l’ordre, les numéros accompagnés, le masquage. 30 questions au plus en première passe.

**Non vérifié** : `-site:` dans Firecrawl (limite du jour atteinte pendant le développement). S’il l’ignore, la question rend des pages déjà connues, écartées.
