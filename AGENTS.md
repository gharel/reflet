# AGENTS.md : Reflet (empreinte numérique, entreprises et domaines)

Consignes pour les agents de code et pour les humains qui travaillent sur ce dépôt. Le produit est décrit dans `docs/PLAN.md`, les fonctionnalités dans `docs/specs/`, les décisions dans `docs/adr/`.

Les demandes explicites de l’utilisateur priment sur ce document.

## État du projet

Version 2.7.1 publiée le 27 décembre 2026 (2.7.0 le 24 ; 2.6.2 et 2.6.3 le 23 ; 1.0.0 et 2.0.0 le 16 décembre) (dépôt `gharel/reflet`) : specs 001 à 008 et 010 à 022 codées (012 à 014 en 2.3.0, 018 en 2.4.0, 015 à 017 en 2.5.0, 019 en 2.6.0, 020 en 2.6.1, 021 en 2.6.2, 022 en 2.7.0), ADR 0001 à 0009 acceptées. Page de présentation : `site/`, publiée par GitHub Pages (gharel.github.io/reflet). Nom **Reflet**, icône n° 4 « silhouette au miroir », laiton (teinte 97). Contenu à relire : fiches d’hygiène (75 sur 77 vérifiées sur leur source ; une date exige un lien, spec 021), cadre juridique NC (Légifrance), démarches de la spec 010 (`catalogue/demarches.toml`, vérifiées le 16 décembre 2026 ; démarchage en Nouvelle-Calédonie non confirmé).

Services gratuits et sans clé (ADR 0006) : XposedOrNot et LeakCheck (fuites), Firecrawl (recherche), Pwned Passwords. Ne pas réintroduire un service payant ou à carte bancaire.

## Organisation

```
crates/reflet-core/   Cœur sans interface : sources (domaine : RDAP, DNS, crt.sh ; entreprise : RIDET, SIRENE, BODACC ; fuites, veille, comptes, registres, photos, contact, demandes), mémoire des
                      recherches (memoire), suivi et arrêt (suivi), liste blanche
                      d’hôtes, constats, base chiffrée, journal des requêtes
src-tauri/            Colle Tauri : commandes, événements ; hebdo.rs (tâche planifiée, notification), `--veille`
extension/            Extension compagnon Chrome, Brave et Edge (spec 018, ADR 0008) ; écrite dans %APPDATA%\Reflet par navigateur.rs
src/                  Interface Vite + TypeScript sans framework ; src/styles/socle-shadcn.css (copie exacte de perso/socle) ;
                      src/carte.ts : liens entre les données (calcul pur) ; src/api-simulee.ts : faux cœur du mode essai (npm run essai), données fictives
tests-ui/             Playwright (muet) et axe-core ; site.spec.ts : la page de présentation
catalogue/hygiene/    Fiches du parcours d’hygiène (TOML)
docs/                 PLAN.md, specs/, adr/, identite/
scripts/              planche-icones.mjs, captures-site.mjs (captures de la page, dont site/img/tel pour le téléphone)
```

## Règles

- **Périmètre** (ADR 0002) : le volet Moi ne travaille que sur le profil de l’utilisateur ; le volet Entreprises et domaines ne cherche que des sociétés, des sites et des domaines. Jamais de recherche par nom d’une personne physique, jamais de numéro de téléphone ni d’adresse personnelle d’un tiers, même sur demande.
- **Sources** : publiques, listées dans `docs/PLAN.md` § 5, citées avec leur date de lecture. Lecture passive des sites (aucun balayage). Aucune requête hors liste blanche, sauf le site analysé et les pages trouvées par la recherche automatique (ADR 0005 : numéros inconnus masqués, jamais un numéro sans le nom du profil ; ADR 0007 : le bilan est gardé chiffré, jamais le texte complet des pages).
- **Secrets** : clés d’API dans le Gestionnaire d’identification de Windows ; mots de passe jamais enregistrés ni journalisés.
- **Design** : `perso/design.md` (socle shadcn, Inter, une marque, sombre et clair, pastilles à rayon de 12 ou 16 px, jamais 999px).
- **Textes** : français, vouvoiement, casse de phrase, typographie française, pas d’emoji, pas de tiret cadratin ; règles de copie du skill taste. Tout contenu nouveau (fiches d’hygiène, modèles de courrier) est marqué « à relire ».
- **Version** : à chaque version publiée, ajouter son entrée en tête de `src/notes-version.ts` (notes montrées dans les Réglages, écrites pour l’utilisateur) et dans `CHANGELOG.md` ; `src/notes.ts` et `src/styles/notes.css` sont des copies exactes de `perso/socle`.
- **Specs** : une fonctionnalité nouvelle = un fichier dans `docs/specs/`, validé avant le code ; statut en tête, mis à jour quand elle est codée.
- **Tests muets** : Playwright Chromium avec `--mute-audio` ; aucune requête réelle aux sources dans les tests (réponses enregistrées).
- **Vérifier** avant de dire « fini » : tests du cœur, Playwright et axe-core (960 et 1440 px, clair et sombre), journal des requêtes relu.
