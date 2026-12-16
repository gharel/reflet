# 013 : Retrait assisté

Statut : codée (2.3.0), demandée par l’utilisateur le 16 décembre 2026. Dépend de l’ADR 0007.

**Objectif** : du courrier rempli au courrier envoyé, sans chercher l’adresse.

- « Trouver le contact » lit les pages de contact du site et propose au plus trois adresses, ou le formulaire.
- « Ouvrir dans ma messagerie » prépare le message. Au-delà de 1 900 caractères, limite prudente pour un lien `mailto:` sous Windows, le corps est copié dans le presse-papiers et l’utilisateur le colle.
- « Je l’ai envoyé » date la demande ; après un mois, la relance est proposée, puis la CNIL.
- Les demandes d’un même site, au même état et au même souhait, partagent un courrier.
- Chaque vérification relit les pages des demandes ouvertes : encore visibles, disparues, à vérifier, illisibles. L’utilisateur confirme « Retirée ».

**Critères** : jamais d’envoi automatique ; l’adresse d’un hébergeur n’est pas proposée (test du cœur) ; une page jamais lue avec la donnée n’est pas dite disparue (test du cœur).
