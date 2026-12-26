# Journal des versions

Ce qui change pour vous, version par version. Les versions sont publiées sur la page [Releases](https://github.com/gharel/reflet/releases) du dépôt.

## 2.7.1 (27 décembre 2026)

- **Mes demandes** : quand la page a disparu, Reflet ne propose plus de relance et ne compte plus la demande deux fois ; il reste à la marquer comme retirée.
- **Garder Windows à jour** : le geste tient en deux phrases ; les conditions d’inscription de Windows 10 sont à part.
- **Bilan enregistré** : le nom du fichier porte la date de votre ordinateur, plus celle de la veille le matin.
- **Page de présentation** : page « introuvable » en français, thème sombre respecté par les extensions du navigateur.
- **Sécurité** : Tauri 2.13 et `glib` 0.22, qui corrigent la faille signalée dans `glib` 0.18.
- **Journal des requêtes** : la recherche dans Leginova n’y laisse plus votre nom, seulement l’adresse du service.

## 2.7.0 (24 décembre 2026)

- **Notes de version** : un bouton dans les Réglages montre les nouveautés, version par version.
- **Retour d’une fiche** : « Rechercher », en haut d’une fiche d’entreprise ou de domaine, rouvre la dernière recherche et sa liste de résultats.
- **Noter une page** : Reflet demande avant de quitter un formulaire non enregistré.
- **Carte** : pour un numéro erroné, le bouton dit « Demander la correction », comme dans « Trouvé ».
- **Commune** : « Ce qui part, et vers qui » l’annonce désormais ; elle est envoyée avec votre nom au moteur de recherche.
- **Windows 10** : la fiche « Garder Windows à jour » dit comment recevoir les mises à jour de sécurité étendues jusqu’au 12 octobre 2027, en Europe et ailleurs.
- **Page de présentation** : le grand « Reflet » du bas ne recouvre plus les liens ; captures entières sur tablette ; images faites pour le téléphone.

## 2.6.3 (23 décembre 2026)

- **Sécurité** : le composant qui interroge les serveurs de noms (DNS) passe à une version corrigée. Rien ne change à l’écran.

## 2.6.2 (23 décembre 2026)

- **Hygiène numérique** : 47 fiches de plus sont vérifiées sur la source officielle et datées, soit 75 sur 77. Chacune mène à cette source.
- **Chemins corrigés** : Facebook et Instagram (« Espace Comptes »), TikTok, Snapchat, Android (« Localiser »), publicités d’Apple, applications associées à Google.
- **Phrase de passe** : sept mots au moins, comme le demande la CNIL, au lieu de quatre.

## 2.6.1 (16 décembre 2026)

- **Liens morts** : une page supprimée n’est plus proposée, même si le moteur de recherche en garde l’extrait.
- **Journal officiel de la Nouvelle-Calédonie** : les anciens liens du site Juridoc, fermé, mènent au même numéro sur Leginova.
- **Recherches en deux passes** : d’abord large, avec vos numéros et vos adresses avant les documents, puis plus précise sur les sites où vous apparaissez et sur le reste du web.
- **Annonces** : votre numéro est reconnu près de votre nom de famille ou d’un pseudo, même sans le prénom.
- **Adresse inconnue** : Reflet signale une adresse de courriel absente de votre profil publiée à côté de votre nom, sans la montrer.

## 2.6.0 (16 décembre 2026)

- **Profil** : le bouton « Enregistrer » reste visible, et Reflet demande avant de quitter une saisie non enregistrée.
- **Mes données exposées** : un sommaire, un filtre « À traiter » et moins de blocs ouverts. « Mes données » s’appelle « État par donnée ».
- **Accueil** : une seule liste « À faire », avec la tâche par laquelle commencer. La pastille du menu compte les mêmes pages.
- **Bilan** : les pages, les registres, les comptes trouvés et ce qui les relie y figurent.
- **Réglages** : rangés par usage, avec un bouton pour chercher une nouvelle version. Rien n’est cherché sans votre clic.
- **Premier lancement** : ce qui part, et vers qui, est dit en entier et ne se saute plus.
- **Journal** : des mots et des secondes à la place des codes.

## 2.5.0 (16 décembre 2026)

- **Registres d’entreprises** : « Tout vérifier » cherche aussi votre nom dans la Recherche d’entreprises, le BODACC et le RIDET, et montre ce qu’ils publient de vous. Un homonyme d’une autre année de naissance est écarté ; les démarches pour masquer ce qui peut l’être sont jointes.
- **Carte** : un nouvel onglet montre quelles pages relient vos données entre elles, comment on remonte d’un pseudo à votre numéro, et les trois pages à faire retirer en premier.
- **Photos** : Reflet compare les photos de vos comptes aux images des pages trouvées, sur votre ordinateur, et prépare la recherche par image. Avant une publication, il montre les données cachées d’un fichier (position, appareil, date) et en enregistre une copie nettoyée.

## 2.4.0 (16 décembre 2026)

- **Recherches dans votre navigateur** : une extension pour Chrome, Brave et Edge, désactivée par défaut, fait les recherches de Reflet dans Google, Bing, DuckDuckGo, Brave Search, Qwant et Ecosia, au choix. Reflet lit ensuite les pages et les PDF trouvés.
- Une recherche toutes les 20 à 40 secondes par moteur. Si un moteur demande un contrôle, Reflet vous prévient et ne le contourne pas.

## 2.3.5 (16 décembre 2026)

- **Journal officiel de la Nouvelle-Calédonie** : Reflet interroge directement Leginova à votre nom, puis vérifie chaque numéro trouvé.
- **Sites du territoire** : recherches réservées aux sites en `.nc` (ou `gouv.fr` en métropole), pour les pages et pour les PDF.
- **Bonne page** : un PDF s’ouvre à la page où vous figurez.

## 2.3.4 (16 décembre 2026)

- **Numéros** : reconnus dans toutes leurs écritures (`+687123456`, `00687…`, `12-34-56`, `12/34/56`, `123 456`, `+33 (0)6…`). Un numéro plus long qui contient le vôtre n’est plus confondu avec lui.
- **Numéro inconnu à côté de votre nom** : cherché dans toute la page ou tout le PDF, même si votre profil n’a aucun numéro. Il reste masqué ; Reflet donne la page à ouvrir et dit comment demander une correction.

## 2.3.3 (16 décembre 2026)

- **Plus de PDF** : Reflet les cherche à part, avec « Prénom Nom », « Nom Prénom », vos pseudos et votre commune, et ouvre ceux vers lesquels pointe une page qui vous cite.
- **PDF lourds** : lus jusqu’à 60 Mo au lieu de 12, avec une minute pour les télécharger.
- **PDF scannés**, ou dont le nom est réparti dans un tableau : listés « à vérifier » au lieu d’être écartés.
- **PDF seulement** : un bouton n’affiche que les documents.

## 2.3.2 (16 décembre 2026)

- **Mes données exposées** : les pages trouvées sont regroupées par domaine, dans une liste à déplier. Chaque domaine n’apparaît qu’une fois, avec son nombre de pages et ce qu’elles montrent ; ceux qui publient vos coordonnées sont ouverts d’emblée.

## 2.3.1 (16 décembre 2026)

Une recherche plus complète.

- **Limite du jour dite en clair** : quand le moteur gratuit s’arrête, l’écran affiche « Recherche incomplète » et n’écrit plus « Rien trouvé ». La vérification suivante reprend par les recherches qui restent, et les résultats s’additionnent.
- **Plus de résultats** : 30 au lieu de 10 pour votre nom, et pour chaque recherche si vous avez une clé Firecrawl ; « Nom Prénom » cherché comme « Prénom Nom », une recherche sur Facebook, LinkedIn et Instagram, et jusqu’à 200 pages lues au lieu de 60.
- **Pages à vérifier** : une page trouvée mais que Reflet ne peut pas lire, souvent un réseau social, s’affiche au lieu d’être écartée en silence.
- Les pages qui citent seulement votre nom ne sont plus repliées.
- « Jean-Paul » et « Jean Paul » sont reconnus comme le même prénom.

## 2.3.0 (16 décembre 2026)

Un clic, un bilan (specs 012 à 014, ADR 0007).

- **Tout vérifier** : un seul bouton, sur l’accueil, cherche dans les fuites et sur le web, lit les pages, cherche de vieux comptes et relit vos demandes. La progression s’affiche, vous pouvez changer d’écran ou arrêter en gardant ce qui est trouvé.
- **Nouveautés** : Reflet garde maintenant, chiffrés sur votre ordinateur, les résultats d’une vérification à l’autre. Ce qui est apparu depuis porte la mention « Nouveau ». Le texte complet des pages n’est jamais gardé, et « Oublier ces résultats » efface tout.
- **Mes données exposées** réunit l’ancien écran « Ce que le web montre », en trois onglets : Trouvé, Mes demandes, Mes données. L’état de chaque donnée se calcule seul.
- **Ce n’est pas moi** : écarte un homonyme, et le remet si besoin.
- **Retrait assisté** : Reflet cherche l’adresse à qui écrire dans les mentions légales du site et ouvre votre messagerie avec le courrier rempli. Plusieurs pages d’un même site font un seul courrier. Vous relisez et vous envoyez.
- **Suivi des demandes** : chaque vérification relit les pages et signale celles où vos données ont disparu. Après un mois sans réponse, la relance est prête, puis la plainte à la CNIL.
- **PDF** : les documents trouvés sont lus, pas seulement leur extrait.
- **Vieux comptes** : Reflet cherche si un compte existe à vos pseudos sur 11 services publics, et sur Gravatar pour vos adresses.
- **Vérification hebdomadaire**, désactivée par défaut : une tâche planifiée de Windows, et une notification seulement s’il y a du nouveau.
- **Corrigé** : la date d’un premier courrier est celle du jour ; les champs du profil sont alignés ; le premier lancement mène au profil.

## 2.2.1 (16 décembre 2026)

- **Fuites de données** : un bouton « Copier » à côté de chacune de vos adresses.

## 2.2.0 (16 décembre 2026)

Reflet cherche à votre place, gratuitement et sans clé (spec 011, ADR 0005 et 0006).

- **Recherche automatique** : un bouton lance toutes les recherches de votre profil (nom, numéros, adresses, pseudos, documents), lit chaque page trouvée et montre celles qui exposent vos coordonnées, les plus graves d’abord. Rien n’est enregistré : le bilan disparaît à la fermeture. Le moteur est Firecrawl, sans compte, dans une limite par jour.
- **Demander le retrait** ou la correction d’une page trouvée en un clic : la page rejoint vos demandes et le courrier s’ouvre, rempli.
- **Fuites de données** : vos adresses se vérifient d’un clic, sans abonnement, auprès de XposedOrNot et de LeakCheck. Have I Been Pwned ne sert plus que pour les mots de passe (gratuit, seuls 5 caractères de l’empreinte partent).
- **Corrigé** : l’écran Hygiène numérique ne s’affichait pas dans l’application (« Cannot read properties of undefined »). Le même défaut empêchait de préparer un courrier.

## 2.1.1 (16 décembre 2026)

Démarches de « Mes données exposées » vérifiées sur les sources officielles.

- **Démarchage téléphonique** : Bloctel n’existe plus depuis le 11 août 2026. En métropole, un professionnel doit désormais avoir votre accord avant de vous appeler ; Reflet indique où signaler un appel (SignalConso, 33700). En Nouvelle-Calédonie, aucun dispositif local n’a été trouvé.
- **Liste rouge de l’OPT** : ce qu’elle masque (annuaire papier, 1012.nc, renseignements), la liste corail pour une ligne fixe, et comment la demander au service clientèle.
- **Liste rouge en métropole** : la liste orange n’est plus citée par la CNIL ; Reflet renvoie à la liste rouge de l’opérateur et à la liste anti-annuaire inversé.
- **Pièce d’identité, coordonnées bancaires, aide** : étapes reprises des fiches de service-public.gouv.fr, de la CNIL et de 17Cyber, avec leur date de lecture.

## 2.1.0 (16 décembre 2026)

Vos données exposées (spec 010).

- **Mes données exposées**, nouvel écran du volet Moi : chacune de vos données (nom, numéros, adresses, date de naissance, adresse postale) avec son état, « À vérifier », « Exposée » ou « Rien trouvé ». Les adresses touchées par une fuite passent seules à « Exposée ».
- **Recherches guidées** qui associent votre nom à chacun de vos numéros, sous toutes ses écritures (`+687 12 34 56`, `12.34.56`, `06 12 34 56 78`…), et à vos adresses de courriel ; votre nom avec « tél » ou un indicatif pour trouver un numéro inconnu publié à côté ; votre nom dans des PDF et des tableurs ; votre fiche dans l’annuaire (1012.nc ou PagesBlanches). Tout s’ouvre dans votre navigateur.
- **Mon profil** : une rubrique « Données à surveiller » (autres écritures du nom, 5 numéros, date de naissance, adresse postale). Chaque numéro a sa nature : le vôtre, un ancien, ou un numéro erroné publié à côté de votre nom. La date de naissance et l’adresse postale ne partent jamais nulle part.
- **Numéro erroné** : une page notée peut indiquer le numéro qu’elle publie ; un clic l’ajoute à votre profil pour le chercher ailleurs, et le nouveau courrier de rectification demande de le corriger ou de le retirer.
- **Effacer ou se protéger** : liste rouge et liste orange, Bloctel en métropole, gestes contre le transfert frauduleux de la ligne après une fuite, démarches pour une pièce d’identité ou des coordonnées bancaires exposées. Contenu à relire.
- Have I Been Pwned ne vérifie que les adresses de courriel : vos numéros ne partent vers aucune source.

## 2.0.0 (16 décembre 2026)

Passe sur l’ergonomie.

- **Hygiène numérique** : l’écran montre d’abord ce qui reste à faire, avec l’avancement global ; les fiches faites ou sans objet se masquent (« Toutes » les remontre). Marquer une fiche comme faite ouvre la suivante du même thème. La navigation compte les réglages restants.
- **Rechercher** : Reflet dit ce qu’il a reconnu pendant la frappe (RIDET, SIREN, domaine, courriel ou nom). Ctrl+K ou « / » ouvre la recherche depuis n’importe quel écran.
- **Fiche domaine** : un résumé « En bref » rassemble en tête les points à traiter et à surveiller de toutes les sources, avec des liens vers chaque partie.
- **Fiche entreprise** : copier le numéro, et vérifier en un geste le domaine du site de l’entreprise.
- **Fuites de données** : les fuites traitées se replient sous la liste ; un message clair quand il n’y a rien à traiter.
- **Mon profil** : « Modifications non enregistrées » tant que le profil n’est pas enregistré, puis les étapes suivantes.
- **Vérifier un courriel** : où trouver les en-têtes dans Outlook, Gmail et Thunderbird.
- Typographie française partout : espaces insécables avant « ? ! : ; » et dans les guillemets, y compris dans les données des sources.

## 1.0.0 (16 décembre 2026)

Première version.

- **Moi** : profil, fuites de données (Have I Been Pwned, avec votre clé), vérification d’un mot de passe par k-anonymat, recherches guidées, suivi des pages à faire retirer avec modèles de courrier (Nouvelle-Calédonie et métropole), parcours d’hygiène numérique en 77 fiches.
- **Entreprises et domaines** : recherche par nom, RIDET, SIREN, SIRET, site ou domaine ; fiche entreprise (RIDET, Recherche d’entreprises, BODACC) ; fiche domaine (RDAP ou WHOIS, DNS, hébergeur, certificats, site et mentions légales, domaines voisins) ; vérification d’un courriel par ses en-têtes.
- **Rapports** HTML à imprimer en PDF, journal des requêtes, export et import chiffrés, thème clair, sombre ou du système.
