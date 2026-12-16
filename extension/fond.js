// Compagnon de Reflet (spec 018). Reflet envoie les recherches ; l'extension les ouvre une à une dans
// une fenêtre à part, lit les liens affichés et les lui rend. Elle ne lance rien d'elle-même, ne se
// déguise pas, et s'arrête devant un contrôle du moteur.
import { MOTEURS, adresse, attente } from "./moteurs.js";
import { lire } from "./lire.js";

const HOTE = "io.github.gharel.reflet";
/** Par moteur : une vérification en demande une vingtaine. */
const PAR_JOUR = 60;

let port = null;
let tache = null;

const pause = (ms) => new Promise((r) => setTimeout(r, ms));
// Accessible aux tests : ils remplacent l'envoi et les délais.
const compagnon = (globalThis.compagnon = {
  envoyer: (m) => port?.postMessage(m),
  attente,
  pas: 1000,
  patience: 180_000,
  traiter,
  relie: () => !!port,
});

function relier() {
  if (port) return;
  const p = chrome.runtime.connectNative(HOTE);
  port = p;
  p.onMessage.addListener(traiter);
  p.onDisconnect.addListener(() => {
    // Reflet absent ou désactivé : on réessaiera à la prochaine minute.
    void chrome.runtime.lastError;
    if (port === p) port = null;
    if (tache) tache.arret = true;
  });
}

async function traiter(m) {
  if (m?.type === "bonjour") compagnon.envoyer({ type: "pret", version: chrome.runtime.getManifest().version });
  else if (m?.type === "recharger") chrome.runtime.reload();
  else if (m?.type === "arreter" && tache) tache.arret = true;
  else if (m?.type === "chercher" && !tache) {
    tache = { arret: false };
    try {
      await chercher(m, tache);
    } finally {
      tache = null;
      compagnon.envoyer({ type: "fin" });
    }
  }
}

async function chercher({ moteurs, questions }, t) {
  const liste = moteurs.filter((m) => Object.hasOwn(MOTEURS, m));
  if (!liste.length) return;
  const fenetre = await chrome.windows.create({ url: "about:blank", focused: false, width: 1000, height: 760 });
  t.fenetre = fenetre.id;
  try {
    const onglets = [fenetre.tabs[0]];
    while (onglets.length < liste.length) onglets.push(await chrome.tabs.create({ windowId: fenetre.id, url: "about:blank", active: false }));
    await Promise.all(onglets.map((o) => pret(o.id)));
    // Chaque moteur avance à son rythme, dans son onglet.
    await Promise.all(liste.map((m, i) => parcourir(m, onglets[i].id, questions, t)));
  } finally {
    await chrome.windows.remove(fenetre.id).catch(() => {});
  }
}

/** Un onglet à peine créé annule parfois la page qu'on lui demande : attendre qu'il soit prêt. */
async function pret(onglet) {
  for (let i = 0; i < 50 && (await chrome.tabs.get(onglet)).status !== "complete"; i++) await pause(100);
}

/** Réserve une recherche du jour ; faux si le plafond est atteint. */
let file = Promise.resolve();
function reserver(moteur) {
  const r = file.then(async () => {
    const jour = new Date().toISOString().slice(0, 10);
    const { compte } = await chrome.storage.local.get("compte");
    const c = compte?.jour === jour ? compte : { jour, n: {} };
    if ((c.n[moteur] ?? 0) >= PAR_JOUR) return false;
    c.n[moteur] = (c.n[moteur] ?? 0) + 1;
    await chrome.storage.local.set({ compte: c });
    return true;
  });
  file = r.catch(() => {});
  return r;
}

async function parcourir(moteur, onglet, questions, t) {
  const etapes = questions.flatMap((q) => Array.from({ length: MOTEURS[moteur].pages ? q.pages : 1 }, (_, page) => ({ q: q.q, page })));
  let maigre = "";
  let recus = 0;
  for (let i = 0; i < etapes.length; i++) {
    const { q, page } = etapes[i];
    compagnon.envoyer({ type: "etape", moteur, fait: i, total: etapes.length });
    // La première page n'était pas pleine : pas de deuxième.
    if (page && maigre === q) continue;
    if (i && !(await patienter(compagnon.attente(), t))) return;
    if (t.arret) return;
    if (!(await reserver(moteur))) return compagnon.envoyer({ type: "plafond", moteur });
    let r;
    try {
      r = await resultats(moteur, onglet, adresse(moteur, q, page), t);
    } catch {
      // Fenêtre fermée par l'utilisateur : c'est un arrêt.
      t.arret = true;
      return compagnon.envoyer({ type: "fermee" });
    }
    if (!r) return;
    if (r.liens.length < 8) maigre = q;
    recus += r.liens.length;
    if (r.liens.length) compagnon.envoyer({ type: "liens", moteur, liens: r.liens });
  }
  compagnon.envoyer({ type: "etape", moteur, fait: etapes.length, total: etapes.length });
  // Rien du tout : moteur injoignable, ou page qui a changé de forme.
  if (!recus) compagnon.envoyer({ type: "vide", moteur });
}

async function patienter(ms, t) {
  for (const fin = Date.now() + ms; Date.now() < fin; ) {
    if (t.arret) return false;
    await pause(Math.min(500, Math.max(1, fin - Date.now())));
  }
  return true;
}

/** Attend les résultats. Devant un contrôle, laisse l'utilisateur le passer, trois minutes au plus. */
async function resultats(moteur, onglet, url, t) {
  const depuis = Date.now() - 50;
  await chrome.tabs.update(onglet, { url });
  let relance = false;
  let limite = Date.now() + 25 * compagnon.pas;
  let avant = -1;
  let signale = false;
  let dernier = { liens: [] };
  while (Date.now() < limite && !t.arret) {
    await pause(compagnon.pas);
    const o = await chrome.tabs.get(onglet);
    // Chargement annulé par le navigateur : une seule nouvelle tentative.
    if (o.status === "unloaded" && !relance) {
      relance = true;
      await chrome.tabs.update(onglet, { url });
      continue;
    }
    if (o.status !== "complete" && avant < 0) continue;
    // Page d'erreur du navigateur, ou adresse hors des droits : rien à lire.
    const r = (await chrome.scripting.executeScript({ target: { tabId: onglet }, func: lire }).catch(() => null))?.[0]?.result;
    if (!r || r.ouverte < depuis) continue;
    if (r.etat === "controle" || r.etat === "consentement") {
      if (!signale) {
        signale = true;
        limite = Date.now() + compagnon.patience;
        compagnon.envoyer({ type: "controle", moteur });
        await chrome.tabs.update(onglet, { active: true });
        await chrome.windows.update(t.fenetre, { drawAttention: true });
      }
      continue;
    }
    if (signale) {
      signale = false;
      limite = Date.now() + 25 * compagnon.pas;
      compagnon.envoyer({ type: "repris", moteur });
    }
    dernier = r;
    // Deux lectures identiques : la page a fini de s'afficher.
    if (r.liens.length === avant && r.etat !== "attente") return r;
    avant = r.liens.length;
  }
  if (signale) {
    compagnon.envoyer({ type: "abandon", moteur });
    return null;
  }
  return t.arret ? null : dernier;
}

chrome.runtime.onStartup.addListener(relier);
chrome.runtime.onInstalled.addListener(relier);
chrome.alarms.onAlarm.addListener(relier);
void chrome.alarms.create("relier", { periodInMinutes: 1 });
relier();
