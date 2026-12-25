# 008 : Réglages, clés d’API, données, journal des requêtes

Statut : codée (1.0.0), validée par l’utilisateur le 15 décembre 2026 (« vas-y, code »)

**Objectif** : savoir et maîtriser ce qui sort de l’ordinateur.

**Écrans**
- **Réglages** : clé d’API facultative (Firecrawl, ADR 0006 ; champ masqué, « Tester la clé »), DNS sur HTTPS (désactivé par défaut ; non codé à ce jour, constaté le 26 décembre 2026), durée de conservation des fiches (7 jours par défaut), thème, « Tout effacer ».
- **Journal des requêtes** : chaque requête envoyée, avec l’heure, la source, l’adresse appelée (clés masquées) et le résultat ; filtrable par source ; effaçable.
- **Données** : taille de la base, export chiffré par mot de passe, import.

**Règles**
- Clés d’API rangées dans le Gestionnaire d’identification de Windows, jamais dans un fichier ni dans le journal.
- Liste blanche des hôtes joignables dans le cœur (`docs/PLAN.md` § 5, plus le domaine ou le site analysé par la spec 006) ; toute autre requête est refusée et notée.
- « Tout effacer » supprime la base, les réglages et les clés après confirmation.

**Critères d’acceptation**
- Test : aucune clé ni mot de passe dans le journal, la base ou les fichiers de réglages.
- Test : une requête vers un hôte hors liste est refusée.

**Hors champ** : télémétrie (aucune), compte en ligne.
