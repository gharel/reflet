// Recherche automatique (spec 011) : un bouton lance toutes les recherches du profil et affiche ce
// que chaque page montre. Le bilan reste en mémoire vive : il disparaît à la fermeture de Reflet.
import { api } from "./api";
import { chargement, echec, lienExterne } from "./composants";
import { pluriel } from "./format";
import { I } from "./icones";
import type { Bilan, PageTrouvee, Trouvaille, VeilleEtat } from "./types";
import { $, $$, annoncer, erreur, esc, occupe } from "./ui";

let bilan: Bilan | null = null;
let enCours = false;

const SENSIBLES = ["Numéro de téléphone", "Numéro erroné", "Adresse postale", "Date de naissance", "Adresse de courriel"];

export const sensible = (p: PageTrouvee) => p.autre_numero || p.montre.some((m) => SENSIBLES.includes(m));

/** Nombre de pages de la dernière recherche qui montrent une donnée du profil ; null sans recherche. */
export function pagesPour(cle: string): number | null {
  return bilan ? bilan.pages.filter((p) => p.cles.includes(cle)).length : null;
}

/** La trouvaille à enregistrer quand l'utilisateur demande le retrait d'une page. */
export function enTrouvaille(p: PageTrouvee): Trouvaille {
  const montre = p.montre.filter((m) => SENSIBLES.includes(m));
  const errone = montre.includes("Numéro erroné");
  return {
    id: "", adresse: p.adresse, montre: montre.length ? montre : ["Autre"], souhait: errone ? "corriger" : "retirer",
    etat: "a-demander", demandee_le: "", notes: "", ajoutee_le: "", numero: p.numero,
  };
}

function page(p: PageTrouvee, i: number): string {
  return `<li class="ui-card" data-page="${i}">
    <div><h4 class="ui-card__title">${esc(p.titre || p.hote)}</h4><p class="petit muet mono page__adresse">${esc(p.adresse)}</p></div>
    <p class="page__montre">${p.montre.map((m) => `<span class="ui-badge ${SENSIBLES.includes(m) ? "ui-badge--destructive" : "ui-badge--outline"}">${esc(m)}</span>`).join("")}${p.autre_numero ? `<span class="ui-badge ui-badge--destructive">Numéro inconnu</span>` : ""}</p>
    ${p.extrait ? `<p class="petit">${esc(p.extrait)}</p>` : ""}
    ${p.lue ? "" : `<p class="petit muet">Page non lue par Reflet (accès refusé, document ou réseau social) : jugée sur l’extrait du moteur.</p>`}
    <div class="ligne-actions">${lienExterne(p.adresse, "Ouvrir la page")}
      <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-demander>${I.courriel}${p.montre.includes("Numéro erroné") ? "Demander la correction" : "Demander le retrait"}</button></div></li>`;
}

function resultats(b: Bilan): string {
  const graves = b.pages.filter(sensible);
  const autres = b.pages.filter((p) => !sensible(p));
  const liste = (l: PageTrouvee[]) => `<ul class="fiches">${l.map((p) => page(p, b.pages.indexOf(p))).join("")}</ul>`;
  return `<div class="section" id="veille-bilan">
    ${b.avertissement ? `<p class="rappel">${I.aSurveiller}<span>${esc(b.avertissement)}</span></p>` : ""}
    <h3>${graves.length ? esc(pluriel(graves.length, "page montre vos coordonnées", "pages montrent vos coordonnées")) : "Aucune page trouvée ne montre vos coordonnées"}</h3>
    ${graves.length ? liste(graves) : ""}
    ${autres.length ? `<details class="replie"><summary>${esc(pluriel(autres.length, "page cite votre nom ou un pseudo", "pages citent votre nom ou un pseudo"))}, peut-être un homonyme</summary>${liste(autres)}</details>` : ""}
    <p class="petit muet">${esc(pluriel(b.questions, "recherche", "recherches"))}, ${esc(pluriel(b.ecartees, "page écartée", "pages écartées"))} (rien de votre profil dedans)${b.non_lues ? `, ${esc(pluriel(b.non_lues, "page jugée sur son extrait", "pages jugées sur leur extrait"))}` : ""}. Un moteur ne voit pas tout : les réseaux sociaux fermés et les annuaires lui échappent souvent. Rien n’est enregistré, ce bilan disparaît à la fermeture de Reflet.</p></div>`;
}

