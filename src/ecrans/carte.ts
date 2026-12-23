// Onglet « Carte » (spec 017) : le dessin, puis la même information en liste.
import { type Carte, disposer, type Donnee, estErrone, type Source } from "../carte";
import { lienExterne } from "../composants";
import { dateLongue, pluriel } from "../format";
import { I } from "../icones";
import type { PageTrouvee } from "../types";
import { $$, esc } from "../ui";

const GENRES: Record<Source["genre"], string> = { site: "Site", compte: "Compte", fuite: "Fuite", registre: "Registre" };
const LARGEUR = 660;
const COL = 178;
const PAS = 38;
/** Donnée mise en avant, gardée quand l'écran se redessine. */
let choisie = "";

/** Une seule graphie du nom suffit à la reconnaître. */
const valeur = (d: Donnee) => (d.cle === "naissance" ? dateLongue(d.valeur) : d.cle === "nom" ? d.valeur.split(", ")[0] : d.valeur);
const libelle = (d: Donnee) => (estErrone(d) ? "Numéro erroné" : d.libelle).replace("Numéro de téléphone", "Téléphone").replace("Adresse de courriel", "Courriel");
const couper = (t: string, n: number) => (t.length > n ? `${t.slice(0, n - 1).replace(/[\s.,-]+$/, "")}…` : t);

function dessin(c: Carte): string {
  const { gauche, droite } = disposer(c.sources, c.donnees);
  const h = Math.max(gauche.length, droite.length, c.donnees.length * 1.3) * PAS + 8;
  const place = (i: number, n: number, pas: number) => (h - n * pas) / 2 + i * pas + pas / 2;
  const centre = (LARGEUR - COL) / 2;
  const yd = new Map(c.donnees.map((d, i) => [d.cle, place(i, c.donnees.length, PAS * 1.3)]));
  const cote = (l: Source[], droit: boolean) =>
    l
      .map((s, i) => {
        const y = place(i, l.length, PAS);
        const x = droit ? LARGEUR - COL : 0;
        const bord = droit ? x : COL;
        const arrivee = droit ? centre + COL : centre;
        const milieu = (bord + arrivee) / 2;
        const traits = s.cles.map((k) => `<path data-trait="${esc(k)}" d="M${bord} ${y}C${milieu} ${y} ${milieu} ${yd.get(k)} ${arrivee} ${yd.get(k)}"/>`).join("");
        return `<g class="carte__source" data-cles="${esc(s.cles.join(" "))}">${traits}<rect x="${x + 0.5}" y="${y - 14}" width="${COL - 1}" height="28" rx="8"/><text x="${x + 10}" y="${y + 4}">${esc(couper(s.nom, 23))}</text></g>`;
      })
      .join("");
  const coeur = c.donnees
    .map((d) => {
      const y = yd.get(d.cle)!;
      return `<g class="carte__donnee" data-cles="${esc(d.cle)}"><rect x="${centre}" y="${y - 20}" width="${COL}" height="40" rx="10"/><text class="carte__libelle" x="${centre + 12}" y="${y - 4}">${esc(libelle(d))}</text><text x="${centre + 12}" y="${y + 12}">${esc(couper(valeur(d), 22))}</text></g>`;
    })
    .join("");
  return `<svg class="carte" viewBox="0 0 ${LARGEUR} ${h}" aria-hidden="true">${cote(gauche, false)}${cote(droite, true)}${coeur}</svg>`;
}

function phrase(e: Carte["chemins"][number]): string {
  const nom = (d: Donnee) => `<strong>${esc(valeur(d))}</strong>`;
  return `De ${nom(e[0].donnee)} à ${e
    .slice(1)
    .map((x) => `${nom(x.donnee)} par ${lienExterne(x.adresse, couper(x.par, 60))}`)
    .join(", puis à ")}`;
}

function liste(c: Carte): string {
  const par = new Map(c.donnees.map((d) => [d.cle, d]));
  return `<table class="tableau" id="liste-carte"><thead><tr><th scope="col">Où</th><th scope="col">Ce qui y figure</th></tr></thead><tbody>${c.sources
    .map(
      (s) => `<tr data-cles="${esc(s.cles.join(" "))}"><th scope="row">${esc(s.nom)}<br><span class="tres-petit muet">${GENRES[s.genre]}${s.pages.length > 1 ? `, ${esc(pluriel(s.pages.length, "page", "pages"))}` : ""}</span></th>
      <td>${s.cles.map((k) => `${esc(libelle(par.get(k)!))} : ${esc(valeur(par.get(k)!))}`).join("<br>")}</td></tr>`,
    )
    .join("")}</tbody></table>`;
}

