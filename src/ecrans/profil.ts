// Mon profil (spec 002) : un seul profil, le vôtre.
import { api } from "../api";
import { teteEcran } from "../composants";
import { I } from "../icones";
import { aller, proteger, signalerChangement } from "../navigation";
import type { Profil } from "../types";
import { $, $$, annoncer, erreur, esc, occupe } from "../ui";
import { lancerVerification } from "../verification";

const MAX = 5;
const NATURES: [string, string][] = [["mien", "Le mien"], ["ancien", "Ancien numéro"], ["errone", "Numéro erroné associé à mon nom"]];

function telephones(p: Profil): string {
  const lignes = [...p.telephones, { numero: "", nature: "mien" }].slice(0, MAX);
  return `<div class="ui-field"><span class="ui-label" id="l-tel">Numéros de téléphone</span>
    <div class="telephones" data-telephones aria-labelledby="l-tel">${lignes
      .map(
        (t, i) => `<div class="telephones__ligne"><input class="ui-input" type="tel" value="${esc(t.numero)}" aria-label="Numéro ${i + 1}" placeholder="+687 12 34 56" autocomplete="off">
        <select class="ui-select" aria-label="Nature du numéro ${i + 1}">${NATURES.map(([v, l]) => `<option value="${v}" ${t.nature === v ? "selected" : ""}>${l}</option>`).join("")}</select></div>`,
      )
      .join("")}</div>
    <p class="ui-field__description">${MAX} au plus, sous n’importe quelle écriture. Un numéro erroné : celui qu’un site publie à côté de votre nom alors qu’il n’est pas le vôtre.</p></div>`;
}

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
        <div class="ui-field"><label class="ui-label" for="nom">Nom</label><input class="ui-input" id="nom" value="${esc(p.nom)}" autocomplete="family-name"></div>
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
      <fieldset class="groupe-champs"><legend>Données à surveiller</legend>
        <p class="ui-field__description">Facultatif. Elles servent à « Mes données exposées » : Reflet cherche vos numéros à côté de votre nom, jamais seuls.</p>
        <div class="ui-field"><label class="ui-label" for="graphie-1">Autres écritures de votre nom</label>
          <div class="champs-2"><input class="ui-input" id="graphie-1" data-graphie value="${esc(p.graphies[0] ?? "")}" placeholder="Nom d’usage, nom de naissance" autocomplete="off">
          <input class="ui-input" data-graphie aria-label="Autre écriture de votre nom 2" placeholder="Seconde écriture, si besoin" value="${esc(p.graphies[1] ?? "")}" autocomplete="off"></div></div>
        ${telephones(p)}
        <div class="champs-2">
          <div class="ui-field"><label class="ui-label" for="naissance">Date de naissance</label><input class="ui-input" id="naissance" type="date" value="${esc(p.naissance)}" autocomplete="bday"></div>
          <div class="ui-field"><label class="ui-label" for="adresse-postale">Adresse postale</label><input class="ui-input" id="adresse-postale" value="${esc(p.adresse_postale)}" autocomplete="street-address"></div>
        </div>
        <p class="ui-field__description">La date de naissance et l’adresse postale ne partent jamais : Reflet les compare aux pages trouvées, sur votre ordinateur.</p>
      </fieldset>
      <fieldset class="cases"><legend>Les services que vous utilisez</legend>
        ${e.services
          .map(([id, lib]) => `<label class="case"><input type="checkbox" name="service" value="${esc(id)}" ${p.services.includes(id) ? "checked" : ""}>${esc(lib)}</label>`)
          .join("")}
      </fieldset>
      <p class="ui-field__description">Les services cochés choisissent les fiches du parcours d’hygiène numérique.</p>
      <div id="suite-profil"></div>
      <div class="barre-enregistrer"><button class="ui-btn" type="submit">Enregistrer le profil</button><span class="petit muet" id="etat-profil" aria-live="polite"></span></div>
    </form></section>`;

  const zoneTel = $("[data-telephones]", main);
  zoneTel.addEventListener("input", () => {
    const lignes = $$<HTMLElement>(".telephones__ligne", zoneTel);
    const derniere = lignes[lignes.length - 1];
    if ($<HTMLInputElement>("input", derniere).value.trim() && lignes.length < MAX) {
      const l = derniere.cloneNode(true) as HTMLElement;
      const n = lignes.length + 1;
      const c = $<HTMLInputElement>("input", l);
      c.value = "";
      c.setAttribute("aria-label", `Numéro ${n}`);
      const s = $<HTMLSelectElement>("select", l);
      s.value = "mien";
      s.setAttribute("aria-label", `Nature du numéro ${n}`);
      zoneTel.append(l);
    }
  });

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
  let modifie = false;
  const changer = () => {
    modifie = true;
    $("#etat-profil", form).textContent = "Modifications non enregistrées";
  };
  form.addEventListener("input", changer);
  form.addEventListener("change", changer);
  proteger(() => modifie);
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
      graphies: $$<HTMLInputElement>("[data-graphie]", form).map((c) => c.value.trim()).filter(Boolean),
      telephones: $$<HTMLElement>(".telephones__ligne", form)
        .map((l) => ({ numero: $<HTMLInputElement>("input", l).value.trim(), nature: $<HTMLSelectElement>("select", l).value }))
        .filter((t) => t.numero),
      naissance: val("naissance"),
      adresse_postale: val("adresse-postale"),
    };
    await occupe($<HTMLButtonElement>('button[type="submit"]', form), "Enregistrement…", async () => {
      try {
        const enregistre = await api.profilEnregistrer(profil);
        $$<HTMLElement>(".telephones__ligne", form)
          .filter((l) => $<HTMLInputElement>("input", l).value.trim())
          .forEach((l, i) => {
            const t = enregistre.telephones[i];
            if (t) $<HTMLInputElement>("input", l).value = t.numero;
          });
        modifie = false;
        annoncer("Profil enregistré");
        $("#etat-profil", form).textContent = "Enregistré";
        const pret = profil.nom || profil.courriels.length || profil.pseudos.length;
        $("#suite-profil", form).innerHTML = `<div class="ui-card"><h2 class="ui-card__title">Et maintenant</h2>
          ${pret ? `<p class="petit">Reflet peut chercher où ces données apparaissent : fuites, web et vieux comptes.</p><p><button type="button" class="ui-btn" id="verifier-tout">${I.recherche}Tout vérifier</button></p>` : `<p class="petit">Ajoutez votre nom ou une adresse pour lancer les vérifications.</p>`}
          <ul class="liste-liens"><li><a href="#hygiene">${I.hygiene}Suivre le parcours d’hygiène pour vos services</a></li></ul></div>`;
        form.querySelector("#verifier-tout")?.addEventListener("click", () => {
          void lancerVerification();
          aller("exposees");
        });
        $("#suite-profil", form).scrollIntoView({ block: "nearest" });
        signalerChangement();
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  });
}