export function carteVeille(e: VeilleEtat): string {
  const corps = !e.questions
    ? `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos numéros et vos adresses dans <a class="lien" href="#profil">votre profil</a> : les recherches en partent.</span></p>`
    : !e.a_cle
      ? `<p class="rappel">${I.cle}<span>Il faut une clé Brave Search, à ajouter une seule fois dans les <a class="lien" href="#reglages">Réglages</a>. Google et Bing n’ouvrent pas leurs résultats aux logiciels.</span></p>`
      : `<p class="petit muet">${esc(pluriel(e.questions, "recherche part", "recherches partent"))} vers Brave Search avec votre nom, vos numéros, vos adresses de courriel et vos pseudos. Jamais votre date de naissance ni votre adresse postale.</p>`;
  return `<section class="ui-card" aria-labelledby="t-veille">
    <div class="section__tete"><h2 id="t-veille">Recherche automatique</h2>
      ${e.questions && e.a_cle ? `<button type="button" class="ui-btn" id="veille-lancer">${I.recherche}${bilan ? "Relancer" : "Tout chercher"}</button>` : ""}</div>
    <p class="petit">Reflet lance toutes les recherches à votre place, lit chaque page trouvée et vous dit ce qu’elle montre de vous.</p>
    ${corps}
    <div id="veille-zone" aria-live="polite">${bilan ? resultats(bilan) : ""}</div></section>`;
}

/** Branche la carte ; `redessiner` réaffiche l'écran une fois le bilan reçu. */
export function brancherVeille(main: HTMLElement, redessiner: () => Promise<void>) {
  const attente = () => ($("#veille-zone", main).innerHTML = chargement("Recherche et lecture des pages en cours, une à deux minutes…"));
  const bouton = main.querySelector<HTMLButtonElement>("#veille-lancer");
  if (enCours && bouton) {
    bouton.disabled = true;
    attente();
  }
  bouton?.addEventListener("click", () =>
    occupe(bouton, "Recherche…", async () => {
      enCours = true;
      attente();
      try {
        bilan = await api.veilleChercher();
        enCours = false;
        annoncer(pluriel(bilan.pages.filter(sensible).length, "page montre vos coordonnées", "pages montrent vos coordonnées"));
        // L'écran a pu changer pendant la recherche : le bilan s'y affichera au retour.
        if (main.contains(bouton)) await redessiner();
        else if (main.querySelector("#veille-zone")) window.dispatchEvent(new HashChangeEvent("hashchange"));
      } catch (e) {
        enCours = false;
        const z = main.querySelector("#veille-zone");
        if (z) z.innerHTML = echec("La recherche n’a pas abouti", erreur(e));
        else annoncer(erreur(e), "erreur");
        const b = main.querySelector<HTMLButtonElement>("#veille-lancer");
        if (b) b.disabled = false;
      }
    }),
  );
  for (const li of $$<HTMLElement>("[data-page]", main))
    li.querySelector("[data-demander]")?.addEventListener("click", async () => {
      const p = bilan?.pages[Number(li.dataset.page)];
      if (!p) return;
      try {
        const deja = (await api.trouvaillesLire()).trouvailles.find((t) => t.adresse === new URL(p.adresse).href);
        const t = deja ?? (await api.trouvailleEnregistrer(enTrouvaille(p)));
        annoncer("Page ajoutée à vos demandes, courrier prêt");
        location.hash = `#web/courrier-${t.id}`;
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
}
