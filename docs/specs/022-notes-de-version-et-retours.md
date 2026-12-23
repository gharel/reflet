# 022 : Notes de version et retours d’usage

Statut : **codée (2.7.0)**, validée par l’utilisateur le 23 décembre 2026 (tous les points de l’analyse UX)

**Notes de version** : bouton dans les Réglages, carte « Version de Reflet ». Fenêtre commune des applis (`perso/socle/notes.ts` et `notes.css`, copies exactes), dernière version en tête ; contenu dans `src/notes-version.ts`.

**Appli**
- Le lien « Rechercher » d’une fiche entreprise ou domaine revient à la dernière recherche par nom, avec sa liste (gardée en mémoire ; redemandée si une source était en panne).
- « Noter une page » : une saisie non enregistrée demande « Quitter sans enregistrer ? ».
- Carte : « Demander la correction » pour une page qui publie un numéro erroné.
- La commune, envoyée avec le nom au moteur de recherche, est annoncée partout où l’on dit ce qui part.
- Fiche « Garder Windows à jour » : mises à jour de sécurité étendues de Windows 10, conditions différentes dans l’Espace économique européen et ailleurs. Lues le 24 décembre 2026 sur microsoft.com/fr-fr/windows/extended-security-updates (Europe) et microsoft.com/en-us/windows/extended-security-updates (ailleurs).

**Page de présentation** : grand mot du pied au-dessus des liens ; cartes « courriels » empilées de 640 à 1023 px ; captures propres au téléphone (`site/img/tel`, contenu seul) ; « douze sites à profils publics ».

**Critères** : `tests-ui/fenetre.spec.ts`, `tests-ui/site.spec.ts`, `src/notes-version.test.ts`.

**Non vérifié** : les conditions Windows 10 n’ont pas été essayées sur un PC ; Microsoft les présente selon la région d’où la page est lue.
