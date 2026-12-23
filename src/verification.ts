// « Tout vérifier » (spec 012) : une seule vérification à la fois, suivie depuis l'accueil et depuis
// « Mes données exposées ». Elle continue quand on change d'écran.
import { api } from "./api";
import { dateHeure, pluriel } from "./format";
import { I } from "./icones";
import { relire, signalerChangement } from "./navigation";
import type { PageTrouvee, Progression, Resume } from "./types";
import { $$, annoncer, erreur, esc } from "./ui";

/** Part de chaque étape dans la barre, en pourcentage. */
const ETAPES: Record<string, { de: number; a: number; texte: string }> = {
  fuites: { de: 0, a: 8, texte: "Fuites de données" },
  recherche: { de: 8, a: 35, texte: "Recherches sur le web" },
  lecture: { de: 35, a: 70, texte: "Lecture des pages trouvées" },
  precision: { de: 70, a: 82, texte: "Recherches plus précises" },
  comptes: { de: 82, a: 94, texte: "Comptes à vos pseudos" },
  registres: { de: 94, a: 97, texte: "Registres d’entreprises" },
  demandes: { de: 97, a: 100, texte: "Relecture de vos demandes" },
};
/** Avec l'extension compagnon, les recherches du navigateur prennent l'essentiel du temps. */
const AVEC_NAVIGATEUR: typeof ETAPES = {
  ...Object.fromEntries(Object.entries(ETAPES).map(([k, e]) => [k, { ...e, de: e.de * 0.3, a: e.a * 0.3 }])),
  navigateur: { de: 30, a: 90, texte: "Recherches dans votre navigateur" },
  liens: { de: 90, a: 100, texte: "Lecture des liens reçus" },
};
let moteursActifs: string[] = [];

let enCours = false;
let arret = false;
let etat: Progression = { etape: "fuites", fait: 0, total: 0, page: null };
let vues: PageTrouvee[] = [];
let echecDernier = "";

export const verificationEnCours = () => enCours;

export function phraseResume(r: Resume): string {
  const v = [
    r.nouvelles_fuites && pluriel(r.nouvelles_fuites, "nouvelle fuite", "nouvelles fuites"),
    r.nouvelles_pages && pluriel(r.nouvelles_pages, "nouvelle page avec vos coordonnées", "nouvelles pages avec vos coordonnées"),
    r.nouveaux_comptes && pluriel(r.nouveaux_comptes, "nouveau compte", "nouveaux comptes"),
    r.nouveaux_registres && pluriel(r.nouveaux_registres, "nouvelle entrée dans un registre", "nouvelles entrées dans des registres"),
    r.demandes_disparues && pluriel(r.demandes_disparues, "demande aboutie à confirmer", "demandes abouties à confirmer"),
  ].filter(Boolean);
  return v.length ? v.join(", ") : "rien de nouveau";
}

function suivi(): string {
  const etapes = moteursActifs.length ? AVEC_NAVIGATEUR : ETAPES;
  const ordre = Object.keys(etapes);
  const e = etapes[etat.etape] ?? etapes.fuites;
  const controles = etat.controles ?? [];
  const part = etat.total ? etat.fait / etat.total : 0;
  const pct = Math.round(e.de + (e.a - e.de) * part);
  return `<p class="petit"><strong>Étape ${ordre.indexOf(etat.etape) + 1} sur ${ordre.length}</strong> : ${esc(e.texte.toLowerCase())}${etat.total ? `, ${etat.fait} sur ${etat.total}` : ""}</p>
    <div class="jauge jauge--large" role="progressbar" aria-label="Avancement de la vérification" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${pct}"><span style="width:${pct}%"></span></div>
    ${controles.length ? `<div class="ui-alert" role="alert">${I.aSurveiller}<div><p class="ui-alert__title">${esc(controles.join(", "))} ${controles.length > 1 ? "demandent" : "demande"} un contrôle</p><p class="ui-alert__description">Passez-le vous-même dans la fenêtre de recherche du navigateur : la suite repart toute seule. Sans réponse en trois minutes, ce moteur est laissé de côté.</p></div></div>` : etat.etape === "navigateur" ? `<p class="petit muet">Une fenêtre de recherche est ouverte dans votre navigateur. Laissez-la ouverte, vous pouvez travailler à côté.</p>` : ""}
    ${
      vues.length
        ? `<ul class="au-fil">${vues
            .slice(-4)
            .reverse()
            .map((p) => `<li>${I.aSurveiller}<span>${esc(p.hote)}</span><span class="muet">${esc(p.montre.filter((m) => m !== "Nom" && m !== "Pseudo").join(", "))}</span></li>`)
            .join("")}</ul>${vues.length > 4 ? `<p class="petit muet">Et ${vues.length - 4} autres.</p>` : ""}`
        : `<p class="petit muet">Vous pouvez changer d’écran, la vérification continue.</p>`
    }`;
}

