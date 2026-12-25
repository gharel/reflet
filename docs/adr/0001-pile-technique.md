# ADR 0001 : pile technique

- Statut : **accepté** le 16 décembre 2026 (codé en 1.0.0). Modifié par l’ADR 0003 : un fichier chiffré remplace `rusqlite`
- Contexte : `docs/PLAN.md` § 5 et § 7

## Contexte

Reflet interroge des sources publiques (RDAP, DNS, crt.sh, registres d’entreprises, Have I Been Pwned) et lit la page d’accueil des sites analysés. Une page web ne peut pas faire la plupart de ces requêtes (CORS, pas de DNS brut, pas de WHOIS sur le port 43), et une clé d’API rangée dans un navigateur est lisible par n’importe quel script de la page.

## Options

| Critère | Tauri 2 + Rust | Appli web installable | Electron |
|---|---|---|---|
| Requêtes vers toutes les sources | Oui, depuis le cœur Rust | Non (CORS, pas de DNS ni de WHOIS) | Oui |
| Clés d’API à l’abri | Gestionnaire d’identification de Windows | Non | Possible |
| Socle shadcn | Tel quel (WebView2) | Tel quel | Tel quel |
| Poids | 5 à 10 Mo | Aucun | 80 Mo et plus |
| Déjà maîtrisé | Clean | Braise, Horizon | Non |

## Décision proposée

**Tauri 2**, cœur en **Rust** (`crates/reflet-core`, sans dépendance à Tauri, testé seul ; `reqwest` avec liste blanche d’hôtes, `hickory-resolver`, `rusqlite` chiffré), interface **Vite + TypeScript sans framework** avec le socle commun, comme Clean. Windows 11 x64 d’abord.

## Conséquences

- Installateur publié sur GitHub Releases, comme Clean ; non signé à ce jour (voir le README).
- Les tests du cœur tournent sur des réponses enregistrées : aucune requête réelle dans l’intégration continue.
