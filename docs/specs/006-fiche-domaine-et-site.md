# 006 : Fiche domaine et site

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : savoir si un domaine, un site ou l’expéditeur d’un courriel est digne de confiance, et à quelle entreprise il se rattache.

**Écrans**
- **Fiche domaine** :
  - **Enregistrement** (RDAP, WHOIS en repli) : date de création, d’expiration, registraire, serveurs de noms, statut ; titulaire seulement quand le registre le publie (personne morale) ;
  - **DNS** : adresses IP et hébergeur (nom du réseau), MX, SPF, DMARC, CAA ;
  - **Certificats** : certificats émis pour le domaine et ses sous-domaines (transparence des certificats), premier certificat vu ;
  - **Site** : HTTPS et redirections, certificat présenté (émetteur, validité), en-têtes de sécurité (HSTS, CSP, X-Content-Type-Options, Referrer-Policy), page de mentions légales trouvée ou non, numéros RIDET, SIREN ou SIRET qu’elle cite, avec lien vers la fiche entreprise (spec 005) ;
  - **Domaines ressemblants** : variantes proches (lettre doublée ou inversée, autre extension, homoglyphes) qui existent, avec leur date de création.
- **Vérifier un courriel** : coller l’adresse de l’expéditeur, ou les en-têtes complets d’un message ; Reflet lit le domaine, les résultats SPF, DKIM et DMARC des en-têtes, et ouvre la fiche du domaine.
- **Constats** : « Domaine créé il y a 12 jours », « Pas de DMARC : n’importe qui peut envoyer en son nom », « Pas de mentions légales », « Le numéro cité appartient à une société radiée ».

**Règles**
- Lecture passive seulement : une requête GET sur la page d’accueil et sur la page de mentions légales, des requêtes DNS, RDAP et crt.sh. Aucun balayage de ports, aucune énumération de sous-domaines par force brute, aucune connexion à un formulaire.
- Domaines ressemblants : 200 variantes au plus, vérifiées par DNS seulement.
- Chaque constat affiche sa source et sa règle (« DMARC absent : aucun enregistrement TXT sur _dmarc.exemple.nc »).

**Données** : fiches lues, date, historique (supprimable).

**Critères d’acceptation**
- Tests du cœur : analyse SPF, DMARC, en-têtes de courriel (exemples réels anonymisés), génération des variantes, extraction des numéros dans une page de mentions légales.
- Fiche complète en moins de 10 s sur une connexion ordinaire, chaque partie s’affichant dès qu’elle arrive.

**Hors champ** : tests d’intrusion, balayage de ports, capture d’écran du site, réputation par listes noires payantes.
