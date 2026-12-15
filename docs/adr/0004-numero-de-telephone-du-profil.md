# ADR 0004 : votre propre numéro de téléphone dans le volet Moi

- Statut : **à valider** (proposé le 16 décembre 2026, pour la spec 010). Modifie l’ADR 0002 sur un point.

## Contexte

L’ADR 0002 interdit toute recherche de numéro de téléphone et toute fonction qui relie une personne physique à un numéro. La demande de la spec 010 est légitime : savoir si son propre numéro a fuité ou s’il est publié à côté de son nom, pour le faire retirer. Le risque reste le même qu’en 0002 : qu’on saisisse le nom et le numéro de quelqu’un d’autre.

## Décision proposée

- Le profil (un seul, le vôtre) peut contenir jusqu’à 3 numéros de téléphone, votre nom et prénom, votre commune, votre date de naissance et votre adresse postale.
- Un numéro du profil peut être vérifié auprès de Have I Been Pwned, une fois par 24 h au plus, comme une adresse de courriel.
- Les recherches qui associent votre nom à ces données s’ouvrent dans le navigateur, sans collecte (comme la spec 004).
- Une donnée retirée du profil ne peut être remplacée qu’après 7 jours, pour empêcher la recherche en série.
- Restent interdits : chercher un numéro pour trouver son titulaire (annuaire inversé), chercher le numéro ou l’adresse d’un tiers à partir de son nom, tout champ de recherche libre sur une personne, toute agrégation automatique de résultats.

## Conséquences

- L’ADR 0002 garde sa règle pour les tiers ; seule la phrase « aucune recherche de numéro de téléphone » devient « aucune recherche de numéro de téléphone hors des numéros de votre profil ».
- Reflet ne peut pas prouver qu’un numéro est le vôtre : le délai de 7 jours, la limite d’une vérification par jour et l’absence de collecte rendent l’usage contre un tiers lent et sans résultat rassemblé, ce qui est la protection retenue.
