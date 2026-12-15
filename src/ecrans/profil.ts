// Mon profil (spec 002) : un seul profil, le vôtre.
import { api } from "../api";
import { teteEcran } from "../composants";
import { I } from "../icones";
import { signalerChangement } from "../navigation";
import type { Profil } from "../types";
import { $, $$, annoncer, erreur, esc, occupe } from "../ui";

const MAX = 5;

function listeSaisie(id: string, libelle: string, valeurs: string[], type: string, exemple: string): string {
  const lignes = [...valeurs, ""].slice(0, MAX);
  return `<div class="ui-field"><span class="ui-label" id="l-${id}">${esc(libelle)}</span>
    <div class="liste-saisie" data-liste="${id}" aria-labelledby="l-${id}">${lignes
      .map(
        (v, i) =>
          `<div class="liste-saisie__ligne"><input class="ui-input" type="${type}" value="${esc(v)}" aria-label="${esc(libelle)} ${i + 1}" placeholder="${esc(exemple)}" autocomplete="off"></div>`,
      )
      .join("")}</div>
    <p class="ui-field__description">${MAX} au plus. Une ligne vide s’ajoute quand vous remplissez la dernière.</p></div>`;
}

export async function afficher(main: HTMLElement) {
  const e = await api.etatInitial();
  const p = e.profil;
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Mon profil", "Les identifiants que Reflet vérifie pour vous. Ils restent chiffrés sur cet ordinateur.")}
    <form class="formulaire" id="form-profil">
      <p class="rappel">${I.cadenas}<span>Ces identifiants doivent être les vôtres. Reflet ne vérifie pas d’autre personne que vous.</span></p>
      <div class="champs-2">
        <div class="ui-field"><label class="ui-label" for="prenom">Prénom</label><input class="ui-input" id="prenom" value="${esc(p.prenom)}" autocomplete="given-name"></div>
        <div class="ui-field"><label class="ui-label" for="nom">Nom</label><input class="ui-input" id="nom" value="${esc(p.nom)}" autocomplete="family-name">
          <p class="ui-field__description">Sert aux recherches guidées de « Ce que le web montre ».</p></div>
      </div>
      <div class="champs-2">
        <div class="ui-field"><label class="ui-label" for="commune">Commune</label><input class="ui-input" id="commune" value="${esc(p.commune)}" autocomplete="address-level2"></div>
        <div class="ui-field"><label class="ui-label" for="territoire">Vous habitez</label>
          <select class="ui-select" id="territoire">
            <option value="nc" ${p.territoire !== "metropole" ? "selected" : ""}>En Nouvelle-Calédonie</option>
            <option value="metropole" ${p.territoire === "metropole" ? "selected" : ""}>En métropole</option>
          </select><p class="ui-field__description">Choisit les recours et les modèles de courrier.</p></div>
      </div>
      ${listeSaisie("courriels", "Vos adresses de courriel", p.courriels, "email", "vous@exemple.nc")}
      ${listeSaisie("pseudos", "Vos pseudos", p.pseudos, "text", "pseudo")}
      <fieldset class="cases"><legend>Les services que vous utilisez</legend>
        ${e.services
          .map(([id, lib]) => `<label class="case"><input type="checkbox" name="service" value="${esc(id)}" ${p.services.includes(id) ? "checked" : ""}>${esc(lib)}</label>`)
          .join("")}
      </fieldset>
      <p class="ui-field__description">Les services cochés choisissent les fiches du parcours d’hygiène numérique.</p>
      <div class="ligne-actions"><button class="ui-btn" type="submit">Enregistrer le profil</button></div>
    </form></section>`;

  for (const zone of $$("[data-liste]", main)) {
    zone.addEventListener("input", () => {
      const champs = $$<HTMLInputElement>("input", zone);
      const dernier = champs[champs.length - 1];
      if (dernier.value.trim() && champs.length < MAX) {
        const l = dernier.parentElement!.cloneNode(true) as HTMLElement;
        const c = $<HTMLInputElement>("input", l);
        c.value = "";
        c.setAttribute("aria-label", c.getAttribute("aria-label")!.replace(/\d+$/, String(champs.length + 1)));
        zone.append(l);
      }
    });
  }

  const form = $<HTMLFormElement>("#form-profil", main);
  form.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const val = (id: string) => $<HTMLInputElement>(`#${id}`, form).value;
    const liste = (id: string) => $$<HTMLInputElement>(`[data-liste="${id}"] input`, form).map((c) => c.value.trim()).filter(Boolean);
    const profil: Profil = {
      prenom: val("prenom"),
      nom: val("nom"),
      commune: val("commune"),
      territoire: $<HTMLSelectElement>("#territoire", form).value,
      courriels: liste("courriels"),
      pseudos: liste("pseudos"),
      services: $$<HTMLInputElement>('input[name="service"]:checked', form).map((c) => c.value),
    };
    await occupe($<HTMLButtonElement>('button[type="submit"]', form), "Enregistrement…", async () => {
      try {
        await api.profilEnregistrer(profil);
        annoncer("Profil enregistré");
        signalerChangement();
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  });
}
