# ADR 0002 : périmètre, soi-même et personnes morales

- Statut : **accepté** le 16 décembre 2026 (codé en 1.0.0). Modifié par les ADR 0004, 0005, 0007 (résultats gardés, comptes cherchés aux pseudos du profil) et 0009

## Contexte

Les techniques d’OSINT servent aussi bien à se protéger qu’à pister quelqu’un. Un outil où l’on tape le nom d’une personne pour rassembler son numéro, son adresse et ses comptes permet le harcèlement et le pistage, quelle que soit l’intention de celui qui l’utilise.

## Décision proposée

- **Volet Moi** : un seul profil, celui de l’utilisateur. Pas de second profil, pas d’import de listes, une vérification de fuite par adresse et par 24 h, aucune recherche de numéro de téléphone hors des numéros de votre profil (ADR 0004), aucune recherche de pseudos en série. Les recherches web partent du profil seul ; leurs résultats peuvent être lus, jamais enregistrés (ADR 0005).
- **Volet Entreprises et domaines** : sociétés, établissements, sites et domaines seulement. Les personnes physiques n’y apparaissent que telles que le registre officiel les publie (dirigeants, entrepreneur individuel), sans lien ni bouton pour les chercher ailleurs.
- Aucune fonction ne relie une personne physique à un numéro de téléphone, une adresse personnelle ou des comptes de réseaux sociaux.

## Conséquences

- Certaines fonctions des outils d’OSINT courants (recherche de pseudos sur des centaines de sites, annuaires inversés, agrégation de profils) sont volontairement absentes. Toute demande d’en ajouter repasse par un nouvel ADR.
