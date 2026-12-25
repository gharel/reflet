# Reflet : plan et spécifications

Logiciel Windows pour **voir ce que le web montre** sous deux angles :

- **Moi** : votre propre empreinte numérique (fuites de données, comptes, ce qu’un moteur de recherche renvoie sur vous) et un parcours d’hygiène numérique pour la réduire ;
- **Entreprises et domaines** : qui se cache derrière une société, un site ou un nom de domaine, avant de signer, de payer ou de répondre à un courriel.

En français, sans compte, sans pub, gratuit ; les résultats restent sur l’ordinateur.

Référence produit. Fonctionnalités détaillées dans `docs/specs/` (une par fichier, validée avant le code), décisions dans `docs/adr/`. Analyse des outils existants à venir dans `docs/BENCHMARK.md`.

## 1. Pour qui, pour quoi

- **Qui** : un particulier, un indépendant ou une petite structure en Nouvelle-Calédonie ou en métropole ; un formateur qui montre l’hygiène numérique en séance.
- **Le besoin, côté Moi** : savoir si son adresse ou ses mots de passe ont fuité, savoir ce qu’un inconnu trouve en tapant son nom, et suivre une liste claire de réglages pour fermer les volets.
- **Le besoin, côté Entreprises** : vérifier en une minute qu’une société existe, est active, possède bien le site qui la représente, et que ce site ou ce domaine n’est pas un piège (domaine créé la semaine dernière, pas de SPF ni de DMARC, certificat récent sur un nom proche d’une marque).
- **Ce qui manque ailleurs** (à confirmer au benchmark) : les outils d’OSINT sont en anglais, en ligne de commande, et mélangent la recherche sur soi et la recherche sur autrui ; les vérifications d’entreprise ignorent le RIDET calédonien ; personne ne relie fiche d’entreprise, domaine et mentions légales dans un seul écran.

## 2. Principes

1. **Soi-même et les personnes morales, jamais autrui.** Le volet Moi ne travaille que sur un seul profil, le vôtre. Le volet Entreprises ne cherche que des sociétés, des établissements, des sites et des domaines. Aucune recherche par nom et prénom d’un tiers, aucun regroupement de numéros de téléphone ou d’adresses de particuliers (ADR 0002).
2. **Sources publiques et officielles, citées.** Chaque information affiche sa source, sa date de lecture et un lien vers l’original. Aucun chiffre inventé, aucune note globale opaque.
3. **Réduire, pas seulement constater.** Chaque constat du volet Moi débouche sur un geste : changer un mot de passe, activer la double authentification, demander un retrait.
4. **Local.** Résultats et profil chiffrés sur l’ordinateur, clés d’API dans le Gestionnaire d’identification de Windows, journal des requêtes envoyées consultable. Reflet n’a pas de serveur.
5. **Sobre.** Socle shadcn des applis perso (`perso/design.md`), une couleur de marque, sombre et clair.

## 3. Identité (validée le 15 déc. 2026)

