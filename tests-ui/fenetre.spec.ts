// La fenêtre de Reflet avec le faux cœur (src/api-simulee.ts) : parcours, garde-fous,
// accessibilité à 960 et 1440 px, en clair et en sombre.
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const erreursConsole = (page: Page) => {
  const erreurs: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") erreurs.push(m.text());
  });
  page.on("pageerror", (e) => erreurs.push(e.message));
  return erreurs;
};

const deborde = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);

async function axe(page: Page) {
  await page.evaluate(() => Promise.all(document.getAnimations().filter((a) => a instanceof CSSTransition).map((a) => a.finished.catch(() => undefined))));
  const r = await new AxeBuilder({ page }).analyze();
  return r.violations.map((v) => `${v.id} : ${v.nodes.map((n) => n.target).join(" | ")}`);
}

const ECRANS = [
  ["accueil", "Bonjour Marie"],
  ["profil", "Mon profil"],
  ["fuites", "Fuites de données"],
  ["exposees", "Mes données exposées"],
  ["web", "Ce que le web montre"],
  ["hygiene", "Hygiène numérique"],
  ["recherche", "Rechercher une entreprise ou un domaine"],
  ["entreprise/1234567", "Boulangerie du Lagon"],
  ["entreprise/123456782", "Atelier Fictif"],
  ["domaine/exemple.nc", "exemple.nc"],
  ["courriel", "Vérifier un courriel"],
  ["rapports", "Rapports"],
  ["reglages", "Réglages"],
  ["journal", "Journal des requêtes"],
] as const;

for (const largeur of [960, 1440]) {
  for (const theme of ["light", "dark"] as const) {
    test(`chaque écran, ${largeur} px, ${theme === "light" ? "clair" : "sombre"} : accessible, sans débordement`, async ({ page }) => {
      test.slow();
      const erreurs = erreursConsole(page);
      await page.setViewportSize({ width: largeur, height: 900 });
      await page.addInitScript((t) => localStorage.setItem("skazy-outils:theme", JSON.stringify(t)), theme);
      for (const [ancre, titre] of ECRANS) {
        await page.goto(`/#${ancre}`);
        await expect(page.getByRole("heading", { level: 1, name: titre })).toBeVisible();
        await expect(page.locator(".etat-chargement")).toHaveCount(0);
        expect(await deborde(page), `débordement sur ${ancre}`).toBe(false);
        expect(await axe(page), `axe sur ${ancre}`).toEqual([]);
      }
      expect(erreurs).toEqual([]);
    });
  }
}

