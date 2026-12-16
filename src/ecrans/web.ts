// Ce que le web montre de moi (specs 004 et 011) : recherche automatique, recherches à la main,
// trouvailles notées par l'utilisateur, courriers de demande de retrait.
import { api } from "../api";
import { aRelire, lienExterne, teteEcran } from "../composants";
import { dateLongue, ilYa, remplir } from "../format";
import { I } from "../icones";
import type { Trouvaille, TrouvaillesVue } from "../types";
import { $, $$, annoncer, confirmer, erreur, esc } from "../ui";
import { brancherVeille, carteVeille } from "../veille";

const MONTRE = ["Adresse postale", "Numéro de téléphone", "Numéro erroné", "Adresse de courriel", "Date de naissance", "Pièce d’identité", "Coordonnées bancaires", "Photo", "Propos ou publication", "Informations de santé", "Informations professionnelles", "Autre"];
const SOUHAITS: [string, string][] = [["retirer", "La faire retirer"], ["corriger", "La faire corriger"], ["dereferencer", "Ne plus la voir dans les moteurs"]];
const ETATS: [string, string][] = [["a-demander", "À demander"], ["demandee", "Demandée"], ["retiree", "Retirée"], ["refusee", "Refusée"]];

export async function afficher(main: HTMLElement, param = "") {
  const [recherches, vue, veille] = await Promise.all([api.recherchesLire(), api.trouvaillesLire(), api.veilleEtat()]);
  const groupes = new Map<string, typeof recherches>();
  for (const r of recherches) groupes.set(r.groupe, [...(groupes.get(r.groupe) ?? []), r]);
  const titres = new Map<string, Map<string, typeof recherches>>();
  for (const [g, liste] of groupes) {
    const m = new Map<string, typeof recherches>();
    for (const r of liste) m.set(r.titre, [...(m.get(r.titre) ?? []), r]);
    titres.set(g, m);
  }
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Ce que le web montre", "Ce qu’un inconnu trouve en tapant votre nom, vos numéros ou vos pseudos, et comment le faire retirer.")}
    ${carteVeille(veille)}
    <section class="section" aria-labelledby="t-trouv">
      <div class="section__tete"><h2 id="t-trouv">Mes demandes</h2>
        <button type="button" class="ui-btn ui-btn--outline" id="ajouter">${I.plus}Noter une page</button></div>
      <p class="petit muet">Les pages dont vous demandez le retrait ou la correction, et où en est chaque demande.</p>
      <div id="zone-form"></div>
      ${vue.trouvailles.length ? `<ul class="fiches">${vue.trouvailles.map((t) => carte(t)).join("")}</ul>` : `<p class="petit muet">Aucune page notée.</p>`}
    </section>
    <details class="ui-card replie" id="a-la-main"><summary>Chercher à la main dans votre navigateur (Google, Bing, recherche par photo)</summary><div class="section">
      ${groupes.size <= 2 ? `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos pseudos et vos adresses dans <a class="lien" href="#profil">votre profil</a> pour préparer les recherches.</span></p>` : ""}
      ${[...titres]
        .map(
          ([g, m]) => `<div class="section"><h3 class="petit muet">${esc(g)}</h3><table class="tableau tableau--recherches"><tbody>${[...m]
            .map(([t, l]) => `<tr><td>${esc(t)}</td><td><div class="ligne-actions">${l.map((r) => lienExterne(r.adresse, r.moteur)).join("")}</div></td></tr>`)
            .join("")}</tbody></table></div>`,
        )
        .join("")}
    </div></details>
    <section class="ui-card" aria-labelledby="t-recours" id="recours">
      <h2 id="t-recours">Vos recours ${vue.territoire === "metropole" ? "en métropole" : "en Nouvelle-Calédonie"}</h2>
      <p class="petit">${esc(vue.territoire === "metropole" ? vue.courriers.fondement.metropole : vue.courriers.fondement.nc)}</p>
      <ul class="fiches">${vue.courriers.recours
        .filter((r) => r.territoire === vue.territoire || r.territoire === "tous")
        .map((r) => `<li class="fiche"><div class="fiche__corps" style="padding:14px"><p><strong>${esc(r.titre)}</strong></p><p class="petit">${esc(r.texte)}</p>${r.lien ? `<p>${lienExterne(r.lien, "Ouvrir la page officielle")}</p>` : ""}</div></li>`)
        .join("")}</ul>
      <p>${aRelire()} Le cadre juridique en Nouvelle-Calédonie est à vérifier avec un professionnel du droit.</p>
    </section></section>`;

  const formulaire = (t?: Trouvaille) => {
    const z = $("#zone-form", main);
    z.innerHTML = `<form class="ui-card formulaire" id="form-trouv">
      <h3 class="ui-card__title">${t ? "Modifier la page" : "Noter une page"}</h3>
      <div class="ui-field"><label class="ui-label" for="t-adresse">Adresse de la page</label><input class="ui-input" id="t-adresse" type="url" required placeholder="https://…" value="${esc(t?.adresse ?? "")}"></div>
      <fieldset class="cases"><legend>Ce qu’elle montre</legend>${MONTRE.map((m) => `<label class="case"><input type="checkbox" name="montre" value="${esc(m)}" ${t?.montre.includes(m) ? "checked" : ""}>${esc(m)}</label>`).join("")}</fieldset>
      <div class="champs-2">
        <div class="ui-field"><label class="ui-label" for="t-souhait">Ce que vous voulez</label><select class="ui-select" id="t-souhait">${SOUHAITS.map(([v, l]) => `<option value="${v}" ${t?.souhait === v ? "selected" : ""}>${l}</option>`).join("")}</select></div>
        <div class="ui-field"><label class="ui-label" for="t-etat">Où en est la demande</label><select class="ui-select" id="t-etat">${ETATS.map(([v, l]) => `<option value="${v}" ${t?.etat === v ? "selected" : ""}>${l}</option>`).join("")}</select></div>
      </div>
      <div class="ui-field"><label class="ui-label" for="t-numero">Numéro publié par la page</label><input class="ui-input" id="t-numero" type="tel" value="${esc(t?.numero ?? "")}" autocomplete="off">
        <p class="ui-field__description">Facultatif. Un numéro erroné noté ici peut rejoindre votre profil pour être cherché ailleurs.</p></div>
      <div class="ui-field"><label class="ui-label" for="t-notes">Notes</label><textarea class="ui-textarea" id="t-notes" rows="3">${esc(t?.notes ?? "")}</textarea></div>
      <div class="ligne-actions"><button class="ui-btn" type="submit">Enregistrer</button><button class="ui-btn ui-btn--ghost" type="button" id="annuler">Annuler</button></div></form>`;
    $("#t-adresse", z).focus();
    $("#annuler", z).addEventListener("click", () => (z.innerHTML = ""));
    $("#form-trouv", z).addEventListener("submit", async (ev) => {
      ev.preventDefault();
      const etat = $<HTMLSelectElement>("#t-etat", z).value;
      const nouvelle: Trouvaille = {
        id: t?.id ?? "",
        adresse: $<HTMLInputElement>("#t-adresse", z).value,
        montre: $$<HTMLInputElement>('input[name="montre"]:checked', z).map((c) => c.value),
        souhait: $<HTMLSelectElement>("#t-souhait", z).value,
        etat,
        demandee_le: etat === "demandee" && t?.etat !== "demandee" ? new Date().toISOString().slice(0, 10) : (t?.demandee_le ?? ""),
        notes: $<HTMLTextAreaElement>("#t-notes", z).value,
        ajoutee_le: t?.ajoutee_le ?? "",
        numero: $<HTMLInputElement>("#t-numero", z).value.trim(),
      };
      try {
        await api.trouvailleEnregistrer(nouvelle);
        annoncer("Page enregistrée");
        await afficher(main);
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  };
  $("#ajouter", main).addEventListener("click", () => formulaire());
  for (const li of $$<HTMLElement>("[data-trouvaille]", main)) {
    const t = vue.trouvailles.find((x) => x.id === li.dataset.trouvaille)!;
    li.querySelector("[data-modifier]")?.addEventListener("click", () => formulaire(t));
    li.querySelector("[data-supprimer]")?.addEventListener("click", async () => {
      if (await confirmer("Retirer cette page ?", "Elle disparaît de vos trouvailles, avec ses notes.", "Retirer", true)) {
        await api.trouvailleSupprimer(t.id);
        await afficher(main);
      }
    });
    li.querySelector("[data-courrier]")?.addEventListener("click", () => courrier(li, t, vue));
    li.querySelector("[data-ajouter-numero]")?.addEventListener("click", async () => {
      try {
        await api.telephoneAjouter(t.numero, "errone");
        annoncer("Numéro ajouté à votre profil, comme numéro erroné");
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  }
  brancherVeille(main, () => afficher(main));
  if (param === "nouvelle") formulaire();
  const visee = param.startsWith("courrier-") ? vue.trouvailles.find((t) => t.id === param.slice(9)) : undefined;
  if (visee) {
    const li = $(`[data-trouvaille="${CSS.escape(visee.id)}"]`, main);
    courrier(li, visee, vue);
    $<HTMLSelectElement>("[data-zone-courrier] select", li).focus({ preventScroll: true });
    // Après le retour en haut de page du routeur.
    window.setTimeout(() => li.scrollIntoView({ block: "start" }));
  }
}

function carte(t: Trouvaille): string {
  const etat = ETATS.find(([v]) => v === t.etat)?.[1] ?? t.etat;
  const relance = t.etat === "demandee" && t.demandee_le && (Date.now() - Date.parse(t.demandee_le)) / 86_400_000 > 30;
  return `<li class="ui-card" data-trouvaille="${esc(t.id)}">
    <div class="section__tete"><h3 class="ui-card__title mono">${esc(t.adresse)}</h3><span class="ui-badge ${t.etat === "retiree" ? "ui-badge--success" : t.etat === "refusee" ? "ui-badge--destructive" : "ui-badge--outline"}">${esc(etat)}</span></div>
    <p class="petit muet">${t.montre.length ? esc(t.montre.join(", ")) : "Rien de précisé"} · notée ${esc(ilYa(t.ajoutee_le))}${t.demandee_le ? ` · demandée le ${esc(dateLongue(t.demandee_le))}` : ""}</p>
    ${relance ? `<p class="rappel">${I.aSurveiller}<span>Plus d’un mois sans réponse : vous pouvez relancer, puis saisir l’autorité de contrôle.</span></p>` : ""}
    ${t.numero ? `<p class="petit">Numéro publié : <span class="mono">${esc(t.numero)}</span></p>` : ""}
    ${t.notes ? `<p class="petit">${esc(t.notes)}</p>` : ""}
    <div class="ligne-actions">${lienExterne(t.adresse, "Ouvrir la page")}
      <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-courrier>${I.courriel}Préparer un courrier</button>
      ${t.numero && t.montre.includes("Numéro erroné") ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-ajouter-numero>${I.telephone}Chercher ce numéro ailleurs</button>` : ""}
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-modifier>Modifier</button>
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-supprimer aria-label="Retirer cette page">${I.supprimer}</button></div>
    <div data-zone-courrier></div></li>`;
}

function courrier(li: HTMLElement, t: Trouvaille, vue: TrouvaillesVue) {
  const z = $("[data-zone-courrier]", li);
  const modeles = vue.courriers.modeles;
  const defaut = t.etat === "demandee" ? "relance-un-mois" : t.souhait === "dereferencer" ? "dereferencement-moteur" : t.souhait === "corriger" ? "rectification" : "retrait-site";
  const rendre = (id: string) => {
    const m = modeles.find((x) => x.id === id) ?? modeles[0];
    const valeurs = {
      nom: vue.nom || "[votre nom]",
      adresse_page: t.adresse,
      donnees: t.montre.length ? t.montre.join(", ").toLowerCase() : "[les informations en cause]",
      date: t.demandee_le ? dateLongue(t.demandee_le) : "[date de votre première demande]",
      fondement: vue.territoire === "metropole" ? vue.courriers.fondement.metropole : vue.courriers.fondement.nc,
      fondement_rectification: vue.territoire === "metropole" ? vue.courriers.fondement_rectification.metropole : vue.courriers.fondement_rectification.nc,
    };
    const texte = `Objet : ${remplir(m.objet, valeurs)}\n\n${remplir(m.corps, valeurs)}`;
    z.innerHTML = `<div class="section"><div class="ui-field"><label class="ui-label" for="m-${esc(t.id)}">Modèle</label>
      <select class="ui-select" id="m-${esc(t.id)}">${modeles.map((x) => `<option value="${esc(x.id)}" ${x.id === m.id ? "selected" : ""}>${esc(x.titre)}</option>`).join("")}</select>
      <p class="ui-field__description">À envoyer à : ${esc(m.destinataire)}.${m.id === "relance-un-mois" ? " La date citée est celle de votre première demande." : ""}</p></div>
      <div class="courrier" tabindex="0" aria-label="Courrier prêt à copier">${esc(texte)}</div>
      <div class="ligne-actions"><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-copier>${I.copier}Copier le courrier</button>${aRelire()}</div></div>`;
    $("select", z).addEventListener("change", (e) => rendre((e.target as HTMLSelectElement).value));
    $("[data-copier]", z).addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(texte);
        annoncer("Courrier copié");
      } catch {
        annoncer("Copie impossible : sélectionnez le texte à la main", "erreur");
      }
    });
  };
  rendre(defaut);
}
