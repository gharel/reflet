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
  ["exposees/carte", "Mes données exposées"],
  ["exposees/photos", "Mes données exposées"],
  ["exposees/demandes", "Mes données exposées"],
  ["exposees/donnees", "Mes données exposées"],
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

test("premier lancement : trois étapes, puis le profil", async ({ page }) => {
  await page.goto("/?premier=1#fuites");
  await expect(page.getByRole("heading", { level: 1, name: "Bienvenue dans Reflet" })).toBeVisible();
  await page.getByRole("button", { name: "Continuer" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Ce que Reflet ne fait pas" })).toBeVisible();
  await expect(page.locator("main")).toContainText("ne cherche pas d’informations sur une autre personne");
  // La dernière étape dit ce qui part de vous : elle ne se saute pas.
  await page.getByRole("button", { name: "Continuer" }).click();
  await expect(page.locator("main")).toContainText("Journal officiel de la Nouvelle-Calédonie");
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Mon profil" })).toBeVisible();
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
  await expect(page.getByRole("link", { name: "Boulangerie du Lagon", exact: true })).toBeVisible();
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

test("courrier de retrait : contact trouvé, rempli, envoyé, daté", async ({ page }) => {
  await page.goto("/#web");
  await expect(page).toHaveURL(/#exposees\/demandes/);
  const g = page.locator('[data-groupe="t1"]');
  await expect(g).toContainText("Plus d’un mois sans réponse");
  await g.getByRole("button", { name: "Préparer la relance" }).click();
  const c = g.locator(".courrier");
  await expect(c).toContainText("Relance");
  await expect(g.getByLabel("Destinataire")).toHaveValue("contact@annuaire-fictif.example");
  await page.getByLabel("Modèle").selectOption("retrait-site");
  await expect(c).toContainText("applicable en Nouvelle-Calédonie");
  await expect(c).toContainText("Marie Exemple");
  await expect(c).not.toContainText("{");
  expect(await axe(page)).toEqual([]);
  await page.getByLabel("Modèle").selectOption("relance-un-mois");
  await g.getByRole("button", { name: "Je l’ai envoyé" }).click();
  await expect(g).not.toContainText("Plus d’un mois sans réponse");
});

test("tout vérifier : un clic, la nouveauté en tête, puis un courrier par site", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await expect(page.getByRole("progressbar")).toBeVisible();
  // La vérification continue pendant qu'on change d'écran.
  await page.locator('#nav [data-ecran="exposees"]').click();
  await expect(page.locator("#annonce")).toContainText("1 nouvelle page avec vos coordonnées");
  await expect(page.getByRole("heading", { name: /5 pages montrent vos coordonnées, sur 4 sites/ })).toBeVisible();
  const premier = page.locator("[data-site]").first();
  await expect(premier).toContainText("Compte rendu d’assemblée (PDF)");
  await expect(premier).toContainText("Nouveau");
  expect(await axe(page)).toEqual([]);
  expect(await deborde(page)).toBe(false);
  const annonces = page.locator('[data-site="annonces-fictives.example"]');
  await annonces.getByRole("button", { name: "Demander le retrait (2 pages)" }).click();
  const c = page.locator(".courrier");
  await expect(c).toContainText("https://annonces-fictives.example/velo-123");
  await expect(c).toContainText("https://annonces-fictives.example/table-456");
  // La demande ouverte dont la page ne montre plus rien se clôt d'un clic, sans relance proposée.
  const partie = page.locator('[data-groupe="t1"]');
  await expect(partie).toContainText("Vos données n’y sont plus");
  await expect(partie).not.toContainText("Plus d’un mois sans réponse");
  await expect(partie.getByRole("button", { name: "Préparer la relance" })).toHaveCount(0);
  await page.locator('#nav [data-ecran="accueil"]').click();
  await expect(page.locator("main")).toContainText("page retirée à confirmer");
  await expect(page.locator("main")).not.toContainText("sans réponse depuis un mois");
  await page.goBack();
  await page.locator('[data-trouvaille="t1"]').getByRole("button", { name: "Marquer comme retirée" }).click();
  await expect(page.getByText("1 demande close")).toBeVisible();
});

test("arrêter garde ce qui est trouvé", async ({ page }) => {
  await page.goto("/?lent=1#exposees");
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await page.getByRole("button", { name: "Arrêter" }).click();
  await expect(page.locator("#annonce")).toContainText("résultats partiels gardés");
  await expect(page.locator("[data-verification]")).toContainText("Arrêtée avant la fin");
});

test("limite du jour : dite en clair, rien n’est dit « rien trouvé »", async ({ page }) => {
  await page.goto("/?limite=1#exposees");
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await expect(page.getByText("Recherche incomplète")).toBeVisible();
  await expect(page.getByRole("link", { name: "Ajouter une clé" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "1 page à vérifier vous-même" })).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await page.locator('[data-onglet="donnees"]').click();
  await expect(page.locator('[data-cle="naissance"]')).toContainText("Recherche incomplète");
});

test("résultats par domaine : sous-domaines réunis, dépliage gardé", async ({ page }) => {
  await page.goto("/#exposees");
  const reseau = page.locator('[data-site="reseau-fictif.example"]');
  await expect(reseau.locator("summary")).toContainText("2 pages");
  await expect(reseau.locator("[data-page]").first()).toBeHidden();
  await reseau.locator("summary").click();
  await expect(reseau.getByText("fr.reseau-fictif.example/groupes/noumea")).toBeVisible();
  // Écarter une page redessine l'écran : le domaine reste ouvert.
  await reseau.getByRole("button", { name: /Ce n’est pas moi, marie98/ }).click();
  await expect(reseau.locator("[data-page]")).toHaveCount(1);
  await expect(reseau.locator("[data-page]")).toBeVisible();
  await page.getByRole("button", { name: "Tout déplier" }).click();
  await expect(page.locator('[data-site="photos-fictives.example"] [data-page]')).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await page.getByRole("button", { name: "Tout replier" }).click();
  await expect(page.locator("[data-page]:visible")).toHaveCount(0);
});

test("numéro inconnu à côté du nom : signalé, masqué, avec la suite à donner", async ({ page }) => {
  await page.goto("/#exposees");
  const site = page.locator('[data-site="annuaire-fictif.example"]');
  await expect(site.getByText("[numéro masqué]")).toBeVisible();
  await expect(site.getByText("Un numéro absent de votre profil")).toBeVisible();
  await expect(site.locator("[data-page]").getByText("Numéro inconnu", { exact: true })).toBeVisible();
  await expect(site.locator("[data-page]").getByText("Adresse inconnue", { exact: true })).toBeVisible();
  expect(await axe(page)).toEqual([]);
});

test("navigateur : activation, mise en garde, contrôle signalé", async ({ page }) => {
  await page.goto("/#reglages");
  await expect(page.getByText("À savoir avant d’activer")).toBeVisible();
  await page.getByLabel("Google").check();
  await page.getByLabel("DuckDuckGo").check();
  await page.getByRole("button", { name: "Activer" }).click();
  await page.getByRole("button", { name: "Tester la liaison" }).click();
  await expect(page.getByText("L’extension répond.")).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await page.goto("/?navigateur=1&lent=1#exposees");
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await expect(page.getByText("sur 9")).toBeVisible();
});

test("PDF seulement : les documents à part", async ({ page }) => {
  await page.goto("/#exposees");
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  const bouton = page.getByRole("button", { name: "PDF seulement (1)" });
  await bouton.click();
  await expect(bouton).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("[data-site]")).toHaveCount(1);
  await expect(page.locator("[data-page]").getByText("PDF", { exact: true })).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await bouton.click();
  await expect(page.locator('[data-site="club-fictif.example"]')).toBeVisible();
});

test("registres : ce qu’ils montrent, la démarche, l’homonyme écarté", async ({ page }) => {
  await page.goto("/#exposees");
  const entrees = page.locator("[data-registre]");
  await expect(entrees).toHaveCount(2);
  await expect(entrees.first()).toContainText("L’année de naissance publiée est la vôtre");
  await page.getByText("Masquer ce qui peut l’être").click();
  await expect(page.locator("#t-registres").locator("..")).toContainText("FranceConnect");
  await entrees.nth(1).getByRole("button", { name: /Ce n’est pas moi/ }).click();
  await expect(entrees).toHaveCount(1);
  expect(await axe(page)).toEqual([]);
});

test("carte : suivre une donnée, couper une page", async ({ page }) => {
  await page.goto("/#exposees/carte");
  await expect(page.locator(".carte")).toHaveAttribute("aria-hidden", "true");
  await expect(page.locator("#t-chemins").locator("..")).toContainText(/marie98 à Marie Exemple .*puis à \+687 12 34 56/);
  const bouton = page.locator('[data-suivre="pseudo:marie98"]');
  await bouton.click();
  await expect(bouton).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#liste-carte tbody tr:visible")).toHaveCount(1);
  expect(await axe(page)).toEqual([]);
  const premiere = page.locator(".carte__couper li").first();
  await expect(premiere).toContainText("Vélo de ville");
  await premiere.getByRole("button", { name: /Demander le retrait/ }).click();
  await expect(page.locator(".courrier")).toContainText("velo-123");
  // Une page écartée quitte la carte.
  await page.goto("/#exposees");
  await page.locator('[data-site="club-fictif.example"]').getByRole("button", { name: "Ce n’est pas moi" }).click();
  await page.locator('[data-onglet="carte"]').click();
  await expect(page.locator("#liste-carte")).not.toContainText("club-fictif.example");
});

test("photos : comparer, demander le retrait, examiner un fichier", async ({ page }) => {
  await page.goto("/#exposees/photos");
  await page.getByRole("button", { name: "Comparer" }).click();
  await expect(page.getByRole("heading", { name: "1 page reprend une de vos photos" })).toBeVisible();
  await expect(page.locator('[data-photo="p1"] [data-lien^="https://tineye.com/search?url=https%3A"]')).toBeVisible();
  await page.getByLabel("Photo à examiner").setInputFiles({ name: "plage.heic", mimeType: "image/heic", buffer: Buffer.from("x") });
  await expect(page.getByText("ne lit pas le format HEIC")).toBeVisible();
  await page.getByLabel("Photo à examiner").setInputFiles({ name: "plage.jpg", mimeType: "image/jpeg", buffer: Buffer.from("x") });
  await expect(page.getByText("Cette photo dit où elle a été prise")).toBeVisible();
  expect(await axe(page)).toEqual([]);
  expect(await deborde(page)).toBe(false);
  await page.getByRole("button", { name: "Enregistrer une copie nettoyée" }).click();
  await expect(page.locator("#annonce")).toContainText("plage-propre.jpg");
  await page.getByRole("button", { name: "Suivre cette photo" }).click();
  await expect(page.locator("[data-photo]")).toHaveCount(2);
  await page.locator("[data-copie]").getByRole("button", { name: /Demander le retrait/ }).click();
  await expect(page.locator(".courrier")).toContainText("velo-123");
});

test("ce n’est pas moi : écarté, puis remis", async ({ page }) => {
  await page.goto("/#exposees");
  await page.locator('[data-site="club-fictif.example"]').getByRole("button", { name: "Ce n’est pas moi" }).click();
  await expect(page.getByRole("heading", { name: /3 pages montrent vos coordonnées/ })).toBeVisible();
  await page.getByText("1 résultat écarté").click();
  await page.getByRole("button", { name: "Remettre" }).click();
  await expect(page.getByRole("heading", { name: /4 pages montrent vos coordonnées/ })).toBeVisible();
});

test("première vérification : rien n’est dit nouveau", async ({ page }) => {
  await page.goto("/?vierge=1#exposees/donnees");
  await expect(page.locator('[data-cle="tel:+687123456"]')).toContainText("Pas encore cherchée");
  await page.locator('[data-onglet="trouve"]').click();
  await expect(page.locator('[data-onglet="trouve"]')).toBeFocused();
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await expect(page.locator("[data-site]").first()).toBeVisible();
  await expect(page.locator("[data-site]").getByText("Nouveau", { exact: true })).toHaveCount(0);
});

test("réglages : vérification hebdomadaire, désactivée par défaut", async ({ page }) => {
  await page.goto("/#reglages");
  const c = page.getByLabel("Tout vérifier chaque semaine");
  await expect(c).not.toBeChecked();
  await c.check();
  await expect(page.locator("#annonce")).toContainText("activée");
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

test("mes données : état calculé, recherches à la main sans la date de naissance", async ({ page }) => {
  await page.goto("/#exposees/donnees");
  await expect(page.locator('[data-cle="tel:+687123456"]')).toContainText("Exposée");
  await expect(page.locator('[data-cle="tel:+687123456"]')).toContainText("Sur 2 pages");
  await expect(page.locator('[data-cle="tel:+687987654"]')).toContainText("Numéro erroné associé à mon nom");
  await expect(page.locator('[data-cle="naissance"]')).toContainText("Rien trouvé");
  await page.getByText("Un numéro erroné à côté de votre nom").click();
  await expect(page.getByText("Un numéro qui n’est pas le vôtre est publié à côté de votre nom")).toBeVisible();
  await page.locator('[data-onglet="trouve"]').click();
  await expect(page.locator("#a-la-main")).toBeAttached();
  const liens = await page.locator('[data-lien^="https://www.google.com/search"]').evaluateAll((a) => a.map((x) => decodeURIComponent((x as HTMLElement).dataset.lien ?? "")));
  expect(liens.some((l) => l.includes('"12.34.56"') && l.includes('"Marie+Exemple"'))).toBe(true);
  expect(liens.some((l) => l.includes("1990"))).toBe(false);
});

test("numéro erroné : courrier de rectification et recherche ailleurs", async ({ page }) => {
  await page.goto("/#exposees/demandes");
  const t = page.locator('[data-groupe="t2"]');
  await t.getByRole("button", { name: "Préparer le courrier" }).click();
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
  await page.getByRole("button", { name: "Tout vérifier" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Mes données exposées" })).toBeVisible();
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

test("premier lancement : « Aller à l’essentiel » mène à ce qui part, menu caché", async ({ page }) => {
  await page.goto("/?premier=1");
  await expect(page.locator("#nav")).toBeHidden();
  await page.getByRole("button", { name: "Aller à l’essentiel" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Ce qui part sur le réseau" })).toBeVisible();
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(page.locator("#nav")).toBeVisible();
});

test("profil : une saisie non enregistrée ne se perd pas sans accord", async ({ page }) => {
  await page.goto("/#profil");
  const enregistrer = page.getByRole("button", { name: "Enregistrer le profil" });
  await expect(enregistrer).toBeInViewport();
  await page.getByLabel("Prénom").fill("Autre");
  await page.locator('#nav [data-ecran="accueil"]').click();
  const d = page.getByRole("dialog");
  await expect(d).toContainText("Quitter sans enregistrer");
  expect(await axe(page)).toEqual([]);
  await d.getByRole("button", { name: "Annuler" }).click();
  await expect(page).toHaveURL(/#profil$/);
  await expect(page.getByLabel("Prénom")).toHaveValue("Autre");
  await page.locator('#nav [data-ecran="accueil"]').click();
  await d.getByRole("button", { name: "Quitter" }).click();
  await expect(page.getByRole("heading", { level: 1, name: /Bonjour/ })).toBeVisible();
  // Enregistrée, elle ne demande plus rien.
  await page.goto("/#profil");
  await page.getByLabel("Prénom").fill("Marie");
  await enregistrer.click();
  await expect(page.getByRole("button", { name: "Tout vérifier" })).toBeInViewport();
  await page.locator('#nav [data-ecran="accueil"]').click();
  await expect(page.getByRole("heading", { level: 1, name: /Bonjour/ })).toBeVisible();
});

test("trouvé : sommaire, filtre « À traiter », même compte que la pastille", async ({ page }) => {
  await page.goto("/#exposees");
  const parties = page.getByRole("navigation", { name: "Parties des résultats" });
  await parties.getByRole("link", { name: /^Registres/ }).click();
  await expect(page.locator("#t-registres")).toBeInViewport();
  await expect(page).toHaveURL(/#exposees$/);
  const filtre = page.locator('[data-filtre="traiter"]');
  const n = Number(/\d+/.exec(await filtre.innerText())![0]);
  await expect(page.locator('[data-badge="exposees"]')).toHaveAttribute("title", new RegExp(`${n}\\spages?\\sà\\straiter`));
  await filtre.click();
  await expect(page.locator('[data-filtre="traiter"]')).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#resultats [data-page]")).toHaveCount(n);
  expect(await axe(page)).toEqual([]);
});

test("onglets : aucun débordement à 640 px, soit un fort zoom", async ({ page }) => {
  await page.setViewportSize({ width: 640, height: 800 });
  for (const a of ["exposees", "exposees/carte", "exposees/photos", "exposees/demandes", "exposees/donnees", "profil", "reglages", "accueil"]) {
    await page.goto(`/#${a}`);
    await page.locator("main h1").waitFor();
    expect(await deborde(page), a).toBe(false);
  }
});

test("réglages : nouvelle version cherchée à la demande ; journal en mots", async ({ page }) => {
  await page.goto("/#reglages");
  await expect(page.locator("main h2").first()).toHaveText("Vérification automatique");
  await page.getByRole("button", { name: "Chercher une nouvelle version" }).click();
  await expect(page.locator("#version-etat")).toContainText("Reflet 9.0.0 est disponible");
  await page.goto("/#journal");
  await expect(page.locator("#lignes")).toContainText("Réussi (200)");
  await expect(page.locator("#lignes")).toContainText("60 s");
});

test("bilan : pages, registres, comptes et liens y figurent, adresses de courriel masquées", async ({ page }) => {
  await page.goto("/#rapports");
  await page.getByRole("button", { name: "Établir mon bilan" }).click();
  await expect(page.locator("#annonce")).toContainText("Rapport enregistré");
  const html = await page.evaluate(() => (window as unknown as { dernierRapport?: string }).dernierRapport ?? "");
  for (const t of ["Pages trouvées", "Registres officiels", "Comptes à vos pseudos", "Ce qui relie vos données", "Demandes de retrait"]) expect(html).toContain(t);
  expect(html).not.toContain("marie@exemple.nc");
  expect(html).not.toContain("undefined");
});

test("fiche : « Rechercher » rouvre la dernière recherche et sa liste", async ({ page }) => {
  await page.goto("/#recherche");
  await page.getByLabel("Nom, numéro, site ou domaine").fill("boulangerie");
  await page.getByRole("main").getByRole("button", { name: "Rechercher" }).click();
  await page.getByRole("link", { name: "Boulangerie du Lagon" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Boulangerie du Lagon" })).toBeVisible();
  await page.getByRole("main").getByRole("link", { name: "Rechercher" }).click();
  await expect(page).toHaveURL(/#recherche\/boulangerie$/);
  await expect(page.getByLabel("Nom, numéro, site ou domaine")).toHaveValue("boulangerie");
  await expect(page.getByRole("link", { name: "Boulangerie du Lagon", exact: true })).toBeVisible();
  // Depuis une fiche domaine aussi ; un numéro tapé n'est pas une liste, on revient à la dernière.
  await page.getByLabel("Nom, numéro, site ou domaine").fill("exemple.nc");
  await page.getByRole("main").getByRole("button", { name: "Rechercher" }).click();
  await page.getByRole("main").getByRole("link", { name: "Rechercher" }).click();
  await expect(page.getByRole("link", { name: "Boulangerie du Lagon", exact: true })).toBeVisible();
});

test("« Noter une page » : une saisie non enregistrée ne se perd pas sans accord", async ({ page }) => {
  await page.goto("/#exposees/demandes");
  await page.getByRole("button", { name: "Noter une page" }).click();
  await page.getByLabel("Adresse de la page").fill("https://reseau-fictif.example/page");
  await page.locator('[data-onglet="trouve"]').click();
  const d = page.getByRole("dialog");
  await expect(d).toContainText("Quitter sans enregistrer");
  await expect(d).toContainText("Ce que vous avez saisi sur cette page sera perdu");
  await d.getByRole("button", { name: "Annuler" }).click();
  await expect(page).toHaveURL(/#exposees\/demandes$/);
  await expect(page.getByLabel("Adresse de la page")).toHaveValue("https://reseau-fictif.example/page");
  // « Annuler » du formulaire abandonne la saisie : plus de question ensuite.
  await page.locator("#form-trouv").getByRole("button", { name: "Annuler" }).click();
  await page.locator('[data-onglet="trouve"]').click();
  await expect(page).toHaveURL(/#exposees$/);
  await expect(d).toHaveCount(0);
});

test("carte : un numéro erroné se fait corriger", async ({ page }) => {
  await page.goto("/#exposees/carte");
  const club = page.locator(".carte__couper li", { hasText: "numéro erroné" });
  await expect(club.getByRole("button", { name: /^Demander la correction/ })).toBeVisible();
});

test("ce qui part : la commune est annoncée partout", async ({ page }) => {
  await page.goto("/?premier=1");
  await page.getByRole("button", { name: "Continuer" }).click();
  await page.getByRole("button", { name: "Continuer" }).click();
  await expect(page.locator("main li").first()).toContainText("votre commune");
  await page.goto("/#exposees");
  await page.getByText("Ce qui part, et vers qui").click();
  await expect(page.locator("main details").first()).toContainText("votre commune");
  await page.goto("/#reglages");
  await expect(page.locator("#t-hebdo").locator("..")).toContainText("votre commune");
});

test("réglages : les notes de version s’ouvrent, la dernière en tête, puis se ferment", async ({ page }) => {
  const erreurs = erreursConsole(page);
  await page.goto("/#reglages");
  const bouton = page.getByRole("button", { name: "Notes de version" });
  await bouton.click();
  const d = page.getByRole("dialog", { name: "Notes de version" });
  await expect(d).toBeVisible();
  await expect(d.locator(".notes-derniere h3")).toHaveText("Version 2.7.1");
  await expect(d.locator("details").first().locator("summary")).toContainText("Version 2.7.0");
  expect(await axe(page)).toEqual([]);
  await page.keyboard.press("Escape");
  await expect(d).toHaveCount(0);
  await expect(bouton).toBeFocused();
  expect(erreurs).toEqual([]);
});
