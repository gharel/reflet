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
      ${f.detail ? `<p class="petit muet">${esc(f.detail)}</p>` : ""}
      ${f.chemin ? `<p class="chemin"><span class="muet">Chemin :</span> ${esc(f.chemin)}</p>` : ""}
      ${f.lien ? `<p>${lienExterne(f.lien, "Ouvrir le réglage ou l’aide officielle")}</p>` : ""}
      <p class="tres-petit muet">${vieux ? "Chemin à revérifier : les menus des services changent souvent." : `${f.chemin ? "Chemin vérifié" : "Conseil vérifié"} le ${esc(dateLongue(f.verifie))}.`} ${aRelire()}</p>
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
  let filtre: "a-faire" | "tout" = "a-faire";
  const rendre = (focaliser?: string) => {
    const toutes = v.themes.flatMap((t) => t.fiches);
    const utilesTout = toutes.filter((f) => etatDe(f, v) !== "sans-objet").length;
    const faitesTout = toutes.filter((f) => etatDe(f, v) === "fait").length;
    const pctTout = utilesTout ? Math.round((faitesTout / utilesTout) * 100) : 100;
    const sections = v.themes.map((t) => {
      const etats = t.fiches.map((f) => etatDe(f, v));
      const utiles = etats.filter((e) => e !== "sans-objet").length;
      const faites = etats.filter((e) => e === "fait").length;
      const pct = utiles ? Math.round((faites / utiles) * 100) : 100;
      const ordre = [...t.fiches].sort((a, b) => rang(etatDe(a, v)) - rang(etatDe(b, v)));
      const visibles = filtre === "tout" ? ordre : ordre.filter((f) => etatDe(f, v) === "a-faire");
      const cachees = ordre.length - visibles.length;
      return `<section class="section" aria-labelledby="t-${esc(t.id)}">
        <div class="theme-tete"><h2 id="t-${esc(t.id)}">${esc(t.titre)}</h2>
          <span class="petit muet">${faites} sur ${utiles} faits</span>
          <div class="jauge" role="img" aria-label="${faites} sur ${utiles}"><span style="width:${pct}%"></span></div>
          ${utiles && faites === utiles ? `<span class="ui-badge ui-badge--success">Thème terminé</span>` : ""}</div>
        ${t.intro ? `<p class="petit muet">${esc(t.intro)}</p>` : ""}
        ${visibles.length ? `<ul class="fiches">${visibles.map((f) => ficheHtml(f, etatDe(f, v))).join("")}</ul>` : ""}
        ${cachees ? `<p class="petit muet">${cachees === 1 ? "1 fiche faite ou sans objet masquée" : `${cachees} fiches faites ou sans objet masquées`}. <button type="button" class="lien" data-tout>Tout afficher</button></p>` : ""}
      </section>`;
    });
    main.innerHTML = `<section class="ecran">${teteEcran(
      "Hygiène numérique",
      "Des réglages à faire compte par compte. Reflet vous guide, vous agissez dans chaque service. Les fiches suivent les services cochés dans votre profil.",
    )}
      <div class="ui-card resume-hygiene">
        <div><p class="chiffre-grand">${pctTout}\u00a0%</p><p class="petit muet">${faitesTout} sur ${utilesTout} réglages faits</p></div>
        <div class="jauge jauge--large" role="img" aria-label="${faitesTout} sur ${utilesTout}"><span style="width:${pctTout}%"></span></div>
        <div class="ui-tabs" role="radiogroup" aria-label="Fiches affichées">
          <button type="button" class="ui-tabs__trigger" role="radio" aria-checked="${filtre === "a-faire"}" data-filtre="a-faire">À faire (${utilesTout - faitesTout})</button>
          <button type="button" class="ui-tabs__trigger" role="radio" aria-checked="${filtre === "tout"}" data-filtre="tout">Toutes (${toutes.length})</button>
        </div>
        <p class="petit muet">Il manque un service\u00a0? Cochez-le dans <a class="lien" href="#profil">votre profil</a>.</p>
      </div>
      ${utilesTout && faitesTout === utilesTout && filtre === "a-faire" ? `<p class="rappel">${I.enOrdre}<span>Tous vos réglages sont faits. Revenez dans quelques mois\u00a0: les services changent leurs menus et leurs réglages par défaut.</span></p>` : ""}
      ${sections.join("")}</section>`;
    for (const d of $$<HTMLDetailsElement>("details.fiche", main)) {
      if (ouvertes.has(d.dataset.id!)) d.open = true;
      d.addEventListener("toggle", () => (d.open ? ouvertes.add(d.dataset.id!) : ouvertes.delete(d.dataset.id!)));
    }
    for (const b of $$<HTMLButtonElement>("[data-filtre]", main))
      b.addEventListener("click", () => {
        filtre = b.dataset.filtre as typeof filtre;
        rendre();
        main.querySelector<HTMLElement>(`[data-filtre="${filtre}"]`)?.focus();
      });
    for (const b of $$<HTMLButtonElement>("[data-tout]", main))
      b.addEventListener("click", () => {
        filtre = "tout";
        const y = window.scrollY;
        rendre();
        window.scrollTo(0, y);
      });
    for (const b of $$<HTMLButtonElement>("[data-etat].ui-tabs__trigger", main)) {
      b.addEventListener("click", async () => {
        const id = b.closest<HTMLElement>("details")!.dataset.id!;
        try {
          await api.hygieneMarquer(id, b.dataset.etat!);
          v.etats[id] = { etat: b.dataset.etat!, le: new Date().toISOString() };
          let suivante: string | undefined;
          if (b.dataset.etat !== "a-faire") {
            ouvertes.delete(id);
            // La fiche suivante à faire du même thème s'ouvre : on enchaîne sans chercher.
            const theme = v.themes.find((t) => t.fiches.some((f) => f.id === id));
            suivante = theme?.fiches.find((f) => f.id !== id && etatDe(f, v) === "a-faire")?.id;
            if (suivante) ouvertes.add(suivante);
          }
          const y = window.scrollY;
          rendre(suivante ?? id);
          window.scrollTo(0, y);
          annoncer(b.dataset.etat === "fait" ? (suivante ? "Fait. Fiche suivante ouverte" : "Fiche marquée comme faite") : "État enregistré");
        } catch (e) {
          annoncer(erreur(e), "erreur");
        }
      });
    }
    if (focaliser) main.querySelector<HTMLElement>(`details[data-id="${CSS.escape(focaliser)}"] > summary`)?.focus({ preventScroll: true });
  };
  rendre();
}

function rang(e: string): number {
  return e === "a-faire" ? 0 : e === "fait" ? 1 : 2;
}
