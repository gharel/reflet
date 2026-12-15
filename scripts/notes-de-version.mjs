// Notes d'une Release : la section du CHANGELOG pour cette version, puis l'empreinte SHA-256
// de chaque fichier publié. Usage : node scripts/notes-de-version.mjs 1.0.0 fichier1 fichier2…
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { basename } from "node:path";

const [version, ...fichiers] = process.argv.slice(2);
const journal = readFileSync(new URL("../CHANGELOG.md", import.meta.url), "utf8");
const debut = journal.indexOf(`## ${version} `);
if (debut < 0) throw new Error(`Pas de section ${version} dans CHANGELOG.md`);
const suite = journal.indexOf("\n## ", debut + 4);
const section = journal.slice(journal.indexOf("\n", debut) + 1, suite < 0 ? undefined : suite).trim();
const empreintes = fichiers.map((f) => `| \`${basename(f)}\` | \`${createHash("sha256").update(readFileSync(f)).digest("hex")}\` |`);
console.log(`${section}

## Installer

- \`Reflet_${version}_x64-setup.exe\` : l’installateur, pour votre compte seulement, sans droits administrateur.
- \`Reflet_${version}_x64.exe\` : l’exécutable portable.

Reflet n’est pas signé : Windows SmartScreen affiche « Windows a protégé votre ordinateur ». Cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.

## Empreintes SHA-256

| Fichier | SHA-256 |
| --- | --- |
${empreintes.join("\n")}`);
