# 003 : Parcours d’hygiène numérique

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : une liste claire de réglages à faire, compte par compte, avec le chemin exact dans chaque service, pour réduire son exposition et ses risques.

**Écrans**
- **Hygiène numérique** : des fiches regroupées en thèmes. Chaque fiche dit le risque en une phrase, le geste, le chemin (« Paramètres > Confidentialité > … »), un lien direct vers le réglage quand le service en offre un, et trois états : « Fait », « À faire », « Ne me concerne pas ».
- Thèmes du premier lot :
  - **Mots de passe** : gestionnaire de mots de passe, un mot de passe par service, phrase de passe pour la messagerie ;
  - **Double authentification** : messagerie, Google, Microsoft, Apple, Facebook, Instagram, WhatsApp (code PIN), banque ; application d’authentification plutôt que SMS ;
  - **Réseaux sociaux** : profil visible des amis seulement, liste d’amis masquée, numéro et adresse de courriel invisibles, recherche par numéro désactivée, publications passées limitées, identification sur les photos soumise à validation ;
  - **Téléphone et ordinateur** : mises à jour, verrouillage, sauvegarde, localisation des applis ;
  - **Courriels piégés** : reconnaître un hameçonnage, vérifier un expéditeur avec le volet Entreprises et domaines (lien vers la spec 006).
- Avancement par thème (« 7 sur 12 faits »), sans note globale ni classement.

**Règles**
- Les fiches sont écrites pour Reflet, en données (`catalogue/hygiene/*.toml` : id, thème, services, risque, geste, chemin, lien, date de vérification du chemin).
- Les services cochés dans le profil (spec 002) filtrent les fiches ; une fiche sans service coché passe en « Ne me concerne pas », réversible.
- Chaque chemin porte sa date de dernière vérification ; au-delà de 6 mois, la fiche affiche « Chemin à revérifier ».
- Tout texte nouveau est marqué « à relire » jusqu’à validation par l’utilisateur.

**Données** : état de chaque fiche et date du changement.

**Critères d’acceptation**
- 40 fiches au moins au premier lot, chacune avec un chemin vérifié à la main et daté.
- `copy-lint.mjs` du skill taste sans erreur sur les fiches.
- Un export « parcours vierge » imprimable sert de support en formation (spec 007).

**Hors champ** : modifier soi-même les réglages des services (Reflet guide, l’utilisateur agit) ; extension de navigateur.
