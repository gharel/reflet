// Captures de l'appli pour la page de présentation (site/img), prises sur le faux cœur
// (npm run essai, données fictives). Chromium muet. Usage : node scripts/captures-site.mjs
import { chromium } from "@playwright/test";

const BASE = "http://localhost:1431";
const ENTETES = `Return-Path: <bounce@envoi-fictif.example>
Received: from mx.envoi-fictif.example by mx.exemple.nc
Received: from relais.example by mx.envoi-fictif.example
Authentication-Results: mx.exemple.nc; spf=fail; dkim=none; dmarc=fail
From: Service facturation <facturation@exemple.nc>
Reply-To: paiement@autre-domaine.example
Subject: Nouveau RIB pour vos règlements`;

const ECRANS = [
  { nom: "accueil", ancre: "accueil" },
  { nom: "limites", ancre: "accueil", requete: "?premier=1", geste: async (p) => { await p.getByRole("button", { name: "Continuer" }).click(); await p.waitForTimeout(300); } },
  { nom: "fuites", ancre: "fuites" },
  { nom: "exposees", ancre: "exposees" },
  { nom: "journal", ancre: "journal" },
  { nom: "reglages", ancre: "reglages" },
  { nom: "hygiene", ancre: "hygiene", geste: async (p) => { await p.locator('details[data-id="2fa-google"] > summary').click(); } },
  { nom: "domaine", ancre: "domaine/exemple.nc" },
  { nom: "entreprise", ancre: "entreprise/1234567" },
  { nom: "recherche", ancre: "recherche", geste: async (p) => { await p.locator("#saisie").fill("0132720"); await p.waitForTimeout(400); } },
  { nom: "courriel", ancre: "courriel", geste: async (p) => { await p.locator("#saisie-courriel").fill(ENTETES); await p.getByRole("button", { name: "Analyser" }).click(); await p.waitForTimeout(500); await p.locator("#resultat-courriel").evaluate((e) => e.scrollIntoView({ block: "start" })); await p.evaluate(() => window.scrollBy(0, -72)); } },
  { nom: "courrier", ancre: "web", geste: async (p) => { await p.getByRole("button", { name: "Préparer un courrier" }).first().click(); await p.locator(".courrier").scrollIntoViewIfNeeded(); await p.evaluate(() => window.scrollBy(0, 120)); } },
];

const navigateur = await chromium.launch({ args: ["--mute-audio"] });
for (const theme of ["light", "dark"]) {
  const page = await navigateur.newPage({ viewport: { width: 1000, height: 672 }, deviceScaleFactor: 2 });
  await page.addInitScript((t) => localStorage.setItem("skazy-outils:theme", JSON.stringify(t)), theme);
  for (const e of ECRANS) {
    await page.goto(`${BASE}/${e.requete ?? ""}#${e.ancre}`);
    await page.waitForLoadState("networkidle");
    await page.waitForTimeout(900);
    if (e.geste) await e.geste(page);
    await page.waitForTimeout(300);
    const png = await page.screenshot();
    // PNG vers WebP par le navigateur lui-même : aucune dépendance de plus.
    const webp = await page.evaluate(async (b64) => {
      const img = new Image();
      img.src = `data:image/png;base64,${b64}`;
      await img.decode();
      const c = document.createElement("canvas");
      c.width = img.width;
      c.height = img.height;
      c.getContext("2d").drawImage(img, 0, 0);
      return c.toDataURL("image/webp", 0.86).split(",")[1];
    }, png.toString("base64"));
    const { writeFileSync } = await import("node:fs");
    writeFileSync(`site/img/${e.nom}-${theme === "light" ? "clair" : "sombre"}.webp`, Buffer.from(webp, "base64"));
  }
  await page.close();
}
await navigateur.close();
