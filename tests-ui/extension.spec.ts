// Extension compagnon (spec 018) : pages de résultats fictives, aucune requête aux vrais moteurs.
import { type BrowserContext, chromium, expect, test } from "@playwright/test";
import { fileURLToPath } from "node:url";

const DOSSIER = fileURLToPath(new URL("../extension", import.meta.url));
const b64 = (u: string) => `a1${Buffer.from(u).toString("base64url")}`;

const GOOGLE = `<!doctype html><title>x - Recherche Google</title><header><a href="https://accounts.google.com/">Compte</a></header>
  <div id="tads"><div><a href="https://publicite.example/"><h3>Annonce</h3></a></div></div>
  <div id="rso">
    <div><a href="/url?q=https://mairie.example/liste.pdf&sa=U"><h3>Liste (PDF)</h3></a><div>Présents : Marie Exemple, secrétaire de séance, et quatorze autres membres de l’association réunis en assemblée générale ordinaire à Nouméa.</div></div>
    <div><a href="https://club.example/page"><h3>Club</h3></a><a href="https://club.example/page#suite">Accès direct</a><div>Marie Exemple au bureau du club, saison en cours.</div></div>
    <div><a href="https://translate.google.com/x">Traduire</a></div></div>`;
const BING = `<!doctype html><title>x - Bing</title><ol id="b_results"><li class="b_ad"><a href="https://publicite.example/">Annonce</a></li>
  <li><h2><a href="https://www.bing.com/ck/a?!&&p=1&u=${b64("https://journal.example/édition?n=3")}&ntb=1">Journal</a></h2><p>Marie Exemple, interview.</p></li></ol>`;
const CONTROLE = `<!doctype html><title>Vérification</title><form id="captcha-form">Je ne suis pas un robot</form>`;

type Message = { type: string; moteur?: string; liens?: { url: string; titre: string; extrait: string }[] };

async function ouvrir(pages: Record<string, () => string>) {
  const contexte: BrowserContext = await chromium.launchPersistentContext("", {
    channel: "chromium",
    args: ["--mute-audio", "--host-resolver-rules=MAP * ~NOTFOUND", `--disable-extensions-except=${DOSSIER}`, `--load-extension=${DOSSIER}`],
  });
  const vues: string[] = [];
  await contexte.route(/^https?:\/\//, (r) => {
    const u = new URL(r.request().url());
    if (r.request().resourceType() !== "document") return r.abort();
    vues.push(u.href);
    const page = pages[u.hostname];
    return page ? r.fulfill({ contentType: "text/html; charset=utf-8", body: page() }) : r.abort();
  });
  const fond = contexte.serviceWorkers()[0] ?? (await contexte.waitForEvent("serviceworker"));
  const chercher = (moteurs: string[], questions: { q: string; pages: number }[], patience = 2500) =>
    fond.evaluate(
      async ([m, q, p]) => {
        const c = (globalThis as unknown as { compagnon: Record<string, unknown> & { traiter: (m: unknown) => Promise<void>; relie: () => boolean } }).compagnon;
        // Reflet n'est pas installé ici : laisser la liaison échouer avant de commencer.
        let factice = false;
        const rien = { addListener() {} };
        const g = globalThis as unknown as { chrome: { runtime: { connectNative: unknown } } };
        g.chrome.runtime.connectNative = () => ((factice = true), { onMessage: rien, onDisconnect: rien, postMessage() {} });
        while (c.relie() && !factice) await new Promise((f) => setTimeout(f, 50));
        const recus: unknown[] = [];
        Object.assign(c, { envoyer: (x: unknown) => recus.push(x), attente: () => 20, pas: 200, patience: p });
        await c.traiter({ type: "chercher", moteurs: m, questions: q });
        return recus;
      },
      [moteurs, questions, patience] as const,
    ) as Promise<Message[]>;
  return { contexte, chercher, vues };
}

test("extension : chaque moteur fait chaque recherche, liens propres", async () => {
  const { contexte, chercher, vues } = await ouvrir({ "www.google.com": () => GOOGLE, "www.bing.com": () => BING });
  const r = await chercher(["google", "bing", "inconnu"], [{ q: '"Marie Exemple" filetype:pdf', pages: 2 }, { q: '"Marie Exemple"', pages: 1 }]);
  const liens = (m: string) => r.filter((x) => x.type === "liens" && x.moteur === m).flatMap((x) => x.liens!);
  expect(liens("google").slice(0, 2).map((l) => [l.url, l.titre])).toEqual([["https://mairie.example/liste.pdf", "Liste (PDF)"], ["https://club.example/page", "Club"]]);
  expect(liens("google")[0].extrait).toContain("Présents : Marie Exemple");
  // L'extrait s'arrête au résultat, sans déborder sur le voisin.
  expect(liens("google")[1].extrait).not.toContain("secrétaire");
  expect(liens("bing")[0].url).toBe("https://journal.example/édition?n=3");
  // Deux recherches par moteur ; page courte, donc pas de deuxième page.
  expect(vues.filter((u) => u.includes("google.com"))).toHaveLength(2);
  expect(vues.filter((u) => u.includes("bing.com"))).toHaveLength(2);
  expect(new URL(vues.find((u) => u.includes("google.com"))!).searchParams.get("q")).toBe('"Marie Exemple" filetype:pdf');
  expect(r.at(-1)!.type).toBe("fin");
  await contexte.close();
});

test("extension : contrôle signalé, jamais contourné, les autres moteurs continuent", async () => {
  const { contexte, chercher, vues } = await ouvrir({ "www.google.com": () => CONTROLE, "www.bing.com": () => BING });
  const r = await chercher(["google", "bing"], [{ q: "a", pages: 1 }, { q: "b", pages: 1 }]);
  expect(r.filter((x) => x.moteur === "google" && x.type !== "etape").map((x) => x.type)).toEqual(["controle", "abandon"]);
  expect(vues.filter((u) => u.includes("google.com"))).toHaveLength(1);
  expect(r.filter((x) => x.moteur === "bing" && x.type === "liens")).toHaveLength(2);
  await contexte.close();
});

test("extension : un moteur qui ne rend rien est signalé", async () => {
  const { contexte, chercher } = await ouvrir({ "www.bing.com": () => "<!doctype html><title>x - Bing</title><p>Aucun résultat</p>" });
  const r = await chercher(["bing"], [{ q: "a", pages: 1 }]);
  expect(r.map((x) => x.type)).toEqual(["etape", "etape", "vide", "fin"]);
  await contexte.close();
});

test("extension : 20 à 40 secondes entre deux recherches", async () => {
  const { attente } = (await import("../extension/moteurs.js" as string)) as { attente: (h?: number) => number };
  expect([attente(0), attente(0.5), attente(1)]).toEqual([20_000, 30_000, 40_000]);
});
