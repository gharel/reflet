# ADR 0003 : données locales

- Statut : **accepté** le 16 décembre 2026 (codé en 1.0.0), révisé à l’implémentation

## Décision

- Un fichier unique `%APPDATA%\Reflet\donnees.bin` : les données en JSON, chiffrées en AES-256-GCM (nonce aléatoire à chaque écriture), écrites de façon atomique (fichier temporaire puis renommage). La clé de 256 bits est rangée dans le Gestionnaire d’identification de Windows (service « Reflet », compte « cle-donnees »).
- Clés d’API dans le Gestionnaire d’identification, jamais dans un fichier.
- Fiches gardées 7 jours par défaut (1 à 90), historique supprimable, « Tout effacer » dans les Réglages.
- Export chiffré par mot de passe (AES-256-GCM, clé dérivée par Argon2id), import avec fusion ou remplacement.
- Journal des requêtes dans le même fichier (500 dernières), sans clé ni mot de passe.

## Pourquoi pas SQLCipher, comme proposé d’abord

Les volumes sont petits (un profil, quelques centaines de fiches et d’entrées de journal) : un fichier chiffré d’un bloc suffit, sans requêtes. SQLCipher demandait OpenSSL ou une compilation C sous Windows, pour aucun gain ici. Si les volumes grandissent (surveillance, spec 009), la question se rouvre.
