// Démarrage de Reflet : styles, thème, navigation par ancre, écrans.
import "@fontsource-variable/inter";
import "./styles/socle-shadcn.css";
import "./styles/notes.css";
import "./styles/app.css";

import { api } from "./api";
import { pluriel } from "./format";
import { I } from "./icones";
import { aller, aProteger, ceQuiSeraitPerdu, enregistrerRouteur, proteger } from "./navigation";
import { initTheme } from "./theme";
import { surveiller } from "./typographie";
import { $, $$, annoncer, confirmer, erreur, esc } from "./ui";
import * as accueil from "./ecrans/accueil";
import * as courriel from "./ecrans/courriel";
import * as domaine from "./ecrans/domaine";
import * as entreprise from "./ecrans/entreprise";
import * as fuites from "./ecrans/fuites";
import * as hygiene from "./ecrans/hygiene";
import * as journal from "./ecrans/journal";
import * as premier from "./ecrans/premier";
import * as profil from "./ecrans/profil";
import * as rapports from "./ecrans/rapports";
import * as recherche from "./ecrans/recherche";
import * as reglages from "./ecrans/reglages";
import * as exposees from "./ecrans/exposees";

import { suivreVerification } from "./verification";

type Ecran = { afficher: (main: HTMLElement, param: string) => Promise<void> | void };

interface Entree { id: string; titre: string; icone: string; groupe?: string; bas?: boolean; parent?: string }

const ENTREES: Entree[] = [
  { id: "accueil", titre: "Accueil", icone: I.accueil },
  { id: "profil", titre: "Mon profil", icone: I.profil, groupe: "Moi" },
  { id: "fuites", titre: "Fuites de données", icone: I.fuite },
  { id: "exposees", titre: "Mes données exposées", icone: I.web },
  { id: "hygiene", titre: "Hygiène numérique", icone: I.hygiene },
  { id: "recherche", titre: "Rechercher", icone: I.recherche, groupe: "Entreprises et domaines" },
  { id: "courriel", titre: "Vérifier un courriel", icone: I.courriel },
  { id: "rapports", titre: "Rapports", icone: I.rapport, groupe: "Garder" },
  { id: "reglages", titre: "Réglages", icone: I.reglages, bas: true },
  { id: "journal", titre: "Journal des requêtes", icone: I.journal, bas: true },
];

const ECRANS: Record<string, Ecran> = {
  accueil, profil, fuites, exposees, hygiene, recherche, courriel, rapports, reglages, journal,
  entreprise, domaine, premier,
  // Ancien écran « Ce que le web montre », réuni à « Mes données exposées » (spec 012).
  web: { afficher: (_, p) => location.replace(`#exposees/demandes${p ? `/${p}` : ""}`) },
};
const PARENT: Record<string, string> = { entreprise: "recherche", domaine: "recherche" };

function construireNav() {
  const lien = (e: Entree) =>
    `<a href="#${e.id}" data-ecran="${e.id}">${e.icone}<span>${esc(e.titre)}</span><span class="nav__badge" data-badge="${e.id}" hidden></span></a>`;
  $("#nav").innerHTML = ENTREES.filter((e) => !e.bas)
    .map((e) => `${e.groupe ? `<p class="nav__groupe">${esc(e.groupe)}</p>` : ""}${lien(e)}`)
    .join("");
  $("#nav-bas").innerHTML = ENTREES.filter((e) => e.bas).map(lien).join("");
}

/** Pastilles de la navigation : ce qui attend un geste, détaillé au survol. */
async function rafraichirBadges() {
  try {
    const e = await api.etatInitial();
    const b = $('[data-badge="fuites"]');
    b.textContent = String(e.fuites_a_traiter);
    b.hidden = e.fuites_a_traiter === 0;
    b.title = pluriel(e.fuites_a_traiter, "fuite à traiter", "fuites à traiter");
    b.setAttribute("aria-label", b.title);
    const x = $('[data-badge="exposees"]');
    const suites = e.pages_a_traiter + e.a_demander + e.a_confirmer + e.a_relancer;
    x.textContent = String(suites);
    x.hidden = suites === 0;
    x.title = [
      e.pages_a_traiter && pluriel(e.pages_a_traiter, "page à traiter", "pages à traiter"),
      e.a_demander && pluriel(e.a_demander, "courrier à envoyer", "courriers à envoyer"),
      e.a_confirmer && pluriel(e.a_confirmer, "retrait à confirmer", "retraits à confirmer"),
      e.a_relancer && pluriel(e.a_relancer, "demande à relancer", "demandes à relancer"),
    ]
      .filter(Boolean)
      .join(", ");
    x.setAttribute("aria-label", x.title);
    const h = $('[data-badge="hygiene"]');
    const restant = e.hygiene_total - e.hygiene_faites;
    h.textContent = String(restant);
    h.hidden = restant <= 0;
    h.classList.add("nav__badge--neutre");
    h.title = pluriel(restant, "réglage à faire", "réglages à faire");
    h.setAttribute("aria-label", h.title);
  } catch {
    /* la pastille attendra */
  }
}

