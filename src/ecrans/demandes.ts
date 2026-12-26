// Mes demandes (specs 004 et 013) : pages dont l'utilisateur demande le retrait, contact du site,
// courrier rempli, suivi jusqu'à la disparition. Reflet n'envoie jamais rien lui-même.
import { api } from "../api";
import { aRelire, chargement, lienExterne } from "../composants";
import { accorder, dateLocale, dateLongue, ilYa, joursDepuis, lienCourriel, pluriel, remplir } from "../format";
import { I } from "../icones";
import { proteger, relire, signalerChangement } from "../navigation";
import type { Contact, Trouvaille, TrouvaillesVue } from "../types";
import { $, $$, annoncer, confirmer, erreur, esc, occupe } from "../ui";

const MONTRE = ["Adresse postale", "Numéro de téléphone", "Numéro erroné", "Adresse de courriel", "Date de naissance", "Pièce d’identité", "Coordonnées bancaires", "Photo", "Propos ou publication", "Informations de santé", "Informations professionnelles", "Autre"];
const SOUHAITS: [string, string][] = [["retirer", "La faire retirer"], ["corriger", "La faire corriger"], ["dereferencer", "Ne plus la voir dans les moteurs"]];
const ETATS: [string, string][] = [["a-demander", "À envoyer"], ["demandee", "Envoyée"], ["retiree", "Retirée"], ["refusee", "Refusée"]];
const DELAI = 30;

export const VIDE: Trouvaille = {
  id: "", adresse: "", montre: [], souhait: "retirer", etat: "a-demander", demandee_le: "", notes: "", ajoutee_le: "", numero: "",
  relancee_le: "", releve: "", releve_le: "", deja_lue: false, contact: { courriels: [], formulaire: "", source: "", le: "" },
};

export const ouverte = (t: Trouvaille) => t.etat === "a-demander" || t.etat === "demandee";
const hote = (a: string) => {
  try {
    return new URL(a).hostname.replace(/^www\./, "");
  } catch {
    return a;
  }
};

/** Un mois sans réponse depuis la demande, ou depuis la relance. Une page disparue ne se relance pas. */
const enRetard = (t: Trouvaille) => t.etat === "demandee" && t.releve !== "disparue" && (joursDepuis(t.relancee_le || t.demandee_le) ?? 0) > DELAI;

/** Une demande par site, état et souhait : un seul courrier. Les plus pressées d'abord. */
function grouper(l: Trouvaille[]): Trouvaille[][] {
  const m = new Map<string, Trouvaille[]>();
  for (const t of l) {
    const cle = [hote(t.adresse), t.etat, t.souhait, enRetard(t)].join("|");
    m.set(cle, [...(m.get(cle) ?? []), t]);
  }
  const rang = (g: Trouvaille[]) => (g.some((t) => t.releve === "disparue") ? 0 : g[0].etat === "a-demander" ? 1 : enRetard(g[0]) ? 2 : 3);
  return [...m.values()].sort((a, b) => rang(a) - rang(b));
}

function releve(t: Trouvaille): string {
  if (!ouverte(t) || !t.releve) return "";
  const le = esc(ilYa(t.releve_le));
  if (t.releve === "disparue")
    return `<div class="rappel">${I.enOrdre}<span>Vos données n’y sont plus, relue ${le}.</span><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-retiree>Marquer comme retirée</button></div>`;
  if (t.releve === "visible") return `<p class="petit muet">Encore visible, relue ${le}.</p>`;
  if (t.releve === "a-verifier") return `<p class="petit muet">Reflet ne lit pas vos données dans cette page : ouvrez-la pour vérifier.</p>`;
  return `<p class="petit muet">Reflet n’a pas pu relire cette page : ouvrez-la pour vérifier.</p>`;
}

function ligne(t: Trouvaille): string {
  return `<div class="page" data-trouvaille="${esc(t.id)}">
    <p class="mono page__adresse">${esc(t.adresse)}</p>
    <p class="petit muet">${t.montre.length ? esc(t.montre.join(", ")) : "Rien de précisé"} · notée ${esc(ilYa(t.ajoutee_le))}${t.numero ? ` · numéro publié ${esc(t.numero)}` : ""}</p>
    ${releve(t)}
    ${t.notes ? `<p class="petit">${esc(t.notes)}</p>` : ""}
    <div class="ligne-actions">${lienExterne(t.adresse, "Ouvrir la page")}
      ${ouverte(t) ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-relire-page>${I.relire}Relire</button>` : ""}
      ${t.numero && t.montre.includes("Numéro erroné") ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ajouter-numero>${I.telephone}Chercher ce numéro ailleurs</button>` : ""}
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-modifier>Modifier</button>
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-supprimer aria-label="Retirer cette page">${I.supprimer}</button></div></div>`;
}

