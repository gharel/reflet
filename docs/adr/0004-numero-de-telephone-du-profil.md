# ADR 0004 : votre propre numéro de téléphone dans le volet Moi

- Statut : **accepté** le 16 décembre 2026 (codé en 2.1.0). Modifie l’ADR 0002 sur un point. Modifié par l’ADR 0005 : les numéros du profil partent vers le moteur de recherche avec le nom, et les résultats sont lus sans être enregistrés. Depuis l’ADR 0007, le bilan est gardé, chiffré.

## Contexte

L’ADR 0002 interdit toute recherche de numéro de téléphone et toute fonction qui relie une personne physique à un numéro. La demande de la spec 010 est légitime : savoir si son propre numéro a fuité ou s’il est publié à côté de son nom, pour le faire retirer. Le risque reste le même qu’en 0002 : qu’on saisisse le nom et le numéro de quelqu’un d’autre.

## Décision proposée

- Le profil (un seul, le vôtre) peut contenir jusqu’à 5 numéros de téléphone (le vôtre, un ancien, ou un numéro erroné publié à côté de votre nom), votre nom et prénom, votre commune, votre date de naissance et votre adresse postale.
- Un numéro du profil ne part vers aucune source : l’API de Have I Been Pwned ne cherche que des adresses de courriel (lu le 16 décembre 2026).
- Les recherches qui associent votre nom à ces données s’ouvrent dans le navigateur, sans collecte (comme la spec 004).
- Le profil se modifie librement, sans délai (demande de l’utilisateur du 16 décembre 2026 : un numéro erroné publié à côté de son nom doit pouvoir être trouvé, puis corrigé ou retiré).
- Toute recherche associe une donnée du profil au nom du profil, ou cherche le nom du profil avec des mots comme « tél » pour trouver un numéro inconnu publié à côté.
- Restent interdits : un annuaire inversé dans Reflet (trouver le titulaire d’un numéro), chercher le numéro ou l’adresse d’un tiers à partir de son nom, tout champ de recherche libre sur une personne, toute agrégation automatique de résultats.

## Conséquences

- L’ADR 0002 garde sa règle pour les tiers ; seule la phrase « aucune recherche de numéro de téléphone » devient « aucune recherche de numéro de téléphone hors des numéros de votre profil ».
- Reflet ne peut pas prouver qu’un numéro ou un nom est le vôtre. Les protections retenues : un seul profil, aucune recherche libre, aucune collecte ni agrégation des résultats, les recherches ouvertes dans le navigateur.