let premierFait = true;

async function router() {
  const brut = decodeURIComponent(location.hash.slice(1)) || "accueil";
  const [id, ...reste] = brut.split("/");
  let cle = id in ECRANS ? id : "accueil";
  if (!premierFait && cle !== "premier") cle = "premier";
  // Pendant le premier lancement, les autres écrans ne s'ouvrent pas : leur menu attend aussi.
  document.body.classList.toggle("est-premier", cle === "premier");
  proteger();
  const actif = PARENT[cle] ?? cle;
  for (const a of $$<HTMLAnchorElement>("#nav a, #nav-bas a")) {
    if (a.dataset.ecran === actif) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  const titre = ENTREES.find((e) => e.id === actif)?.titre;
  document.title = titre && cle !== "accueil" ? `${titre} · Reflet` : "Reflet";
  const main = $("#contenu-principal");
  main.innerHTML = "";
  try {
    await ECRANS[cle].afficher(main, reste.join("/"));
  } catch (e) {
    main.innerHTML = `<div class="ui-alert ui-alert--destructive" role="alert"><p class="ui-alert__title">Cet écran n’a pas pu s’afficher</p><p class="ui-alert__description">${esc(erreur(e))}</p></div>`;
  }
  const h1 = main.querySelector<HTMLElement>("h1");
  if (h1 && !main.contains(document.activeElement)) h1.focus({ preventScroll: true });
  window.scrollTo(0, 0);
}

/** Change d'écran, après accord si une saisie serait perdue. */
async function changerEcran(ev: HashChangeEvent) {
  if (!aProteger()) return router();
  const voulu = location.hash;
  const ici = new URL(ev.oldURL).hash;
  if (voulu === ici) return;
  history.replaceState(null, "", ici || "#accueil");
  if (document.querySelector("dialog[open]")) return;
  if (!(await confirmer("Quitter sans enregistrer ?", ceQuiSeraitPerdu(), "Quitter", true))) return;
  proteger();
  aller(voulu.slice(1) || "accueil");
}

async function demarrer() {
  $("#version").textContent = __VERSION__;
  initTheme();
  surveiller(document.body);
  construireNav();
  // Ctrl+K ou « / » : rechercher une entreprise ou un domaine, d'où que l'on soit.
  document.addEventListener("keydown", (ev) => {
    const cible = ev.target as HTMLElement;
    const saisie = cible.closest("input, textarea, select, [contenteditable]");
    if ((ev.ctrlKey && ev.key.toLowerCase() === "k") || (ev.key === "/" && !saisie)) {
      ev.preventDefault();
      if (location.hash.startsWith("#recherche")) document.querySelector<HTMLInputElement>("#saisie")?.focus();
      else aller("recherche");
    }
  });
  // Liens externes : toujours par le cœur, qui n'ouvre que https.
  document.addEventListener("click", (ev) => {
    const b = (ev.target as HTMLElement).closest<HTMLElement>("[data-lien]");
    if (!b) return;
    ev.preventDefault();
    api.ouvrirLien(b.dataset.lien ?? "").catch((e) => annoncer(erreur(e), "erreur"));
  });
  try {
    premierFait = (await api.etatInitial()).premier_lancement_fait;
  } catch (e) {
    annoncer(erreur(e), "erreur");
  }
  enregistrerRouteur(router);
  window.addEventListener("hashchange", (ev) => void changerEcran(ev));
  window.addEventListener("reflet:changement", () => void rafraichirBadges());
  window.addEventListener("reflet:premier-fait", () => {
    premierFait = true;
    aller("profil");
  });
  suivreVerification();
  await router();
  void rafraichirBadges();
}

void demarrer();