function repos(derniere: Resume | null): string {
  if (echecDernier) return `<p class="rappel">${I.aSurveiller}<span>${esc(echecDernier)}</span></p>`;
  if (!derniere) return `<p class="petit">Reflet cherche vos données dans les fuites connues et sur le web, lit chaque page trouvée et vous dit ce qu’elle montre de vous. Comptez une à deux minutes.</p>`;
  const limite = derniere.limite
    ? `<div class="ui-alert" role="note">${I.aSurveiller}<div><p class="ui-alert__title">Recherche incomplète</p>
      <p class="ui-alert__description">Le moteur gratuit a atteint sa limite du jour pour votre connexion. Reflet garde ce qui est trouvé et reprendra par les recherches qui restent : relancez demain. Pour continuer tout de suite, ajoutez une clé Firecrawl gratuite, sans carte bancaire.</p>
      <p><a class="ui-btn ui-btn--outline ui-btn--sm" href="#reglages">${I.cle}Ajouter une clé</a></p></div></div>`
    : "";
  return `${limite}<p class="petit">${derniere.arretee ? "Arrêtée avant la fin" : "Terminée"} le ${esc(dateHeure(derniere.le))} : ${esc(phraseResume(derniere))}.</p>
    ${derniere.avertissements.length ? `<details class="replie"><summary>${esc(pluriel(derniere.avertissements.length, "source incomplète", "sources incomplètes"))}</summary><ul class="liste petit">${derniere.avertissements.map((a) => `<li>${esc(a)}</li>`).join("")}</ul></details>` : ""}`;
}

/** Carte à poser dans un écran ; `brancherVerification` l'anime. */
export function carteVerification(derniere: Resume | null, questions: number, moteurs: string[] = []): string {
  moteursActifs = moteurs;
  const pret = questions > 0;
  return `<section class="ui-card" aria-labelledby="t-verif" data-verification>
    <div class="section__tete"><h2 id="t-verif">Vérification</h2>
      ${
        !pret
          ? ""
          : enCours
            ? `<button type="button" class="ui-btn ui-btn--outline" data-arreter ${arret ? "disabled" : ""}>${arret ? "Arrêt…" : "Arrêter"}</button>`
            : `<button type="button" class="ui-btn" data-tout-verifier>${I.recherche}Tout vérifier</button>`
      }</div>
    <div data-suivi>${
      pret
        ? enCours
          ? suivi()
          : repos(derniere)
        : `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos numéros et vos adresses dans <a class="lien" href="#profil">votre profil</a> : les recherches en partent.</span></p>`
    }</div>
    ${
      pret && !enCours
        ? `<details class="replie"><summary>Ce qui part, et vers qui</summary><ul class="liste petit">
        <li>Firecrawl, moteur de recherche aux États-Unis : votre nom, votre commune, vos numéros, vos adresses de courriel et vos pseudos, en ${questions} recherche${questions > 1 ? "s" : ""}, du général au précis, puis 8 au plus sur les sites où vous apparaissez. Il ne dit pas combien de temps il les garde.</li>
        ${moteurs.length ? `<li>${esc(moteurs.join(", "))}, par l’extension de votre navigateur : les mêmes recherches, une toutes les 20 à 40 secondes. Comptez 10 à 20 minutes. Vos comptes ouverts dans ce navigateur y sont visibles des moteurs.</li>` : ""}
        <li>Leginova, le Journal officiel de la Nouvelle-Calédonie : votre nom, si votre profil est en Nouvelle-Calédonie.</li>
        <li>XposedOrNot : vos adresses de courriel. LeakCheck et Gravatar : leur empreinte seulement.</li>
        <li>GitHub, Bluesky, Wikipédia et huit autres services : vos pseudos, pour savoir si un compte existe.</li>
        <li>Recherche d’entreprises, BODACC et RIDET, registres publics : votre prénom et votre nom.</li>
        <li>Votre date de naissance et votre adresse postale ne partent jamais.</li></ul></details>`
        : ""
    }</section>`;
}

/** Redessine le suivi là où il est affiché, sans toucher au reste de l'écran. */
function redessiner() {
  for (const z of $$<HTMLElement>("[data-verification] [data-suivi]")) z.innerHTML = suivi();
}

export async function lancerVerification() {
  if (enCours) return;
  enCours = true;
  arret = false;
  vues = [];
  echecDernier = "";
  etat = { etape: "fuites", fait: 0, total: 0, page: null };
  annoncer("Vérification lancée");
  if (document.querySelector("[data-verification]")) void relire();
  try {
    const r = await api.toutVerifier();
    annoncer(r.arretee ? "Vérification arrêtée, résultats partiels gardés" : `Vérification terminée : ${phraseResume(r)}`);
  } catch (e) {
    echecDernier = erreur(e);
    annoncer(echecDernier, "erreur");
  } finally {
    enCours = false;
  }
  signalerChangement();
  // Un courrier ou un formulaire ouvert ne doit pas disparaître sous les doigts.
  if (document.querySelector("[data-verification]")) void relire();
}

/** À appeler une fois, au démarrage. */
export function suivreVerification() {
  void api.suivre((p) => {
    if (!enCours) return;
    etat = p;
    if (p.page) vues.push(p.page);
    redessiner();
  });
  document.addEventListener("click", (ev) => {
    const cible = ev.target as HTMLElement;
    if (cible.closest("[data-tout-verifier]")) void lancerVerification();
    const b = cible.closest<HTMLButtonElement>("[data-arreter]");
    if (!b) return;
    arret = true;
    b.disabled = true;
    b.textContent = "Arrêt…";
    void api.verificationArreter();
  });
}
