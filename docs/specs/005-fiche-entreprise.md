# 005 : Fiche entreprise

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : vérifier en une minute qu’une société existe, qu’elle est active, et ce que les registres publics en disent.

**Écrans**
- **Recherche** : un champ qui reconnaît un numéro RIDET (7 chiffres, établissement sur 3 de plus), un SIREN (9 chiffres, clé de Luhn vérifiée), un SIRET (14), un nom de domaine ou une adresse de site (passe à la spec 006), ou un nom de société (recherche par dénomination, NC et France).
- **Fiche entreprise** : dénomination, sigle et enseigne ; numéro ; forme juridique ; date de création ; état (active, radiée, en sommeil) avec la date ; activité (code NAF ou APE) ; siège et établissements ; effectif déclaré quand il existe ; dirigeants tels que le registre les publie ; annonces du BODACC (procédures collectives, radiation) pour une société française ; sites et domaines reliés (trouvés dans les mentions légales, spec 006).
- **Constats** en tête de fiche : « Radiée depuis le … », « Créée il y a moins de 6 mois », « Procédure collective en cours », « Le site ne cite pas ce numéro ».

**Règles**
- Sources : RIDET (données ouvertes de Nouvelle-Calédonie), Recherche d’entreprises de l’État, BODACC (`docs/PLAN.md` § 5). Chaque ligne affiche sa source et sa date de lecture.
- Les dirigeants s’affichent tels que publiés, sans bouton ni lien pour chercher la personne ailleurs (ADR 0002). Pour un entrepreneur individuel, l’adresse affichée est celle que le registre publie pour l’établissement, rien d’autre.
- Résultats gardés 7 jours ; « Relire les sources » force une nouvelle lecture.

**Données** : fiches lues (réponse brute et champs retenus), date de lecture, historique des recherches (supprimable).

**Critères d’acceptation**
- Validation des numéros testée (RIDET, SIREN, SIRET avec clé de Luhn, exception de La Poste).
- Tests du cœur sur des réponses enregistrées de chaque source ; une source en panne n’empêche pas l’affichage des autres (« RIDET indisponible, réessayer »).

**Hors champ** : bilans financiers et notes de solvabilité payantes ; avis de clients (aucune lecture de Google Maps ni de sites d’avis) ; recherche par nom de dirigeant.
