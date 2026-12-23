// Captures de l'appli pour la page de présentation (site/img), prises sur le faux cœur
// (npm run essai, données fictives), avec leurs vignettes. Chromium muet.
// Les captures du téléphone (site/img/tel) montrent le contenu seul, sans barre latérale ni en-tête.
// Usage : node scripts/captures-site.mjs [écran…] (tous par défaut) [--tel : celles du téléphone seulement]
import { chromium } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";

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
  { nom: "exposees", ancre: "exposees", geste: async (p) => { await p.getByRole("button", { name: "Tout vérifier" }).click(); await p.getByText("Nouveau", { exact: true }).first().waitFor(); await p.locator("#annonce").waitFor({ state: "hidden" }); } },
  { nom: "carte", ancre: "exposees/carte", geste: async (p) => { await p.locator('[data-suivre="nom"]').click(); await p.locator("#t-carte").evaluate((e) => e.scrollIntoView({ block: "start" })); await p.evaluate(() => window.scrollBy(0, -21)); } },
  { nom: "journal", ancre: "journal" },
  { nom: "reglages", ancre: "reglages" },
  { nom: "navigateur", ancre: "reglages", requete: "?navigateur=1", geste: async (p) => { await p.locator("#t-nav").evaluate((e) => e.scrollIntoView({ block: "start" })); await p.evaluate(() => window.scrollBy(0, -20)); } },
  { nom: "hygiene", ancre: "hygiene", geste: async (p) => { await p.locator('details[data-id="2fa-google"] > summary').click(); } },
  { nom: "domaine", ancre: "domaine/exemple.nc" },
  { nom: "entreprise", ancre: "entreprise/1234567" },
  { nom: "recherche", ancre: "recherche", geste: async (p) => { await p.locator("#saisie").fill("0132720"); await p.waitForTimeout(400); } },
  { nom: "courriel", ancre: "courriel", geste: async (p) => { await p.locator("#saisie-courriel").fill(ENTETES); await p.getByRole("button", { name: "Analyser" }).click(); await p.waitForTimeout(500); await p.locator("#resultat-courriel").evaluate((e) => e.scrollIntoView({ block: "start" })); await p.evaluate(() => window.scrollBy(0, -72)); } },
  { nom: "courrier", ancre: "exposees/demandes", geste: async (p) => { await p.getByRole("button", { name: "Préparer le courrier" }).first().click(); await p.locator(".courrier").scrollIntoViewIfNeeded(); await p.evaluate(() => window.scrollBy(0, 120)); } },
];

/** Captures du téléphone : hauteur (pour 480 px de large, la forme du cadre dans la page), largeur si
 *  l'écran en demande plus (le journal est un tableau), et la partie à mettre en haut. */
const TEL = {
  limites: { h: 480 }, fuites: { h: 720 }, exposees: { h: 480 }, carte: { h: 480, haut: "#t-carte" }, journal: { l: 640, h: 914 },
  reglages: { h: 420 }, navigateur: { h: 720, haut: "#t-nav" }, hygiene: { h: 480, haut: "body" }, domaine: { h: 360 }, entreprise: { h: 720 },
  recherche: { h: 360 }, courriel: { h: 360, haut: "#resultat-courriel" }, courrier: { h: 720, haut: ".courrier-zone" },
};
const SANS_COQUE = ".laterale, .entete, .pied { display: none !important } .app { grid-template-columns: minmax(0, 1fr) !important } main { padding: 20px !important }";

const telSeul = process.argv.includes("--tel");
const voulus = process.argv.slice(2).filter((a) => a !== "--tel");
mkdirSync("site/img/tel", { recursive: true });
const navigateur = await chromium.launch({ args: ["--mute-audio"] });
for (const theme of ["light", "dark"])
  for (const tel of telSeul ? [true] : [false, true]) {
  const page = await navigateur.newPage({ viewport: { width: 1000, height: 672 }, deviceScaleFactor: 2 });
  await page.addInitScript((t) => localStorage.setItem("skazy-outils:theme", JSON.stringify(t)), theme);
  for (const e of ECRANS.filter((x) => (!voulus.length || voulus.includes(x.nom)) && (!tel || TEL[x.nom]))) {
    const t = TEL[e.nom];
    if (tel) await page.setViewportSize({ width: t.l ?? 480, height: t.h });
    await page.goto(`${BASE}/${e.requete ?? ""}#${e.ancre}`);
    await page.waitForLoadState("networkidle");
    if (tel) await page.addStyleTag({ content: SANS_COQUE });
    await page.waitForTimeout(900);
    if (e.geste) await e.geste(page);
    // Sans en-tête, la partie montrée commence en haut de l'image, à sa marge près.
    if (tel && t.haut)
      await page.locator(t.haut).evaluate((el) => {
        const bloc = el.closest(".ui-card") ?? el;
        window.scrollTo(0, bloc === document.body ? 0 : bloc.getBoundingClientRect().top + window.scrollY - 16);
      });
    await page.waitForTimeout(300);
    const png = await page.screenshot();
    // PNG vers WebP par le navigateur lui-même : aucune dépendance de plus.
    const images = await page.evaluate(async ([b64, tailles]) => {
      const img = new Image();
      img.src = `data:image/png;base64,${b64}`;
      await img.decode();
      return tailles.map(([dossier, largeur]) => {
        const c = document.createElement("canvas");
        c.width = largeur;
        c.height = Math.round((img.height * largeur) / img.width);
        const g = c.getContext("2d");
        g.imageSmoothingQuality = "high";
        g.drawImage(img, 0, 0, c.width, c.height);
        return [dossier, c.toDataURL("image/webp", 0.86).split(",")[1]];
      });
    }, [png.toString("base64"), tel ? [["tel/", 960]] : [["", 2000], ["moyen/", 1300], ["petit/", 800], ["mini/", 400]]]);
    for (const [dossier, webp] of images)
      writeFileSync(`site/img/${dossier}${e.nom}-${theme === "light" ? "clair" : "sombre"}.webp`, Buffer.from(webp, "base64"));
  }
  await page.close();
}
await navigateur.close();
