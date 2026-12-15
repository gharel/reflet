# 002 : Mon profil et fuites de données

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : savoir si ses adresses de courriel et ses mots de passe ont fuité, et quoi faire pour chaque fuite.

**Écrans**
- **Mon profil** : un seul profil, le vôtre. Prénom d’usage (pour l’affichage), adresses de courriel (5 au plus), pseudos (5 au plus), comptes utilisés (liste de services à cocher : Google, Microsoft, Apple, Facebook, Instagram, WhatsApp, LinkedIn, banque…). Un rappel fixe sous le formulaire : « Ces identifiants doivent être les vôtres. ».
- **Fuites de données** : bouton « Vérifier mes adresses » ; par fuite, le service, la date, les types de données exposées (mot de passe, téléphone, adresse…), la source ; un geste par fuite (« Changer le mot de passe de ce service », « Activer la double authentification », « Marquer comme traitée »).
- **Vérifier un mot de passe** : champ masqué, résultat « Trouvé dans N fuites » ou « Absent des fuites connues ».

**Règles**
- Adresses vérifiées une par une auprès de Have I Been Pwned avec la clé de l’utilisateur (spec 008) ; sans clé, le bouton ouvre la page de recherche du site dans le navigateur.
- Mot de passe : empreinte SHA-1 calculée sur l’ordinateur, seuls les 5 premiers caractères partent (API par plage), le mot de passe n’est jamais enregistré ni journalisé.
- Une adresse ajoutée au profil ne peut pas être vérifiée plus d’une fois par 24 h (au-delà : « Déjà vérifiée aujourd’hui »), pour ne pas servir d’outil de vérification en série.
- Aucun import de liste d’adresses, aucune vérification hors du profil.

**Données** : profil chiffré ; pour chaque fuite, nom, date, classes de données, date de vérification, état (à traiter, traitée).

**Critères d’acceptation**
- Tests du cœur avec des réponses enregistrées de l’API (aucun appel réel en intégration continue).
- Le journal des requêtes montre l’adresse vérifiée et jamais un mot de passe ni son empreinte complète.
- Une fuite marquée traitée reste dans l’historique, en « En ordre ».

**Hors champ** : vérification de numéros de téléphone (repris par la spec 010 pour vos propres numéros) ; recherche de pseudos sur des centaines de sites ; surveillance continue (spec 009).