| Élément | Valeur |
|---|---|
| Nom | **Reflet**, choisi par l’utilisateur le 15 déc. 2026 : ce que le web renvoie de vous, ou d’une entreprise. Aucun outil homonyme trouvé dans ce domaine. Autres candidats : Sillage (une appli mobile du même nom existe), Volet, Trace ; pour le volet Entreprises seul : Enseigne, Sonde, Façade, Registre. Un seul logiciel pour les deux volets, à la demande de l’utilisateur |
| Dossier, dépôt | `www/reflet`, `gharel/reflet` (public, MIT) |
| Icône | n° 4 « silhouette au miroir » (`docs/identite/04-silhouette-au-miroir.svg`, à copier dans `perso/socle/icones/reflet.svg` au premier lot) : un miroir ovale blanc, une silhouette pleine à l’intérieur |
| Marque | laiton, teinte 97, validée : `--marque: oklch(0.5 0.103 97)` (#746300), `--marque-sombre: oklch(0.8 0.14 97)` (#d7bd44) |
| Police | Inter (socle) |

Écart à `perso/design.md` § 3.2 : aucune teinte libre n’est à 25° de toutes les autres hors du violet interdit. 97 est à 22° de Verdict (ambre, 75) et de Clean (olive, 120) ; il s’en distingue par un jaune laiton plus franc. Le tableau des teintes de `perso/design.md` est à compléter au premier lot.

**Couleurs de données** : les niveaux de constat. « À traiter » (`--destructive`), « À surveiller » (`--warning`), « En ordre » (`--success`), toujours avec le libellé et une icône.

## 4. Navigation et écrans

Barre latérale de 240 px (logiciel de bureau, fenêtre de 960 px au moins) :

| Section | Écrans | Spec |
|---|---|---|
| **Accueil** | Les deux volets, ce qui reste à faire, dernières vérifications | 001 |
| **Moi** | Mon profil, Fuites de données, Mes données exposées, Hygiène numérique | 002, 003, 010 à 014 |
| **Entreprises et domaines** | Recherche, Fiche entreprise, Fiche domaine et site, Historique | 005, 006 |
| **Rapports** | Exporter un bilan ou une fiche | 007 |
| Réglages (icône dans l’en-tête) | Clés d’API, données, journal des requêtes, thème | 008 |

## 5. Sources

| Volet | Source | Accès | Coût |
|---|---|---|---|
| Moi | XposedOrNot et LeakCheck, fuites par adresse (ADR 0006) | API sans clé | gratuits |
| Moi | Pwned Passwords | API par plage (k-anonymat : seuls 5 caractères de l’empreinte SHA-1 partent) | gratuite |
| Moi | Leginova : recherche du Journal officiel NC, au nom du profil | `leginova.gouv.nc/api/recherche`, sans clé ; `llms.txt` et `robots.txt` lus le 16 décembre 2026 | gratuit |
| Moi | Google, Bing, DuckDuckGo, Brave Search, Qwant, Ecosia : les recherches du profil (ADR 0008) | extension compagnon, dans le navigateur de l’utilisateur, désactivée par défaut | gratuit |
| Moi | Firecrawl, puis une lecture de chaque page trouvée (ADR 0005 et 0006) | API sans compte, limitée par jour ; clé gratuite facultative | gratuit |
| Moi | Comptes publics par pseudo : GitHub, GitLab, Codeberg, Docker Hub, Bluesky, Mastodon, Lichess, Chess.com, Scratch, Wikipédia, Hacker News ; Gravatar par empreinte (ADR 0007) | API sans clé | gratuits |
| Moi | Recherche d’entreprises, BODACC et RIDET, au prénom et au nom du profil (ADR 0009) | API sans clé | gratuits |
| Moi | Photos publiques de ces comptes et images des pages trouvées, comparées sur l’ordinateur (ADR 0009) | lecture directe, au clic | gratuit |
| Moi | Moteurs de recherche, recherche d’images inversée, outil « Résultats vous concernant » de Google | liens préparés ouverts dans le navigateur de l’utilisateur | gratuit |
| Entreprises | RIDET (ISEE, données ouvertes de Nouvelle-Calédonie) | API Opendatasoft de data.gouv.nc (à confirmer) | gratuite |
| Entreprises | Recherche d’entreprises (État, SIRENE et RNE) | `recherche-entreprises.api.gouv.fr` | gratuite |
| Entreprises | BODACC (annonces légales, procédures collectives) | API de la DILA | gratuite |
| Domaines | RDAP, WHOIS en repli (`.nc` : registre de l’OPT-NC, accès à confirmer) | requête directe | gratuit |
| Domaines | DNS (A, AAAA, MX, NS, TXT, SPF, DMARC, CAA) | résolveur du système (DNS sur HTTPS prévu en option, non codé à ce jour) | gratuit |
| Domaines | Transparence des certificats | crt.sh | gratuit |
| Sites | Page d’accueil et mentions légales, en-têtes HTTP, certificat TLS | une requête GET, comme un navigateur | gratuit |

## 6. Lots

Plan d’origine. La liste à jour des fonctionnalités et de leurs versions est dans [`specs/README.md`](specs/README.md).

| Lot | Contenu | Specs |
|---|---|---|
| **0** | Benchmark, maquette HTML, `AGENTS.md`, ADR, validation | |
| **1** | Coque, Réglages et journal des requêtes, volet Entreprises et domaines | 001, 005, 006, 008 |
| **2** | Volet Moi : profil, fuites, parcours d’hygiène | 002, 003 |
| **3** | Ce que le web montre et demandes de retrait, rapports | 004, 007 |
| **5** | Tout vérifier, retrait assisté, vérification hebdomadaire | 012, 013, 014 |
| Plus tard | Surveillance (domaine ou certificat qui expire), macOS | 009 |

## 7. Pile (ADR 0001, acceptée)

Tauri 2, cœur en Rust (`crates/reflet-core`, testable seul), interface Vite + TypeScript sans framework avec le socle commun, comme Clean. Un logiciel de bureau plutôt qu’une appli web installable : la plupart des sources refusent les requêtes d’une page web (CORS), et les clés d’API doivent rester hors du navigateur.

## 8. Décisions du 15 décembre 2026

L’utilisateur a validé : un seul logiciel pour les deux volets, nom Reflet, icône n° 4, laiton teinte 97. Depuis, les specs 001 à 008 et les ADR 0001 à 0003 ont été validées et codées (1.0.0) ; la spec 009 reste une idée.
