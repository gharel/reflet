# 015 : Registres d’entreprises à mon nom

Statut : **codée (2.5.0)**, validée par l’utilisateur le 16 décembre 2026

**Objectif** : savoir si un registre public publie votre nom, votre activité ou votre adresse personnelle, cas fréquent des indépendants et des gérants.

**Sources**, gratuites et sans clé, interrogées au nom du profil seulement, pendant « Tout vérifier » :

| Source | Recherche | Essai du 16 décembre 2026 |
|---|---|---|
| Recherche d’entreprises (État) | nom et prénom d’un dirigeant | répond |
| BODACC | texte de l’annonce | répond |
| RIDET, entreprises et établissements actifs | dénomination | répond ; ne montre que les entreprises actives dont la dénomination contient le nom |
| Leginova | annonces légales du Journal officiel | déjà codé (2.3.5) |

**Règles**
- Le résultat entre dans « Mes données exposées », partie « Registres officiels », avec ce qu’il montre.
- L’année de naissance donnée par le registre, si elle existe, est comparée au profil sur l’ordinateur : elle écarte les homonymes.
- Un registre ne s’efface pas comme une page : Reflet donne la démarche adaptée (non-diffusion Sirene, domiciliation), marquée « à relire ».

**Critères** : jamais d’autre nom que celui du profil ; un homonyme d’une autre année de naissance n’est pas montré comme vous ; une source muette est dite.

**Hors champ** : recherche d’un dirigeant tiers, sources payantes (Infogreffe).
