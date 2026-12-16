// Le premier chargement compile toute l'interface : fait une fois ici, il ne compte dans aucun test.
import { chromium } from "@playwright/test";

export default async function prechauffer() {
  const navigateur = await chromium.launch({ args: ["--mute-audio"] });
  const page = await navigateur.newPage();
  await page.goto("http://localhost:1431/", { timeout: 120_000 });
  await navigateur.close();
}