function carte(g: Trouvaille[], vue: TrouvaillesVue): string {
  const t = g[0];
  const etat = ETATS.find(([v]) => v === t.etat)?.[1] ?? t.etat;
  const cnil = vue.courriers.recours.find((r) => r.lien.includes("cnil.fr") && r.lien.includes("plaintes"));
  return `<li class="ui-card" data-groupe="${esc(t.id)}">
    <div class="section__tete"><h3 class="ui-card__title">${esc(hote(t.adresse))}${g.length > 1 ? `, ${g.length} pages` : ""}</h3><span class="ui-badge ${t.etat === "retiree" ? "ui-badge--success" : t.etat === "refusee" ? "ui-badge--destructive" : "ui-badge--outline"}">${esc(etat)}${t.etat === "demandee" && t.demandee_le ? ` le ${esc(dateLongue(t.demandee_le))}` : ""}</span></div>
    ${
      enRetard(t)
        ? `<p class="rappel">${I.aSurveiller}<span>${t.relancee_le ? `Relancé le ${esc(dateLongue(t.relancee_le))}, toujours sans réponse : vous pouvez saisir la CNIL. ${cnil ? lienExterne(cnil.lien, "Déposer une plainte") : ""}` : "Plus d’un mois sans réponse : la relance est prête."}</span></p>`
        : ""
    }
    ${g.map(ligne).join("")}
    ${ouverte(t) ? `<div class="ligne-actions"><button type="button" class="ui-btn ${t.etat === "a-demander" || enRetard(t) ? "" : "ui-btn--outline"} ui-btn--sm" data-courrier>${I.courriel}${enRetard(t) ? "Préparer la relance" : "Préparer le courrier"}</button></div>` : ""}
    <div data-zone-courrier></div></li>`;
}

