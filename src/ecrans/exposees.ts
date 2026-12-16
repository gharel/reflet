// Mes données exposées (specs 010 à 012) : ce que la vérification a trouvé, les demandes de retrait
// et l'état de chaque donnée du profil, en trois onglets.
import { api } from "../api";
import { aRelire, lienExterne, teteEcran } from "../composants";
import { dateLongue, pluriel } from "../format";
import { I } from "../icones";
import { relire } from "../navigation";
import type { Compte, Demarche, ExpositionVue, LigneDonnee, PageTrouvee, Recherche, Trouvaille, VeilleVue } from "../types";
import { $$, annoncer, erreur, esc } from "../ui";
import { carteVerification } from "../verification";
import * as demandes from "./demandes";

const SENSIBLES = ["Numéro de téléphone", "Numéro erroné", "Adresse postale", "Date de naissance", "Adresse de courriel"];
const ETATS: Record<string, string> = { "a-demander": "Demande à envoyer", demandee: "Demande envoyée", retiree: "Retirée", refusee: "Refusée" };
/** Cartes montrées d'emblée ; les suivantes se déplient. */
const MONTREES = 8;

const CAS: [string, string][] = [
  ["page-web", "Une page publie vos données"],
  ["numero-errone", "Un numéro erroné à côté de votre nom"],
  ["annuaire", "Les annuaires"],
  ["demarchage", "Le démarchage"],
  ["fuite", "Les fuites de données"],
  ["identite", "Pièce d’identité"],
  ["banque", "Coordonnées bancaires"],
];

type Onglet = "trouve" | "demandes" | "donnees";
let ongletClique = false;

