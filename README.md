# Reflet

**Votre empreinte numérique, les entreprises et les domaines.** Reflet montre ce que le web renvoie, sous deux angles :

- **Moi** : vos adresses de courriel dans les fuites de données connues, ce qu’un inconnu trouve en tapant votre nom ou vos pseudos, et un parcours de réglages pour réduire votre exposition, compte par compte ;
- **Entreprises et domaines** : qui se cache derrière une société, un site ou l’expéditeur d’un courriel, avant de signer ou de payer, en Nouvelle-Calédonie (RIDET) comme en France (SIRENE, BODACC).

Windows 11 x64. Licence MIT. Présentation : [gharel.github.io/reflet](https://gharel.github.io/reflet/).

## Fonctions

- **Mon profil** : vos prénom, nom, commune, jusqu’à 5 adresses de courriel et 5 pseudos, les services que vous utilisez, et vos données à surveiller (autres écritures du nom, 5 numéros de téléphone, date de naissance, adresse postale). Un seul profil, le vôtre.
- **Fuites de données** : vérification de vos adresses auprès de XposedOrNot et de LeakCheck, gratuitement et sans clé, une fois par jour au plus ; pour chaque fuite, ce qui a fuité et que faire. Vérification d’un mot de passe par k-anonymat : seuls les 5 premiers caractères de son empreinte partent.
- **Tout vérifier** : un bouton cherche votre profil dans les fuites et sur le web (Firecrawl, gratuit, sans compte, limité par jour), lit les pages et les PDF trouvés, cherche de vieux comptes à vos pseudos et relit vos demandes de retrait. Ce qui est nouveau depuis la dernière fois est signalé. En option, une fois par semaine avec une notification Windows.
- **Mes données exposées** : les pages qui montrent vos coordonnées, l’état de chacune de vos données, et les démarches pour effacer ou se protéger (liste rouge, rectification d’un numéro erroné, fuite, pièce d’identité, coordonnées bancaires).
- **Mes demandes** : Reflet trouve à qui écrire dans les mentions légales du site et remplit le courrier (retrait, correction, déréférencement, relance), adapté à la Nouvelle-Calédonie ou à la métropole ; vous l’envoyez depuis votre messagerie.
- **Hygiène numérique** : 77 fiches en 6 thèmes (mots de passe, double authentification, confidentialité des comptes, appareils, arnaques, traces en ligne), filtrées par les services cochés. Chaque fiche dit le risque, le geste et le chemin dans les menus. Ni note ni score.
- **Fiche entreprise** : par nom, RIDET, SIREN ou SIRET ; identité, forme, activité, établissements, dirigeants tels que le registre les publie, annonces légales, et des constats (fermée, très récente, procédure collective…).
- **Fiche domaine et site** : enregistrement (RDAP ou WHOIS, `.nc` compris), DNS et messagerie (SPF, DMARC), hébergeur, historique des certificats, lecture du site et de ses mentions légales (avec lien vers la fiche de l’entreprise citée), domaines voisins enregistrés.
- **Vérifier un courriel** : une adresse, ou les en-têtes d’un message, pour lire l’expéditeur réel, la réponse détournée et l’authentification (SPF, DKIM, DMARC).
- **Rapports** : une page HTML autonome, à imprimer ou enregistrer en PDF, qui cite ses sources et leurs dates ; les adresses y sont masquées.
- **Journal des requêtes** : chaque requête sortie de Reflet, sans les clés.
- **Raccourci** : Ctrl+K (ou « / ») ouvre la recherche d’entreprise ou de domaine depuis n’importe quel écran.

## Limites que Reflet s’impose

- **Jamais de recherche sur une autre personne.** Le volet Moi ne travaille que sur votre profil ; le volet Entreprises ne cherche que des sociétés, des sites et des domaines. Reflet ne retrouve ni numéro de téléphone, ni adresse personnelle, ni compte de réseau social d’un tiers, même sur demande (ADR 0002).
- **Sources publiques seulement**, et une liste blanche d’hôtes : toute autre requête est refusée, sauf le site que vous analysez et les pages trouvées par la vérification. Lecture passive des sites, aucun balayage.
- **Vos résultats restent sur cet ordinateur**, chiffrés (AES-256-GCM) dans `%APPDATA%\Reflet` ; la clé de chiffrement et votre éventuelle clé Firecrawl sont dans le Gestionnaire d’identification de Windows. Aucune télémétrie. Une vérification envoie votre nom, votre commune, vos numéros, vos adresses de courriel et vos pseudos au moteur de recherche Firecrawl (États-Unis), et chaque source reçoit ce qu’elle doit chercher. Les mots de passe ne sont ni enregistrés ni journalisés.

## Sources

| Source | Pour |
| --- | --- |
| Firecrawl, puis les pages trouvées | Recherche à partir de votre profil |
| Google, Bing, DuckDuckGo, Brave Search, Qwant, Ecosia | Les mêmes recherches, dans votre navigateur, par une extension désactivée par défaut |
| Leginova | Journal officiel de la Nouvelle-Calédonie, à votre nom |
| GitHub, GitLab, Codeberg, Docker Hub, Bluesky, Mastodon, Lichess, Chess.com, Scratch, Wikipédia, Hacker News, Gravatar | Existence d’un compte à vos pseudos ou à vos adresses |
| Recherche d’entreprises, BODACC, RIDET | Ce que les registres publient à votre nom |
| Photos publiques de vos comptes, images des pages trouvées | Copies de vos photos, comparées sur votre ordinateur |
| RIDET, données ouvertes de l’ISEE (data.gouv.nc) | Entreprises et établissements actifs de Nouvelle-Calédonie |
| Recherche d’entreprises (recherche-entreprises.api.gouv.fr) | Entreprises françaises (SIRENE, RNE) |
| BODACC (bodacc-datadila.opendatasoft.com) | Annonces légales |
| RDAP (amorçage IANA), WHOIS (whois.nc…) | Enregistrement des domaines |
| DNS, rdap.org | Serveurs, messagerie, hébergeur |
| crt.sh | Historique des certificats |
| XposedOrNot, LeakCheck | Fuites de données |
| Pwned Passwords (Have I Been Pwned) | Mots de passe exposés |

## Installer

Téléchargez la dernière version sur la page [Releases](https://github.com/gharel/reflet/releases) :

- `Reflet_<version>_x64-setup.exe` : l’installateur, pour votre compte seulement, sans droits administrateur ;
- `Reflet_<version>_x64.exe` : l’exécutable portable.

Reflet n’est pas encore signé : Windows SmartScreen affiche « Windows a protégé votre ordinateur ». Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.

## Développer

```powershell
npm ci
npm run tauri dev      # la fenêtre avec le vrai cœur
npm run essai          # la fenêtre dans un navigateur, faux cœur et données fictives
cargo test --workspace # le cœur, sans requête aux sources
npm test               # tests unitaires de l’interface
npm run test:ui        # Playwright (muet) et axe-core, 960 et 1440 px, clair et sombre
```

Le produit est décrit dans [`docs/PLAN.md`](docs/PLAN.md), les fonctionnalités dans [`docs/specs/`](docs/specs/), les décisions dans [`docs/adr/`](docs/adr/).

## Technologies

- Langages : Rust, TypeScript, JavaScript (extension)
- Interface : Tauri, HTML et CSS sans framework
- Autres : Extension de navigateur
- Outils : Cargo, Vite, Vitest, Playwright

## À relire

Les fiches d’hygiène, les modèles de courrier et les recours sont du contenu nouveau, marqué « à relire » dans l’appli : 2 des 77 fiches restent à vérifier sur leur source, et le cadre juridique en Nouvelle-Calédonie est à confirmer sur Légifrance.
