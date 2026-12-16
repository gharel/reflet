# AGENTS.md : Reflet (empreinte numérique, entreprises et domaines)

Consignes pour les agents de code et pour les humains qui travaillent sur ce dépôt. Le produit est décrit dans `docs/PLAN.md`, les fonctionnalités dans `docs/specs/`, les décisions dans `docs/adr/`.

Les demandes explicites de l’utilisateur priment sur ce document.

## État du projet

Version 2.1.1 publiée le 16 décembre 2026, 2.2.0 prête et non publiée (1.0.0 et 2.0.0 le même jour) (dépôt `gharel/reflet`) : specs 001 à 008, 010 et 011 codées, ADR 0001 à 0006 acceptées. Page de présentation : `site/`, publiée par GitHub Pages (gharel.github.io/reflet). Nom **Reflet**, icône n° 4 « silhouette au miroir », laiton (teinte 97). Contenu à relire : 49 chemins de fiches d’hygiène non vérifiés, cadre juridique NC (Légifrance), démarches de la spec 010 (`catalogue/demarches.toml`, vérifiées le 16 décembre 2026 ; démarchage en Nouvelle-Calédonie non confirmé).

Services gratuits et sans clé (ADR 0006) : XposedOrNot et LeakCheck (fuites), Firecrawl (recherche), Pwned Passwords. Ne pas réintroduire un service payant ou à carte bancaire.

## Organisation prévue

```
crates/reflet-core/   Cœur sans interface : sources (rdap, dns, crtsh, ridet, sirene, bodacc, fuites, veille), liste blanche
                      d’hôtes, constats, base chiffrée, journal des requêtes
src-tauri/            Colle Tauri : commandes, événements
src/                  Interface Vite + TypeScript sans framework ; src/styles/socle-shadcn.css (copie exacte de perso/socle) ;
                      src/api-simulee.ts : faux cœur du mode essai (npm run essai), données fictives
tests-ui/             Playwright (muet) et axe-core
catalogue/hygiene/    Fiches du parcours d’hygiène (TOML)
docs/                 PLAN.md, specs/, adr/, identite/
scripts/              planche-icones.mjs
```

## Règles

- **Périmètre** (ADR 0002) : le volet Moi ne travaille que sur le profil de l’utilisateur ; le volet Entreprises et domaines ne cherche que des sociétés, des sites et des domaines. Jamais de recherche par nom d’une personne physique, jamais de numéro de téléphone ni d’adresse personnelle d’un tiers, même sur demande.
- **Sources** : publiques, listées dans `docs/PLAN.md` § 5, citées avec leur date de lecture. Lecture passive des sites (aucun balayage). Aucune requête hors liste blanche, sauf le site analysé et les pages trouvées par la recherche automatique (ADR 0005 : rien d’enregistré, numéros inconnus masqués, jamais un numéro sans le nom du profil).
- **Secrets** : clés d’API dans le Gestionnaire d’identification de Windows ; mots de passe jamais enregistrés ni journalisés.
- **Design** : `perso/design.md` (socle shadcn, Inter, une marque, sombre et clair, pastilles à rayon de 12 ou 16 px, jamais 999px).
- **Textes** : français, vouvoiement, casse de phrase, typographie française, pas d’emoji, pas de tiret cadratin ; règles de copie du skill taste. Tout contenu nouveau (fiches d’hygiène, modèles de courrier) est marqué « à relire ».
- **Specs** : une fonctionnalité nouvelle = un fichier dans `docs/specs/`, validé avant le code ; statut en tête, mis à jour quand elle est codée.
- **Tests muets** : Playwright Chromium avec `--mute-audio` ; aucune requête réelle aux sources dans les tests (réponses enregistrées).
- **Vérifier** avant de dire « fini » : tests du cœur, Playwright et axe-core (960 et 1440 px, clair et sombre), journal des requêtes relu.