const sensible = (p: PageTrouvee) => p.autre_numero || p.montre.some((m) => SENSIBLES.includes(m));
const sansBarre = (a: string) => a.replace(/#.*$/, "").replace(/\/$/, "");
const erronee = (p: PageTrouvee) => p.montre.includes("Numéro erroné");

/** La trouvaille à enregistrer quand l'utilisateur demande le retrait d'une page. */
function enTrouvaille(p: PageTrouvee): Trouvaille {
  const montre = p.montre.filter((m) => SENSIBLES.includes(m));
  return {
    ...demandes.VIDE, adresse: p.adresse, montre: montre.length ? montre : ["Autre"],
    souhait: erronee(p) ? "corriger" : "retirer", numero: p.numero, deja_lue: p.dans_page,
  };
}

function page(p: PageTrouvee, demande: Trouvaille | undefined, titre: "h3" | "h4", actions = ""): string {
  return `<div class="page" data-page="${esc(p.adresse)}">
    <div class="section__tete"><${titre} class="ui-card__title">${esc(p.titre || p.hote)}</${titre}>
      ${p.nouvelle ? `<span class="ui-badge">Nouveau</span>` : ""}${demande ? `<span class="ui-badge ui-badge--outline">${esc(ETATS[demande.etat] ?? demande.etat)}</span>` : ""}</div>
    <p class="petit muet mono page__adresse">${esc(p.adresse)}</p>
    <p class="page__montre">${p.montre.map((m) => `<span class="ui-badge ${SENSIBLES.includes(m) ? "ui-badge--destructive" : "ui-badge--outline"}">${esc(m)}</span>`).join("")}${p.autre_numero ? `<span class="ui-badge ui-badge--destructive">Numéro inconnu</span>` : ""}${p.montre.length ? "" : `<span class="ui-badge ui-badge--outline">À vérifier</span>`}</p>
    ${p.extrait ? `<p class="petit">${esc(p.extrait)}</p>` : ""}
    ${p.lue ? "" : `<p class="petit muet">${p.montre.length ? "Page que Reflet n’a pas pu lire : jugée sur l’extrait du moteur." : "Le moteur la propose, mais Reflet n’a pas pu la lire : ouvrez-la pour vérifier."}</p>`}
    <div class="ligne-actions">${actions}${lienExterne(p.adresse, "Ouvrir la page")}
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ecarter="${esc(p.adresse)}">Ce n’est pas moi</button></div></div>`;
}

/** Une carte par site : ses pages partagent la même demande. */
function parSite(pages: PageTrouvee[], dem: Map<string, Trouvaille>): string[] {
  const sites = new Map<string, PageTrouvee[]>();
  for (const p of pages) {
    const cle = p.hote.replace(/^www\./, "");
    sites.set(cle, [...(sites.get(cle) ?? []), p]);
  }
  return [...sites].map(([hote, l]) => {
    const reste = l.filter((p) => !dem.has(sansBarre(p.adresse)));
    const faite = l.map((p) => dem.get(sansBarre(p.adresse))).find(Boolean);
    const verbe = reste.some(erronee) ? "Demander la correction" : "Demander le retrait";
    const actions = `${reste.length ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-demander>${I.courriel}${verbe}${reste.length > 1 ? ` (${reste.length} pages)` : ""}</button>` : ""}${faite ? `<a class="ui-btn ui-btn--outline ui-btn--sm" href="#exposees/demandes">Voir la demande</a>` : ""}`;
    if (l.length === 1) return `<li class="ui-card" data-site="${esc(hote)}">${page(l[0], faite, "h3", actions)}</li>`;
    return `<li class="ui-card" data-site="${esc(hote)}">
      <h3 class="petit muet">${esc(hote)}, ${l.length} pages</h3>
      ${l.map((p) => page(p, dem.get(sansBarre(p.adresse)), "h4")).join("")}
      <div class="ligne-actions">${actions}</div></li>`;
  });
}

function comptes(l: Compte[]): string {
  return `<table class="tableau"><thead><tr><th scope="col">Service</th><th scope="col">Votre identifiant</th><th scope="col"><span class="sr">Actions</span></th></tr></thead><tbody>${l
    .map(
      (c) => `<tr data-compte><th scope="row">${esc(c.service)}${c.nouveau ? ` <span class="ui-badge">Nouveau</span>` : ""}</th><td class="mono">${esc(c.identifiant)}</td>
      <td><div class="ligne-actions">${lienExterne(c.adresse, "Voir le profil")}<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ecarter="${esc(c.adresse)}" aria-label="Ce n’est pas moi, ${esc(c.service)}">Ce n’est pas moi</button></div></td></tr>`,
    )
    .join("")}</tbody></table>`;
}

function tableauRecherches(liste: Recherche[]): string {
  const groupes = new Map<string, Map<string, Recherche[]>>();
  for (const r of liste) {
    const g = groupes.get(r.groupe) ?? new Map<string, Recherche[]>();
    const memes = g.get(r.titre) ?? [];
    if (!memes.some((x) => x.adresse === r.adresse)) g.set(r.titre, [...memes, r]);
    groupes.set(r.groupe, g);
  }
  return [...groupes]
    .map(
      ([g, m]) => `<div class="section"><h3 class="petit muet">${esc(g)}</h3><table class="tableau tableau--recherches"><tbody>${[...m]
        .map(([t, l]) => `<tr><td>${esc(t)}</td><td><div class="ligne-actions">${l.map((r) => lienExterne(r.adresse, r.moteur)).join("")}</div></td></tr>`)
        .join("")}</tbody></table></div>`,
    )
    .join("");
}

function trouve(v: VeilleVue, dem: Map<string, Trouvaille>, aLaMain: Recherche[]): string {
  const b = v.bilan;
  // Les nouvelles d'abord ; le cœur a déjà trié par gravité.
  const pages = [...(b?.pages ?? [])].sort((x, y) => Number(y.nouvelle) - Number(x.nouvelle));
  const graves = pages.filter(sensible);
  const citent = pages.filter((p) => !sensible(p) && p.montre.length);
  const illisibles = pages.filter((p) => !p.montre.length);
  const cartes = parSite(graves, dem);
  const suite = (id: string, l: PageTrouvee[], titre: string, aide: string) => {
    if (!l.length) return "";
    const c = parSite(l, dem);
    return `<h2 id="${id}">${esc(titre)}</h2><p class="petit muet">${esc(aide)}</p><ul class="fiches">${c.slice(0, MONTREES).join("")}</ul>
      ${c.length > MONTREES ? `<details class="replie"><summary>${esc(pluriel(c.length - MONTREES, "autre site", "autres sites"))}</summary><ul class="fiches">${c.slice(MONTREES).join("")}</ul></details>` : ""}`;
  };
  const ecartees = v.ecartees.length + v.comptes_ecartes.length;
  return `${
    b
      ? `<section class="section" id="resultats" aria-labelledby="t-pages"><h2 id="t-pages">${graves.length ? esc(pluriel(graves.length, "page montre vos coordonnées", "pages montrent vos coordonnées")) : "Aucune page trouvée ne montre vos coordonnées"}</h2>
      ${b.disparues.length ? `<p class="rappel">${I.enOrdre}<span>${esc(pluriel(b.disparues.length, "page que Reflet connaissait ne montre", "pages que Reflet connaissait ne montrent"))} plus rien de vous.</span></p>` : ""}
      ${cartes.length ? `<ul class="fiches">${cartes.slice(0, MONTREES).join("")}</ul>` : ""}
      ${cartes.length > MONTREES ? `<details class="replie"><summary>${esc(pluriel(cartes.length - MONTREES, "autre site", "autres sites"))}</summary><ul class="fiches">${cartes.slice(MONTREES).join("")}</ul></details>` : ""}
      ${suite("t-citent", citent, pluriel(citent.length, "page cite votre nom ou un pseudo", "pages citent votre nom ou un pseudo"), "Sans coordonnées. Ce peut être un homonyme.")}
      ${suite("t-illisibles", illisibles, pluriel(illisibles.length, "page à vérifier vous-même", "pages à vérifier vous-même"), "Souvent des réseaux sociaux, fermés aux logiciels.")}
      <p class="petit muet">${esc(pluriel(b.questions, "recherche", "recherches"))}${b.restantes ? ` (${esc(pluriel(b.restantes, "autre reste", "autres restent"))} à faire)` : ""} le ${esc(dateLongue(b.le))}, ${esc(pluriel(b.ecartees, "page écartée", "pages écartées"))} (rien de votre profil dedans). Un moteur ne voit pas tout : les réseaux sociaux fermés et les annuaires lui échappent souvent.</p></section>`
      : ""
  }
  ${
    v.comptes.length
      ? `<section class="ui-card" aria-labelledby="t-comptes"><h2 id="t-comptes">${esc(pluriel(v.comptes.length, "compte existe", "comptes existent"))} à vos pseudos</h2>
      <p class="petit">Un pseudo peut appartenir à quelqu’un d’autre : ouvrez le profil pour vérifier. Si c’est un vieux compte à vous, connectez-vous et supprimez-le, il peut fuir à son tour.</p>
      ${comptes(v.comptes)}</section>`
      : ""
  }
  ${
    ecartees
      ? `<details class="ui-card replie"><summary>${esc(pluriel(ecartees, "résultat écarté", "résultats écartés"))} (« Ce n’est pas moi »)</summary><ul class="liste-ecartes">${[
          ...v.ecartees.map((p) => [p.adresse, p.titre || p.hote]),
          ...v.comptes_ecartes.map((c) => [c.adresse, `${c.service}, ${c.identifiant}`]),
        ]
          .map(([a, t]) => `<li><span><strong>${esc(t)}</strong><br><span class="petit muet mono page__adresse">${esc(a)}</span></span><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-remettre="${esc(a)}">Remettre</button></li>`)
          .join("")}</ul></details>`
      : ""
  }
  <details class="ui-card replie" id="a-la-main"><summary>Chercher à la main dans votre navigateur (Google, Bing, annuaires, photos)</summary><div class="section">
    <p class="petit muet">Une page gênante ? <a class="lien" href="#exposees/demandes/nouvelle">Notez-la</a> pour préparer le courrier.</p>
    ${tableauRecherches(aLaMain)}
  </div></details>`;
}

function badge(l: LigneDonnee): string {
  if (l.etat === "exposee") return `<span class="ui-badge ui-badge--destructive">Exposée</span>`;
  if (l.etat === "rien") return `<span class="ui-badge ui-badge--success">Rien trouvé</span>`;
  if (l.etat === "partiel") return `<span class="ui-badge ui-badge--outline">Recherche incomplète</span>`;
  return `<span class="ui-badge ui-badge--outline">Pas encore cherchée</span>`;
}

function detail(l: LigneDonnee): string {
  const v: string[] = [];
  if (l.pages) v.push(`<a class="lien" href="#exposees">Sur ${esc(pluriel(l.pages, "page", "pages"))}</a>`);
  if (l.fuites) v.push(`<a class="lien" href="#fuites">${esc(pluriel(l.fuites, "fuite", "fuites"))} à traiter</a>`);
  if (!v.length && l.le) v.push(`Le ${esc(dateLongue(l.le))}`);
  if (l.genre === "telephone" && l.nature) v.push(esc(l.nature));
  if (l.genre === "naissance" || l.genre === "adresse") v.push("Jamais envoyée : comparée aux pages sur votre ordinateur");
  return v.join(". ") + (v.length ? "." : "");
}

function listeDemarches(liste: Demarche[]): string {
  return CAS.filter(([c]) => liste.some((d) => d.cas === c))
    .map(
      ([c, titre]) => `<details class="replie"><summary>${esc(titre)}</summary><ul class="fiches">${liste
        .filter((d) => d.cas === c)
        .map(
          (d) => `<li class="fiche"><div class="fiche__corps fiche__corps--seul"><p><strong>${esc(d.titre)}</strong></p><p class="petit">${esc(d.texte)}</p>
            ${d.cas === "page-web" || d.cas === "numero-errone" ? `<p><a class="ui-btn ui-btn--outline ui-btn--sm" href="#exposees/demandes/nouvelle">${I.plus}Noter une page</a></p>` : ""}
            ${d.lien ? `<p>${lienExterne(d.lien, "Ouvrir la page officielle")}</p>` : ""}</div></li>`,
        )
        .join("")}</ul></details>`,
    )
    .join("");
}

function donnees(v: ExpositionVue): string {
  const n = v.lignes.filter((l) => l.etat === "exposee").length;
  return `<section class="ui-card" aria-labelledby="t-donnees">
      <div class="section__tete"><h2 id="t-donnees">${n ? esc(pluriel(n, "donnée exposée", "données exposées")) : "Vos données"}</h2><a class="ui-btn ui-btn--outline ui-btn--sm" href="#profil">${I.profil}Modifier le profil</a></div>
      ${
        v.lignes.length
          ? `<table class="tableau tableau--donnees"><thead><tr><th scope="col">Donnée</th><th scope="col">État</th><th scope="col">Détail</th></tr></thead><tbody>${v.lignes
              .map(
                (l) => `<tr data-cle="${esc(l.cle)}"><th scope="row"><span class="petit muet">${esc(l.libelle)}</span><br><span class="donnee__valeur${l.genre === "telephone" || l.genre === "courriel" ? " mono" : ""}">${esc(l.genre === "naissance" ? dateLongue(l.valeur) : l.valeur)}</span></th>
                <td>${badge(l)}</td><td class="petit">${detail(l)}</td></tr>`,
              )
              .join("")}</tbody></table>`
          : `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos numéros et vos adresses dans <a class="lien" href="#profil">votre profil</a>.</span></p>`
      }</section>
    <section class="ui-card" aria-labelledby="t-dem">
      <h2 id="t-dem">Effacer ou se protéger ${v.territoire === "metropole" ? "en métropole" : "en Nouvelle-Calédonie"}</h2>
      ${listeDemarches(v.demarches)}
      <p class="petit">${aRelire()} Les démarches et les liens sont à vérifier avant de vous y fier.</p>
    </section>`;
}

export async function afficher(main: HTMLElement, param = "") {
  const [premier, ...reste] = param.split("/");
  const onglet: Onglet = premier === "demandes" || premier === "donnees" ? premier : "trouve";
  const [v, veille, vue, recherches] = await Promise.all([api.expositionLire(), api.veilleLire(), api.trouvaillesLire(), api.recherchesLire()]);
  const dem = new Map(vue.trouvailles.map((t) => [sansBarre(t.adresse), t]));
  const ouvertes = vue.trouvailles.filter(demandes.ouverte).length;
  const onglets: [Onglet, string, string][] = [
    ["trouve", "#exposees", `Trouvé${veille.bilan ? ` (${veille.bilan.pages.length})` : ""}`],
    ["demandes", "#exposees/demandes", `Mes demandes${ouvertes ? ` (${ouvertes})` : ""}`],
    ["donnees", "#exposees/donnees", "Mes données"],
  ];
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Mes données exposées", "Où votre nom, vos numéros et vos adresses apparaissent, et comment les faire effacer.")}
    <nav class="ui-tabs ui-tabs--block onglets" aria-label="Mes données exposées">${onglets
      .map(([id, h, t]) => `<a class="ui-tabs__trigger" href="${h}" ${id === onglet ? 'aria-current="true"' : ""} data-onglet="${id}">${esc(t)}</a>`)
      .join("")}</nav>
    ${onglet === "trouve" ? carteVerification(veille.derniere, veille.questions) + trouve(veille, dem, [...v.recherches, ...recherches]) : ""}
    ${onglet === "donnees" ? donnees(v) : ""}
    ${onglet === "demandes" ? `<div data-demandes></div>` : ""}</section>`;

  for (const a of $$<HTMLAnchorElement>("[data-onglet]", main)) a.addEventListener("click", () => (ongletClique = true));
  if (ongletClique) main.querySelector<HTMLElement>('[data-onglet][aria-current="true"]')?.focus({ preventScroll: true });
  ongletClique = false;

  if (onglet === "demandes") demandes.afficher(main.querySelector<HTMLElement>("[data-demandes]")!, vue, reste.join("/"));

  const ecarter = async (adresse: string, oui: boolean) => {
    try {
      await api.veilleEcarter(adresse, oui);
      await relire();
      annoncer(oui ? "Écarté. « Remettre » se trouve en bas de l’écran." : "Remis dans les résultats");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  };
  for (const b of $$<HTMLButtonElement>("[data-ecarter]", main)) b.addEventListener("click", () => void ecarter(b.dataset.ecarter!, true));
  for (const b of $$<HTMLButtonElement>("[data-remettre]", main)) b.addEventListener("click", () => void ecarter(b.dataset.remettre!, false));
  for (const li of $$<HTMLElement>("[data-site]", main))
    li.querySelector("[data-demander]")?.addEventListener("click", async (ev) => {
      (ev.currentTarget as HTMLButtonElement).disabled = true;
      const adresses = $$<HTMLElement>("[data-page]", li).map((x) => x.dataset.page);
      const pages = (veille.bilan?.pages ?? []).filter((p) => adresses.includes(p.adresse) && !dem.has(sansBarre(p.adresse)));
      try {
        let premiere: Trouvaille | undefined;
        for (const p of pages) {
          const t = await api.trouvailleEnregistrer(enTrouvaille(p));
          premiere ??= t;
        }
        annoncer(pages.length > 1 ? `${pages.length} pages ajoutées à vos demandes, un seul courrier` : "Page ajoutée à vos demandes, courrier prêt");
        if (premiere) location.hash = `#exposees/demandes/courrier-${premiere.id}`;
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
}
