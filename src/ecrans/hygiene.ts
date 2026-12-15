// Parcours d'hygiène numérique (spec 003) : fiches par thème, trois états, sans note globale.
import { api } from "../api";
import { aRelire, lienExterne, teteEcran } from "../composants";
import { dateLongue, joursDepuis } from "../format";
import { I } from "../icones";
import type { Fiche, HygieneVue } from "../types";
import { $$, annoncer, erreur, esc } from "../ui";

export function concerne(f: Fiche, services: string[]): boolean {
  return !f.services.length || f.services.some((s) => services.includes(s));
}

/** État d'une fiche : celui choisi, sinon « sans-objet » si aucun service coché ne la concerne. */
export function etatDe(f: Fiche, v: Pick<HygieneVue, "etats" | "services">): string {
  return v.etats[f.id]?.etat ?? (concerne(f, v.services) ? "a-faire" : "sans-objet");
}

function ficheHtml(f: Fiche, etat: string): string {
  const vieux = !f.verifie || (joursDepuis(f.verifie) ?? 999) > 183;
  const icone = etat === "fait" ? I.enOrdre : etat === "sans-objet" ? I.information : I.aSurveiller;
  return `<li><details class="fiche" data-etat="${esc(etat)}" data-id="${esc(f.id)}">
    <summary>${icone}<span class="fiche__titre">${esc(f.titre)}</span><span class="ui-badge ${etat === "fait" ? "ui-badge--success" : "ui-badge--outline"}">${etat === "fait" ? "Fait" : etat === "sans-objet" ? "Ne me concerne pas" : "À faire"}</span></summary>
    <div class="fiche__corps">
      <p><strong>Le risque.</strong> ${esc(f.risque)}</p>
      <p><strong>Le geste.</strong> ${esc(f.geste)}</p>
      ${f.chemin ? `<p class="chemin"><span class="muet">Chemin :</span> ${esc(f.chemin)}</p>` : ""}
      ${f.lien ? `<p>${lienExterne(f.lien, "Ouvrir le réglage ou l’aide officielle")}</p>` : ""}
      <p class="tres-petit muet">${vieux ? "Chemin à revérifier : les menus des services changent souvent." : `Chemin vérifié le ${esc(dateLongue(f.verifie))}.`} ${aRelire()}</p>
      <div class="ui-tabs" role="radiogroup" aria-label="État de la fiche">
        ${[
          ["a-faire", "À faire"],
          ["fait", "Fait"],
          ["sans-objet", "Ne me concerne pas"],
        ]
          .map(([v, l]) => `<button type="button" class="ui-tabs__trigger" role="radio" aria-checked="${etat === v}" data-etat="${v}">${l}</button>`)
          .join("")}
      </div>
    </div></details></li>`;
}

export async function afficher(main: HTMLElement) {
  const v = await api.hygieneLire();
  const ouvertes = new Set<string>();
  const rendre = () => {
    const sections = v.themes.map((t) => {
      const etats = t.fiches.map((f) => etatDe(f, v));
      const utiles = etats.filter((e) => e !== "sans-objet").length;
      const faites = etats.filter((e) => e === "fait").length;
      const pct = utiles ? Math.round((faites / utiles) * 100) : 100;
      const ordre = [...t.fiches].sort((a, b) => rang(etatDe(a, v)) - rang(etatDe(b, v)));
      return `<section class="section" aria-labelledby="t-${esc(t.id)}">
        <div class="theme-tete"><h2 id="t-${esc(t.id)}">${esc(t.titre)}</h2>
          <span class="petit muet">${faites} sur ${utiles} faits</span>
          <div class="jauge" role="img" aria-label="${faites} sur ${utiles}"><span style="width:${pct}%"></span></div></div>
        ${t.intro ? `<p class="petit muet">${esc(t.intro)}</p>` : ""}
        <ul class="fiches">${ordre.map((f) => ficheHtml(f, etatDe(f, v))).join("")}</ul></section>`;
    });
    main.innerHTML = `<section class="ecran">${teteEcran(
      "Hygiène numérique",
      "Des réglages à faire compte par compte. Reflet vous guide, vous agissez dans chaque service. Les fiches suivent les services cochés dans votre profil.",
    )}${sections.join("")}</section>`;
    for (const d of $$<HTMLDetailsElement>("details.fiche", main)) {
      if (ouvertes.has(d.dataset.id!)) d.open = true;
      d.addEventListener("toggle", () => (d.open ? ouvertes.add(d.dataset.id!) : ouvertes.delete(d.dataset.id!)));
    }
    for (const b of $$<HTMLButtonElement>("[data-etat].ui-tabs__trigger", main)) {
      b.addEventListener("click", async () => {
        const id = b.closest<HTMLElement>("details")!.dataset.id!;
        try {
          await api.hygieneMarquer(id, b.dataset.etat!);
          v.etats[id] = { etat: b.dataset.etat!, le: new Date().toISOString() };
          if (b.dataset.etat !== "a-faire") ouvertes.delete(id);
          const y = window.scrollY;
          rendre();
          window.scrollTo(0, y);
          annoncer(b.dataset.etat === "fait" ? "Fiche marquée comme faite" : "État enregistré");
        } catch (e) {
          annoncer(erreur(e), "erreur");
        }
      });
    }
  };
  rendre();
}

function rang(e: string): number {
  return e === "a-faire" ? 0 : e === "fait" ? 1 : 2;
}