test("premier lancement : trois étapes, puis l’accueil", async ({ page }) => {
  await page.goto("/?premier=1#fuites");
  await expect(page.getByRole("heading", { level: 1, name: "Bienvenue dans Reflet" })).toBeVisible();
  await page.getByRole("button", { name: "Continuer" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Ce que Reflet ne fait pas" })).toBeVisible();
  await expect(page.locator("main")).toContainText("ne cherche pas d’informations sur une autre personne");
  await page.getByRole("button", { name: "Continuer" }).click();
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Bonjour Marie" })).toBeVisible();
});

test("la recherche reconnaît un RIDET, un domaine, un nom", async ({ page }) => {
  await page.goto("/#recherche");
  await page.getByLabel("Nom, numéro, site ou domaine").fill("1 234 567");
  await page.getByRole("button", { name: "Rechercher" }).click();
  await expect(page).toHaveURL(/#entreprise\/1234567$/);
  await expect(page.getByText("Entreprise active au RIDET")).toBeVisible();
  await page.goto("/#recherche");
  await page.getByLabel("Nom, numéro, site ou domaine").fill("https://www.exemple.nc/contact");
  await page.getByRole("button", { name: "Rechercher" }).click();
  await expect(page).toHaveURL(/#domaine\/exemple\.nc$/);
  await page.goto("/#recherche");
  await page.getByLabel("Nom, numéro, site ou domaine").fill("boulangerie");
  await page.getByRole("button", { name: "Rechercher" }).click();
  await expect(page.getByRole("link", { name: "Boulangerie du Lagon" })).toBeVisible();
});

test("fiche domaine : une source en panne n’empêche pas les autres", async ({ page }) => {
  await page.goto("/#domaine/exemple.nc");
  await expect(page.locator(".constat").getByText("DMARC en mode observation")).toBeVisible();
  await expect(page.getByText("Historique des certificats : source indisponible")).toBeVisible();
  await expect(page.getByRole("link", { name: "RIDET 1 234 567" })).toBeVisible();
});

test("hygiène : marquer une fiche comme faite ouvre la suivante", async ({ page }) => {
  await page.goto("/#hygiene");
  // Par défaut, seules les fiches à faire : celles qui ne concernent pas vos services sont masquées.
  await expect(page.locator('details[data-id="2fa-tiktok"]')).toHaveCount(0);
  const fiche = page.locator('details[data-id="2fa-google"]');
  await fiche.locator("summary").click();
  await fiche.getByRole("radio", { name: "Fait" }).click();
  await expect(page.locator('details[data-id="2fa-google"]')).toHaveCount(0);
  await expect(page.locator('details[data-id="2fa-facebook"]')).toHaveAttribute("open", "");
  await expect(page.locator('details[data-id="2fa-facebook"] > summary')).toBeFocused();
  await page.getByRole("radio", { name: /^Toutes/ }).click();
  await expect(page.locator('details[data-id="2fa-google"]')).toHaveAttribute("data-etat", "fait");
  await expect(page.locator('details[data-id="2fa-tiktok"]')).toHaveAttribute("data-etat", "sans-objet");
});

test("Ctrl+K mène à la recherche, qui dit ce qu’elle a reconnu", async ({ page }) => {
  await page.goto("/#hygiene");
  await expect(page.getByRole("heading", { level: 1, name: "Hygiène numérique" })).toBeVisible();
  await page.keyboard.press("Control+k");
  const champ = page.getByLabel("Nom, numéro, site ou domaine");
  await expect(champ).toBeFocused();
  await champ.fill("0132720");
  await expect(page.locator("#reconnu")).toContainText("RIDET 0\u00a0132\u00a0720");
  await champ.fill("opt.nc");
  await expect(page.locator("#reconnu")).toContainText("domaine opt.nc");
});

test("fiche domaine : le résumé rassemble les points à surveiller", async ({ page }) => {
  await page.goto("/#domaine/exemple.nc");
  const bref = page.locator("#en-bref");
  await expect(bref).toContainText("Expire dans 40 jours");
  await expect(bref).toContainText("DMARC en mode observation");
  await expect(bref).toContainText("1 partie sans réponse");
  await bref.getByRole("link", { name: /DMARC/ }).click();
  await expect(page.locator("#t-dns")).toBeFocused();
  await expect(page).toHaveURL(/#domaine\/exemple\.nc$/);
});

test("mot de passe : jamais gardé dans le champ ni affiché", async ({ page }) => {
  await page.goto("/#fuites");
  await page.getByLabel("Mot de passe à vérifier").fill("motdepasse");
  await page.getByRole("button", { name: "Vérifier", exact: true }).click();
  await expect(page.locator("#resultat-mdp")).toContainText("Trouvé dans");
  await expect(page.getByLabel("Mot de passe à vérifier")).toHaveValue("");
  await expect(page.locator("body")).not.toContainText("motdepasse");
});

test("courrier de retrait : rempli avec le fondement néo-calédonien", async ({ page }) => {
  await page.goto("/#web");
  await page.locator('[data-trouvaille="t1"]').getByRole("button", { name: "Préparer un courrier" }).click();
  const c = page.locator(".courrier");
  // Demande déjà envoyée : le modèle proposé est la relance.
  await expect(c).toContainText("Relance");
  await page.getByLabel("Modèle").selectOption("retrait-site");
  await expect(c).toContainText("applicable en Nouvelle-Calédonie");
  await expect(c).toContainText("Marie Exemple");
  await expect(c).not.toContainText("{");
});

test("recherche automatique : un clic, les pages, puis le courrier", async ({ page }) => {
  await page.goto("/#web");
  await page.getByRole("button", { name: "Tout chercher" }).click();
  await expect(page.getByRole("heading", { name: "2 pages montrent vos coordonnées" })).toBeVisible();
  await expect(page.getByText("1 page cite votre nom ou un pseudo")).toBeVisible();
  expect(await axe(page)).toEqual([]);
  expect(await deborde(page)).toBe(false);
  await page.getByRole("button", { name: "Demander la correction" }).click();
  await expect(page.locator(".courrier")).toContainText("https://club-fictif.example/contacts");
  await expect(page.locator(".courrier")).toContainText("rectification");
  // Le bilan sert aussi à l'autre écran, sans relancer.
  await page.evaluate(() => (location.hash = "#exposees"));
  await expect(page.locator('[data-cle="tel:+687123456"]')).toContainText("Sur 1 page de la dernière recherche");
  // Rien n'est gardé d'une fois sur l'autre.
  await page.reload();
  await expect(page.getByRole("button", { name: "Tout chercher" })).toBeVisible();
  await expect(page.locator("#veille-bilan")).toHaveCount(0);
});

test("tout marche sans clé : recherche et fuites", async ({ page }) => {
  await page.goto("/#reglages");
  await expect(page.getByText("Aucune clé, rien à faire")).toBeVisible();
  await page.goto("/#fuites");
  await expect(page.getByText("Gratuit, sans compte ni clé")).toBeVisible();
  await expect(page.locator('[data-lien="https://leakcheck.io/"]')).toContainText("Powered by LeakCheck");
  await page.getByRole("button", { name: "Vérifier mes adresses" }).click();
  await expect(page.locator("#annonce")).toContainText("fuite");
  await page.getByText("1 fuite traitée").click();
  await expect(page.getByText("LeakCheck signale cette fuite")).toBeVisible();
});

test("fuites : chaque adresse se copie", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/#fuites");
  const boutons = page.locator("[data-copier-adresse]");
  await expect(boutons).toHaveCount(2);
  for (const b of await boutons.all()) {
    await b.click();
    await expect(page.locator("#annonce")).toContainText("Adresse copiée");
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(await b.getAttribute("data-copier-adresse"));
  }
});

test("mes données exposées : un numéro sous toutes ses écritures, jamais la date de naissance", async ({ page }) => {
  await page.goto("/#exposees");
  await expect(page.getByRole("heading", { level: 1, name: "Mes données exposées" })).toBeVisible();
  const numero = page.locator('[data-cle="tel:+687123456"]');
  await expect(numero).toContainText("+687 12 34 56");
  await expect(numero).toContainText("À vérifier");
  await expect(page.locator('[data-cle="tel:+687987654"]')).toContainText("Numéro erroné associé à mon nom");
  const liens = await page.locator('[data-lien^="https://www.google.com/search"]').evaluateAll((a) => a.map((x) => decodeURIComponent((x as HTMLElement).dataset.lien ?? "")));
  expect(liens.some((l) => l.includes('"12.34.56"') && l.includes('"Marie+Exemple"'))).toBe(true);
  expect(liens.some((l) => l.includes("1990"))).toBe(false);
  await numero.getByRole("combobox").selectOption("rien");
  await expect(page.locator('[data-cle="tel:+687123456"]')).toContainText("Rien trouvé");
  await expect(page.locator('[data-cle="tel:+687123456"] select')).toBeFocused();
  await page.getByText("Un numéro erroné à côté de votre nom").click();
  await expect(page.getByText("Un numéro qui n’est pas le vôtre est publié à côté de votre nom")).toBeVisible();
});

test("numéro erroné : courrier de rectification et recherche ailleurs", async ({ page }) => {
  await page.goto("/#web");
  const t = page.locator('[data-trouvaille="t2"]');
  await t.getByRole("button", { name: "Préparer un courrier" }).click();
  const c = t.locator(".courrier");
  await expect(c).toContainText("rectification");
  await expect(c).toContainText("article 50");
  await expect(c).not.toContainText("{");
  await t.getByRole("button", { name: "Chercher ce numéro ailleurs" }).click();
  await expect(page.locator("#annonce")).toContainText("Numéro ajouté à votre profil");
});

test("profil : les données à surveiller s’enregistrent", async ({ page }) => {
  await page.goto("/#profil");
  await expect(page.getByLabel("Numéro 1", { exact: true })).toHaveValue("+687123456");
  await page.getByLabel("Numéro 3", { exact: true }).fill("06 12 34 56 78");
  await expect(page.getByLabel("Nature du numéro 4")).toBeVisible();
  await page.getByLabel("Nature du numéro 3").selectOption("ancien");
  await page.getByRole("button", { name: "Enregistrer le profil" }).click();
  await expect(page.getByRole("link", { name: "Chercher où vos données sont exposées" })).toBeVisible();
});

test("thème : trois états, mémorisés", async ({ page }) => {
  await page.goto("/");
  const b = page.locator("#bouton-theme");
  await b.click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await b.click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await b.click();
  await expect(page.locator("html")).not.toHaveAttribute("data-theme", /.+/);
});