/** La page publie un numéro erroné à côté de votre nom : elle se corrige. */
export const erronee = (p: PageTrouvee) => p.montre.includes("Numéro erroné");

/** Ce qu'on demande pour ces pages, le même mot dans « Trouvé » et sur la carte. */
export const verbeDemande = (l: PageTrouvee[]) => (l.some(erronee) ? "Demander la correction" : "Demander le retrait");

export function carte(c: Carte, cherche: boolean): string {
  if (!c.sources.length)
    return `<section class="ui-card" aria-labelledby="t-carte"><h2 id="t-carte">Carte de vos données</h2><p class="rappel">${I.information}<span>${
      cherche ? "Aucune page trouvée ne montre une donnée de votre profil : il n’y a rien à relier." : `La carte se dessine à partir de ce que Reflet trouve. Lancez « Tout vérifier » dans <a class="lien" href="#exposees">Trouvé</a>.`
    }</span></p></section>`;
  const enPlus = c.sources.length - 24;
  const aCouper = (p: PageTrouvee) => {
    const verbe = verbeDemande([p]);
    return `<li class="page"><div class="page__tete">${lienExterne(p.adresse, p.titre || p.hote)}<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-demander="${esc(p.adresse)}" aria-label="${verbe}, ${esc(p.titre || p.hote)}">${I.courriel}${verbe}</button></div>
      <p class="petit muet">${esc(p.hote.replace(/^www\./, ""))} montre ensemble : ${esc(p.montre.join(", ").toLowerCase())}.</p></li>`;
  };
  return `${
    c.couper.length
      ? `<section class="ui-card" aria-labelledby="t-couper"><h2 id="t-couper">À couper en premier</h2>
      <p class="petit">${c.couper.length > 1 ? "Ces pages relient" : "Cette page relie"} le plus de données entre elles. Sans ${c.couper.length > 1 ? "elles" : "elle"}, on remonte moins facilement jusqu’à vous.</p>
      <ol class="domaine__pages carte__couper">${c.couper.map(aCouper).join("")}</ol></section>`
      : ""
  }
  ${c.chemins.length ? `<section class="ui-card" aria-labelledby="t-chemins"><h2 id="t-chemins">Comment on remonte jusqu’à vous</h2><ul class="liste petit">${c.chemins.map((e) => `<li>${phrase(e)}.</li>`).join("")}</ul></section>` : ""}
  <section class="ui-card" aria-labelledby="t-carte"><h2 id="t-carte">Carte de vos données</h2>
    <p class="petit">Au centre, vos données. Autour, les endroits qui les montrent. Choisissez une donnée pour suivre ses liens.</p>
    <div class="ligne-actions carte__choix" role="group" aria-label="Donnée à suivre">${c.donnees
      .map((d) => `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-suivre="${esc(d.cle)}" aria-pressed="${d.cle === choisie}">${esc(valeur(d))}</button>`)
      .join("")}</div>
    ${dessin(c)}
    ${enPlus > 0 ? `<p class="petit muet">24 endroits dessinés. ${esc(pluriel(enPlus, "autre figure", "autres figurent"))} dans la liste.</p>` : ""}
    <h3 class="carte__liste">La même chose en liste</h3>
    ${liste(c)}</section>`;
}

/** Met en avant les liens de la donnée choisie, dans le dessin et dans la liste. */
export function brancherCarte(main: HTMLElement) {
  const boutons = $$<HTMLButtonElement>("[data-suivre]", main);
  if (!boutons.some((b) => b.dataset.suivre === choisie)) choisie = "";
  const montrer = () => {
    for (const b of boutons) b.setAttribute("aria-pressed", String(b.dataset.suivre === choisie));
    const voisins = new Set<string>();
    for (const g of $$<SVGGElement>(".carte__source", main)) {
      const cles = g.dataset.cles!.split(" ");
      const lie = !choisie || cles.includes(choisie);
      g.classList.toggle("carte--eteint", !lie);
      if (lie) for (const c of cles) voisins.add(c);
    }
    for (const g of $$<SVGGElement>(".carte__donnee", main)) {
      g.classList.toggle("carte--eteint", !voisins.has(g.dataset.cles!));
      g.classList.toggle("carte--choisie", g.dataset.cles === choisie);
    }
    for (const t of $$<SVGPathElement>("[data-trait]", main)) t.classList.toggle("carte--suivi", t.dataset.trait === choisie);
    for (const l of $$<HTMLTableRowElement>("#liste-carte tr[data-cles]", main)) l.hidden = !!choisie && !l.dataset.cles!.split(" ").includes(choisie);
  };
  for (const b of boutons)
    b.addEventListener("click", () => {
      choisie = choisie === b.dataset.suivre ? "" : b.dataset.suivre!;
      montrer();
    });
  montrer();
}
