# 021 : Fiches vérifiées et page de présentation

Statut : **codée (2.6.2)**, demandée par l’utilisateur le 23 décembre 2026 (suites de l’audit)

**Constat** : 49 fiches d’hygiène sur 77 n’avaient pas de date de vérification. La page de présentation restait claire sur un système en sombre, cachait le nom « Reflet » sur un petit téléphone et montrait des captures trop petites pour être lues.

**Fiches**
- Chaque fiche a été relue face à la page d’aide ou de conseil officielle du service (CNIL, Cybermalveillance, MesServicesCyber, INC, Google, Apple, Microsoft, Meta, TikTok, Snapchat). Le lien de cette page figure dans la fiche.
- Une date veut dire « lu sur la source ce jour-là ». Une fiche datée a donc toujours un lien : un test le vérifie.
- Un geste ou un chemin qui ne correspondait plus à la source a été corrigé (« Espace Comptes » chez Meta, « Localiser » chez Google, sept mots pour une phrase de passe…).
- Restent sans date : `facebook-verrouiller-profil` (l’aide confirme l’option, réservée à certains pays, mais pas le chemin) et `photos-metadonnees-localisation` (aucune page de Microsoft trouvée pour la commande de Windows).

**Page de présentation**
- Sombre selon le système, avec les captures sombres.
- Le nom reste dans l’en-tête à toutes les largeurs ; sous 360 px, le bouton d’envoi passe dans le menu.
- Chaque capture s’agrandit au clic ou au clavier ; Échap, la croix ou le fond la ferment. Sur un téléphone, elle garde une taille lisible et se fait glisser.

**Dépôt** : recherche de secrets à chaque poussée (`.github/workflows/secrets.yml`).

**Critères** : test du cœur sur les dates et les sources, `tests-ui/site.spec.ts` pour la page.

**Non vérifié** : les chemins ont été lus dans les pages d’aide, pas suivis dans chaque application avec un vrai compte.
