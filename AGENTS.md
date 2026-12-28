# AGENTS.md : Reflet (empreinte numérique, entreprises et domaines)

Consignes pour les agents de code et pour les humains qui travaillent sur ce dépôt. Le produit est décrit dans `docs/PLAN.md`, les fonctionnalités dans `docs/specs/`, les décisions dans `docs/adr/`.

## Projet

- Dépôt public `gharel/reflet`. Page de présentation : `site/`, publiée par GitHub Pages (gharel.github.io/reflet) à chaque push sur `main` qui la touche.
- Nom **Reflet**, icône n° 4 « silhouette au miroir », laiton (teinte 97).
- Contenu à relire : fiches d’hygiène (une date de vérification exige un lien, spec 021), cadre juridique NC (Légifrance), démarches de la spec 010 (`catalogue/demarches.toml` ; démarchage en Nouvelle-Calédonie non confirmé).

## Organisation

- `crates/reflet-core/` : cœur sans interface (sources, base chiffrée, liste blanche d’hôtes, journal des requêtes).
- `src-tauri/` : colle Tauri ; `hebdo.rs` (tâche planifiée, notification), `--veille`.
- `extension/` : extension compagnon Chrome, Brave et Edge (spec 018, ADR 0008), écrite dans `%APPDATA%\Reflet` par `navigateur.rs`.
- `src/` : interface Vite + TypeScript sans framework. `src/carte.ts` : liens entre les données (calcul pur). `src/api-simulee.ts` : faux cœur du mode essai, données fictives.
- `scripts/captures-site.mjs` : captures de la page de présentation, dont `site/img/tel` pour le téléphone.
- `src/notes.ts`, `src/styles/notes.css` et `src/styles/socle-shadcn.css` : copies de `../perso/socle` : ne pas les modifier ici ; toute évolution se fait là-bas, puis se recopie.

## Règles

- **Périmètre** (ADR 0002) : le volet Moi ne travaille que sur le profil de l’utilisateur ; le volet Entreprises et domaines ne cherche que des sociétés, des sites et des domaines. Jamais de recherche par nom d’une personne physique, jamais de numéro de téléphone ni d’adresse personnelle d’un tiers, même sur demande.
- **Sources** : publiques, listées dans `docs/PLAN.md` § 5, citées avec leur date de lecture. Lecture passive des sites (aucun balayage).
- **Liste blanche** : aucune requête hors liste, sauf le site analysé et les pages trouvées par la recherche automatique (ADR 0005 : numéros inconnus masqués, jamais un numéro sans le nom du profil ; ADR 0007 : le bilan est gardé chiffré, jamais le texte complet des pages).
- **Services** gratuits et sans clé (ADR 0006) : XposedOrNot et LeakCheck (fuites), Firecrawl (recherche), Pwned Passwords. Ne pas réintroduire un service payant ou à carte bancaire.
- **Secrets** : clés d’API dans le Gestionnaire d’identification de Windows ; mots de passe jamais enregistrés ni journalisés.
- **Design** : `../perso/design.md` (socle shadcn, Inter, une marque, sombre et clair). Rayons : ceux de ce fichier, jamais 999px.
- **Textes** : français, vouvoiement, casse de phrase, typographie française, pas d’emoji, pas de tiret cadratin ; règles de copie du skill taste. Tout contenu nouveau (fiches d’hygiène, modèles de courrier) est marqué « à relire ».
- **Version** : à chaque version publiée, ajouter son entrée en tête de `src/notes-version.ts` (notes montrées dans les Réglages, écrites pour l’utilisateur) et dans `CHANGELOG.md`.
- **Specs** : une fonctionnalité nouvelle = un fichier dans `docs/specs/`, validé avant le code ; statut en tête, mis à jour quand elle est codée.
- **Tests** : aucune requête réelle aux sources (réponses enregistrées).

## Vérifier

- `npm run build` (types puis interface ; la CI le lance avant les commandes cargo).
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `npm test` (tests unitaires de l’interface).
- `npm run test:ui` (Playwright et axe-core, avec le faux cœur).
- `npm run essai` : la fenêtre dans le navigateur, avec le faux cœur (http://localhost:1431).

Avant de dire « fini » : tests du cœur, Playwright et axe-core (960 et 1440 px, clair et sombre), journal des requêtes relu.
