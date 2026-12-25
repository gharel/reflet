# ADR 0007 : garder les résultats pour montrer les nouveautés, et vérifier chaque semaine

- Statut : **accepté** le 16 décembre 2026, à la demande de l’utilisateur (« retire de ne rien garder entre 2 recherches si ça permet de voir les nouveautés »). Codé en 2.3.0. Remplace la règle « rien d’enregistré » de l’ADR 0005 ; ses autres limites tiennent.

## Décision

- **Mémoire** : le dernier bilan (adresse, titre, extrait masqué, données reconnues), la date où chaque page a été vue la première fois, les pages écartées (« Ce n’est pas moi ») et les comptes trouvés sont gardés dans `donnees.bin`, chiffré comme le reste (ADR 0003). Le texte complet des pages n’est jamais gardé. Un bouton des Réglages oublie ces résultats. Retirer une donnée du profil efface le bilan.
- **Nouveauté** : une page est nouvelle si aucune recherche précédente ne l’avait montrée. La première recherche n’en signale aucune.
- **Disparition** : seulement si la page n’existe plus (404 ou 410), ou si Reflet avait lu la donnée dans la page et ne l’y lit plus. Sinon, Reflet demande de vérifier.
- **Comptes oubliés** : Reflet demande à onze services, par leur interface publique sans clé, si un compte existe à chacun des pseudos du profil, et à Gravatar pour chaque adresse (empreinte SHA-256). Il ne garde que l’existence et l’adresse du profil, jamais le nom ni la description : le compte peut être celui d’un homonyme.
- **Contact d’un site** : Reflet lit au plus cinq pages du site (accueil, mentions légales, confidentialité, contact) et propose les adresses que l’éditeur y publie. L’utilisateur relit et envoie lui-même.
- **Veille hebdomadaire** : désactivée par défaut. Une tâche planifiée du compte Windows, sans droits, lance `reflet-app.exe --veille`, puis une notification sans donnée personnelle s’il y a du nouveau. Aucun processus ne reste en mémoire.

## Conséquences

- Avec la veille, le nom, la commune, les numéros, les adresses et les pseudos partent chaque semaine vers Firecrawl et les services interrogés. Le réglage le dit.
- Les pseudos partent vers onze hôtes de plus, tous dans la liste blanche.
- Une seule instance de Reflet écrit à la fois : un verrou sépare la fenêtre et la veille.
