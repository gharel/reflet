// La page de présentation (site/), servie depuis le disque : aucun serveur, aucune requête au dehors.
import { expect, test, type Page } from "@playwright/test";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const SITE = fileURLToPath(new URL("../site/", import.meta.url));

async function ouvrir(page: Page) {
  const erreurs: string[] = [];
  page.on("console", (m) => m.type() === "error" && erreurs.push(m.text()));
  page.on("pageerror", (e) => erreurs.push(String(e)));
  await page.route("**/*", (route) => {
    const url = new URL(route.request().url());
    const fichier = SITE + (url.pathname.slice(1) || "index.html");
    if (url.host !== "reflet.example" || !existsSync(fichier)) {
      erreurs.push(`requête inattendue : ${url}`);
      return route.abort();
    }
    return route.fulfill({ path: fichier });
  });
  await page.goto("http://reflet.example/");
  return erreurs;
}

test("le nom reste dans l'en-tête à 320 px, sans débordement", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  const erreurs = await ouvrir(page);
  const logo = page.locator(".nav .nav__logo");
  expect(await logo.evaluate((e) => parseFloat(getComputedStyle(e).fontSize))).toBeGreaterThanOrEqual(14);
  await expect(page.locator(".nav .ui-gh")).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBe(0);
  expect(erreurs).toEqual([]);
});

for (const [theme, fond, capture] of [
  ["light", "rgb(255, 255, 255)", "exposees-clair.webp"],
  ["dark", "rgb(10, 10, 10)", "exposees-sombre.webp"],
] as const)
  test(`thème ${theme} : le fond et les captures suivent le système`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    const erreurs = await ouvrir(page);
    await expect(page.locator("body")).toHaveCSS("background-color", fond);
    await page.locator("#moi .ecran").scrollIntoViewIfNeeded();
    await expect.poll(() => page.locator("#moi .ecran img").evaluate((i: HTMLImageElement) => i.currentSrc)).toContain(capture);
    expect(erreurs).toEqual([]);
  });

test("une capture s'agrandit au clavier et se referme en rendant le focus", async ({ page }) => {
  const erreurs = await ouvrir(page);
  await expect(page.locator(".agrandir")).toHaveCount(12);
  const bouton = page.locator("#moi .agrandir");
  await expect(bouton).toHaveAccessibleName(/^Agrandir la capture : L’écran Mes données exposées/);
  await bouton.focus();
  await page.keyboard.press("Enter");
  const vue = page.getByRole("dialog");
  await expect(vue).toBeVisible();
  await expect(vue.locator("img")).toHaveJSProperty("naturalWidth", 2000);
  await page.keyboard.press("Escape");
  await expect(vue).toBeHidden();
  await expect(bouton).toBeFocused();
  expect(erreurs).toEqual([]);
});

for (const [largeur, hauteur] of [[1366, 768], [1280, 720], [1440, 900]] as const)
  test(`pied de page ${largeur} × ${hauteur} : le grand mot reste au-dessus des liens`, async ({ page }) => {
    await page.setViewportSize({ width: largeur, height: hauteur });
    const erreurs = await ouvrir(page);
    const mot = (await page.locator(".close__word").boundingBox())!;
    const liens = (await page.locator(".closing__links").boundingBox())!;
    expect(mot.y + mot.height).toBeLessThanOrEqual(liens.y);
    expect(erreurs).toEqual([]);
  });

test("tablette : les deux captures sombres s'empilent et se montrent entières", async ({ page }) => {
  await page.setViewportSize({ width: 768, height: 1024 });
  const erreurs = await ouvrir(page);
  const images = page.locator("#courriels .panel img");
  await images.last().scrollIntoViewIfNeeded();
  await expect.poll(() => images.evaluateAll((l: HTMLImageElement[]) => l.every((i) => i.naturalWidth > 0))).toBe(true);
  for (const e of await images.evaluateAll((l: HTMLImageElement[]) => l.map((i) => i.clientWidth / i.clientHeight - i.naturalWidth / i.naturalHeight))) expect(Math.abs(e)).toBeLessThan(0.02);
  const [a, b] = await page.locator("#courriels .card").evaluateAll((l) => l.map((c) => c.getBoundingClientRect().top));
  expect(b).toBeGreaterThan(a);
  expect(erreurs).toEqual([]);
});

test("téléphone : des captures faites pour lui, sans la barre latérale de l'appli", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const erreurs = await ouvrir(page);
  for (const [section, nom] of [["moi", "exposees"], ["carte", "carte"], ["hygiene", "hygiene"], ["courriels", "courriel"]]) {
    const image = page.locator(`#${section} img`).first();
    await image.scrollIntoViewIfNeeded();
    await expect.poll(() => image.evaluate((i: HTMLImageElement) => i.currentSrc)).toContain(`img/tel/${nom}-`);
  }
  await page.locator("#moi .agrandir").click();
  const grande = page.getByRole("dialog").locator("img");
  await expect(grande).toHaveJSProperty("naturalWidth", 960);
  expect(await grande.evaluate((i) => i.clientWidth <= i.parentElement!.clientWidth)).toBe(true);
  // Chaque capture du téléphone nommée dans la page existe.
  for (const nom of readFileSync(SITE + "index.html", "utf8").match(/img\/tel\/[a-z-]+\.webp/g)!) expect(existsSync(SITE + nom), nom).toBe(true);
  expect(erreurs).toEqual([]);
});

test("la politique de sécurité n'autorise que les scripts de la page", () => {
  const page = readFileSync(SITE + "index.html", "utf8").replace(/\r\n/g, "\n");
  const csp = /http-equiv="Content-Security-Policy" content="([^"]+)"/.exec(page)?.[1] ?? "";
  const enLigne = [...page.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((m) => `'sha256-${createHash("sha256").update(m[1]).digest("base64")}'`);
  expect(/script-src ([^;]+)/.exec(csp)?.[1].split(" ").sort()).toEqual(["'self'", ...enLigne].sort());
  for (const regle of ["default-src 'self'", "object-src 'none'", "base-uri 'self'"]) expect(csp).toContain(regle);
});
