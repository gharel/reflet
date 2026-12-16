// Morceaux d'interface partagés par les écrans. Toute valeur affichée passe par esc().
import { dateHeure } from "./format";
import { I, iconeNiveau } from "./icones";
import type { Constat } from "./types";
import { esc } from "./ui";

const LIBELLES: Record<string, string> = {
  "a-traiter": "À traiter",
  "a-surveiller": "À surveiller",
  "en-ordre": "En ordre",
  information: "Information",
};

export function constats(liste: Constat[]): string {
  if (!liste.length) return "";
  return `<ul class="constats">${liste
    .map(
      (c) => `<li class="constat" data-niveau="${esc(c.niveau)}">${iconeNiveau(c.niveau)}
        <span class="constat__titre"><span class="sr">${esc(LIBELLES[c.niveau] ?? "")} : </span>${esc(c.titre)}</span>
        <span class="constat__detail">${esc(c.detail)}</span>
        <span class="constat__source">Source : ${esc(c.source)}</span></li>`,
    )
    .join("")}</ul>`;
}

/** Liste de valeurs ; les lignes vides sont omises. */
export function valeurs(lignes: [string, string | undefined | null, boolean?][]): string {
  const l = lignes.filter(([, v]) => v !== undefined && v !== null && v !== "");
  if (!l.length) return `<p class="muet petit">Aucune information publiée.</p>`;
  return `<dl class="valeurs">${l.map(([k, v, brut]) => `<dt>${esc(k)}</dt><dd>${brut ? v : esc(v)}</dd>`).join("")}</dl>`;
}

/** Lien vers une page web, ouvert dans le navigateur par le cœur (https seulement). */
export function lienExterne(adresse: string, texte?: string): string {
  return `<button type="button" class="lien" data-lien="${esc(adresse)}">${esc(texte ?? adresse)}<span class="sr"> (ouvre le navigateur)</span>${I.externe}</button>`;
}

export function chargement(texte: string): string {
  return `<p class="etat-chargement" role="status"><span class="rond" aria-hidden="true"></span>${esc(texte)}</p>`;
}

export function echec(titre: string, detail: string, relancer?: string): string {
  return `<div class="ui-alert ui-alert--destructive" role="alert">${I.aTraiter}<div><p class="ui-alert__title">${esc(titre)}</p>
    <p class="ui-alert__description">${esc(detail)}</p>${relancer ? `<p><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-relancer="${esc(relancer)}">${I.relire}Réessayer</button></p>` : ""}</div></div>`;
}

export function source(nom: string, le: string, lien?: string): string {
  return `<p class="tres-petit muet">Source : ${lien ? lienExterne(lien, nom) : esc(nom)}, lue le ${esc(dateHeure(le))}.</p>`;
}

export function aRelire(): string {
  return `<span class="a-relire">${I.information}Contenu écrit pour Reflet, à relire</span>`;
}

export function teteEcran(titre: string, intro?: string, actions = ""): string {
  return `<header class="ecran__tete"><h1 tabindex="-1">${esc(titre)}</h1>${intro ? `<p>${esc(intro)}</p>` : ""}${
    actions ? `<div class="ecran__actions">${actions}</div>` : ""
  }</header>`;
}

/** Liens vers les parties d'un écran long ; `brancherSommaire` les fait défiler. */
export function sommaire(titre: string, parties: [string, string][]): string {
  return `<nav class="sommaire" aria-label="${esc(titre)}">${parties.map(([id, t]) => `<a href="#${esc(id)}" data-ancre="${esc(id)}">${esc(t)}</a>`).join("")}</nav>`;
}

/** Les ancres internes défilent sans changer l'adresse de l'écran. */
export function brancherSommaire(zone: HTMLElement) {
  zone.addEventListener("click", (ev) => {
    const a = (ev.target as HTMLElement).closest<HTMLAnchorElement>("[data-ancre]");
    if (!a) return;
    ev.preventDefault();
    const cible = document.getElementById(a.dataset.ancre!);
    if (cible instanceof HTMLDetailsElement) cible.open = true;
    cible?.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "start" });
    cible?.setAttribute("tabindex", "-1");
    cible?.focus({ preventScroll: true });
  });
}