export function afficher(main: HTMLElement, vue: TrouvaillesVue, param: string) {
  const groupes = grouper(vue.trouvailles);
  const actifs = groupes.filter((g) => ouverte(g[0]));
  const clos = groupes.filter((g) => !ouverte(g[0]));
  const liste = (l: Trouvaille[][]) => `<ul class="fiches">${l.map((g) => carte(g, vue)).join("")}</ul>`;
  main.innerHTML = `<section class="section" aria-labelledby="t-trouv">
      <div class="section__tete"><h2 id="t-trouv">Mes demandes</h2>
        <button type="button" class="ui-btn ui-btn--outline" id="ajouter">${I.plus}Noter une page</button></div>
      <p class="petit muet">Reflet prépare le courrier et trouve à qui l’écrire. Vous relisez et vous envoyez. Chaque vérification relit ensuite les pages.</p>
      <div id="zone-form"></div>
      ${actifs.length ? liste(actifs) : `<p class="petit muet">Aucune demande en cours. Dans « Trouvé », choisissez « Demander le retrait » sur une page.</p>`}
      ${clos.length ? `<details class="replie"><summary>${esc(pluriel(clos.length, "demande close", "demandes closes"))}</summary>${liste(clos)}</details>` : ""}
    </section>
    <section class="ui-card" aria-labelledby="t-recours" id="recours">
      <h2 id="t-recours">Vos recours ${vue.territoire === "metropole" ? "en métropole" : "en Nouvelle-Calédonie"}</h2>
      ${vue.courriers.recours
        .filter((r) => r.territoire === vue.territoire || r.territoire === "tous")
        .map((r) => `<details class="replie"><summary>${esc(r.titre)}</summary><p class="petit">${esc(r.texte)}</p>${r.lien ? `<p>${lienExterne(r.lien, "Ouvrir la page officielle")}</p>` : ""}</details>`)
        .join("")}
      <p class="petit">${aRelire()} Le cadre juridique en Nouvelle-Calédonie est à vérifier avec un professionnel du droit.</p>
    </section>`;

  const enregistrer = async (l: Trouvaille[], message: string) => {
    try {
      for (const t of l) await api.trouvailleEnregistrer(t);
      signalerChangement();
      await relire();
      annoncer(message);
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  };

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
    z.scrollIntoView({ block: "nearest" });
    let modifie = false;
    proteger(() => modifie, "Ce que vous avez saisi sur cette page sera perdu.");
    $("#form-trouv", z).addEventListener("input", () => (modifie = true));
    $("#annuler", z).addEventListener("click", () => {
      proteger();
      z.innerHTML = "";
    });
    $("#form-trouv", z).addEventListener("submit", (ev) => {
      ev.preventDefault();
      const etat = $<HTMLSelectElement>("#t-etat", z).value;
      const adresse = $<HTMLInputElement>("#t-adresse", z).value;
      const base = t && t.adresse === adresse ? t : { ...VIDE, id: t?.id ?? "", ajoutee_le: t?.ajoutee_le ?? "", demandee_le: t?.demandee_le ?? "" };
      void enregistrer(
        [
          {
            ...base,
            adresse,
            montre: $$<HTMLInputElement>('input[name="montre"]:checked', z).map((c) => c.value),
            souhait: $<HTMLSelectElement>("#t-souhait", z).value,
            etat,
            demandee_le: etat === "demandee" && !base.demandee_le ? dateLocale() : base.demandee_le,
            notes: $<HTMLTextAreaElement>("#t-notes", z).value,
            numero: $<HTMLInputElement>("#t-numero", z).value.trim(),
          },
        ],
        "Page enregistrée",
      );
    });
  };
  $("#ajouter", main).addEventListener("click", () => formulaire());

  for (const li of $$<HTMLElement>("[data-trouvaille]", main)) {
    const t = vue.trouvailles.find((x) => x.id === li.dataset.trouvaille)!;
    const sur = (sel: string, f: (b: HTMLButtonElement) => void) => {
      const b = li.querySelector<HTMLButtonElement>(sel);
      b?.addEventListener("click", () => f(b));
    };
    sur("[data-modifier]", () => formulaire(t));
    sur("[data-retiree]", () => void enregistrer([{ ...t, etat: "retiree" }], "Demande close : page retirée"));
    sur("[data-supprimer]", async () => {
      if (!(await confirmer("Retirer cette page ?", "Elle disparaît de vos demandes, avec ses notes.", "Retirer", true))) return;
      await api.trouvailleSupprimer(t.id);
      signalerChangement();
      await relire();
    });
    sur("[data-relire-page]", (b) =>
      void occupe(b, "Lecture…", async () => {
        try {
          await api.demandeRelire(t.id);
          signalerChangement();
          await relire();
        } catch (e) {
          annoncer(erreur(e), "erreur");
        }
      }),
    );
    sur("[data-ajouter-numero]", async () => {
      try {
        await api.telephoneAjouter(t.numero, "errone");
        annoncer("Numéro ajouté à votre profil, comme numéro erroné");
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  }
  for (const g of groupes) {
    const li = $(`[data-groupe="${CSS.escape(g[0].id)}"]`, main);
    li.querySelector("[data-courrier]")?.addEventListener("click", () => courrier(li, g, vue, enregistrer));
  }

  if (param === "nouvelle") formulaire();
  const visee = param.startsWith("courrier-") ? groupes.find((g) => g.some((t) => t.id === param.slice(9))) : undefined;
  if (visee) {
    const li = $(`[data-groupe="${CSS.escape(visee[0].id)}"]`, main);
    courrier(li, visee, vue, enregistrer);
    $<HTMLSelectElement>("[data-zone-courrier] select", li).focus({ preventScroll: true });
    // Après le retour en haut de page du routeur.
    window.setTimeout(() => li.scrollIntoView({ block: "start" }));
  }
}

function courrier(li: HTMLElement, g: Trouvaille[], vue: TrouvaillesVue, enregistrer: (l: Trouvaille[], m: string) => Promise<void>) {
  const z = $("[data-zone-courrier]", li);
  const t = g[0];
  const modeles = vue.courriers.modeles;
  let contact: Contact = g.find((x) => x.contact.le)?.contact ?? t.contact;
  let recherche: "en-cours" | "echec" | "" = "";
  let adresse = contact.courriels[0] ?? "";
  let id = t.etat === "demandee" && !g.every((x) => x.releve === "disparue") ? "relance-un-mois" : t.souhait === "dereferencer" ? "dereferencement-moteur" : t.souhait === "corriger" ? "rectification" : "retrait-site";

  const destinataire = (titre: string) => {
    if (recherche === "en-cours") return chargement("Reflet cherche à qui écrire dans les mentions légales du site…");
    const autres = contact.courriels.filter((c) => c !== adresse);
    return `<div class="ui-field"><label class="ui-label" for="a-${esc(t.id)}">Destinataire</label>
      <input class="ui-input" type="email" id="a-${esc(t.id)}" data-a value="${esc(adresse)}" placeholder="contact@…" autocomplete="off">
      <p class="ui-field__description">${
        contact.courriels.length
          ? `Adresse publiée par le site${contact.source ? `, lue dans ${lienExterne(contact.source, "cette page")}` : ""}.${autres.length ? ` Autre${autres.length > 1 ? "s" : ""} : ${esc(autres.join(", "))}.` : ""}`
          : recherche === "echec" || contact.le
            ? `Aucune adresse trouvée sur le site. ${contact.formulaire ? lienExterne(contact.formulaire, "Ouvrir sa page de contact") : "Cherchez « mentions légales » ou « contact » en bas de la page."}`
            : `À envoyer à : ${esc(titre)}.`
      }</p></div>`;
  };

  const rendre = () => {
    const m = modeles.find((x) => x.id === id) ?? modeles[0];
    const moteur = m.id === "dereferencement-moteur";
    const metropole = vue.territoire === "metropole";
    // Un moteur traite une adresse par demande ; un site, toutes ses pages ensemble.
    const pages = moteur ? [t] : g;
    const montre = [...new Set(pages.flatMap((x) => x.montre))];
    const valeurs = {
      nom: vue.nom || "[votre nom]",
      adresse_page: pages.length > 1 ? `\n${pages.map((x) => `- ${x.adresse}`).join("\n")}` : t.adresse,
      donnees: montre.length ? montre.join(", ").toLowerCase() : "[les informations en cause]",
      date: dateLongue(m.id === "relance-un-mois" ? t.demandee_le || dateLocale() : dateLocale()),
      fondement: metropole ? vue.courriers.fondement.metropole : vue.courriers.fondement.nc,
      fondement_rectification: metropole ? vue.courriers.fondement_rectification.metropole : vue.courriers.fondement_rectification.nc,
    };
    const objet = remplir(m.objet, valeurs);
    const corps = remplir(pages.length > 1 ? accorder(m.corps) : m.corps, valeurs);
    z.innerHTML = `<div class="section courrier-zone"><div class="ui-field"><label class="ui-label" for="m-${esc(t.id)}">Modèle</label>
      <select class="ui-select" id="m-${esc(t.id)}">${modeles.map((x) => `<option value="${esc(x.id)}" ${x.id === m.id ? "selected" : ""}>${esc(x.titre)}</option>`).join("")}</select></div>
      ${moteur ? `<p class="petit muet">Les moteurs passent par un formulaire : voir « Vos recours » plus bas.${g.length > 1 ? " Une demande par page." : ""}</p>` : destinataire(m.destinataire)}
      <div class="courrier" tabindex="0" role="group" aria-label="Courrier prêt">${esc(`Objet : ${objet}\n\n${corps}`)}</div>
      <div class="ligne-actions">
        ${moteur ? "" : `<button type="button" class="ui-btn ui-btn--sm" data-messagerie>${I.courriel}Ouvrir dans ma messagerie</button>`}
        <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-copier>${I.copier}Copier le courrier</button>
        <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-envoye>${I.enOrdre}Je l’ai envoyé</button></div>
      <p class="petit">${aRelire()}</p></div>`;
    $("select", z).addEventListener("change", (e) => {
      id = (e.target as HTMLSelectElement).value;
      rendre();
      $("select", z).focus();
    });
    z.querySelector<HTMLInputElement>("[data-a]")?.addEventListener("input", (e) => (adresse = (e.target as HTMLInputElement).value.trim()));
    const copier = async (texte: string, message: string) => {
      try {
        await navigator.clipboard.writeText(texte);
        annoncer(message);
        return true;
      } catch {
        annoncer("Copie impossible : sélectionnez le texte à la main", "erreur");
        return false;
      }
    };
    $("[data-copier]", z).addEventListener("click", () => void copier(`Objet : ${objet}\n\n${corps}`, "Courrier copié"));
    z.querySelector("[data-messagerie]")?.addEventListener("click", async () => {
      const { lien, complet } = lienCourriel(adresse, objet, corps);
      if (!complet && !(await copier(corps, "Courrier copié : collez-le dans le message qui s’ouvre (Ctrl+V)"))) return;
      api.ouvrirLien(lien).catch((e) => annoncer(erreur(e), "erreur"));
    });
    $("[data-envoye]", z).addEventListener("click", () => {
      const relance = id === "relance-un-mois" && t.etat === "demandee";
      void enregistrer(
        pages.map((x) => ({ ...x, etat: "demandee", demandee_le: relance ? x.demandee_le : dateLocale(), relancee_le: relance ? dateLocale() : "" })),
        "Noté. Reflet proposera la suite dans un mois sans réponse.",
      );
    });
  };

  rendre();
  if (contact.le || id === "dereferencement-moteur") return;
  recherche = "en-cours";
  rendre();
  api
    .demandeContact(t.id)
    .then((c) => {
      contact = c;
      adresse ||= c.courriels[0] ?? "";
      for (const x of g) x.contact = c;
      recherche = "";
    })
    .catch(() => (recherche = "echec"))
    .finally(() => {
      if (!z.isConnected) return;
      const actif = document.activeElement?.tagName === "SELECT" && z.contains(document.activeElement);
      rendre();
      if (actif) $<HTMLSelectElement>("select", z).focus({ preventScroll: true });
    });
}
