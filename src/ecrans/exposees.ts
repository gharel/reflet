// Mes données exposées (specs 010 à 012) : ce que la vérification a trouvé, les demandes de retrait
// et l'état de chaque donnée du profil ; la carte (017) et les photos (016) ont leur propre fichier.
import { api } from "../api";
import { construire } from "../carte";
import { aRelire, brancherSommaire, lienExterne, sommaire, teteEcran } from "../composants";
import { dateLongue, domaine, pluriel } from "../format";
import { I } from "../icones";
import { relire } from "../navigation";
import type { Compte, Demarche, ExpositionVue, Inscription, LigneDonnee, PageTrouvee, Recherche, Trouvaille, VeilleVue } from "../types";
import { $$, annoncer, erreur, esc } from "../ui";
import { carteVerification } from "../verification";
import { brancherCarte, carte } from "./carte";
import * as demandes from "./demandes";
import * as photos from "./photos";

const SENSIBLES = ["Numéro de téléphone", "Numéro erroné", "Adresse postale", "Date de naissance", "Adresse de courriel"];
/** Données publiées à côté de votre nom, absentes du profil : dites, jamais montrées. */
const INCONNUS = ["Numéro inconnu", "Adresse inconnue"];
const ETATS: Record<string, string> = { "a-demander": "Demande à envoyer", demandee: "Demande envoyée", retiree: "Retirée", refusee: "Refusée" };
/** Domaines montrés d'emblée ; les suivants se déplient. */
const MONTREES = 8;
/** Domaines gênants ouverts d'emblée : la suite se parcourt repliée. */
const OUVERTS = 3;

const CAS: [string, string][] = [
  ["page-web", "Une page publie vos données"],
  ["numero-errone", "Un numéro erroné à côté de votre nom"],
  ["annuaire", "Les annuaires"],
  ["registre", "Les registres d’entreprises"],
  ["demarchage", "Le démarchage"],
  ["fuite", "Les fuites de données"],
  ["identite", "Pièce d’identité"],
  ["banque", "Coordonnées bancaires"],
];

type Onglet = "trouve" | "carte" | "photos" | "demandes" | "donnees";
let ongletClique = false;

const sensible = (p: PageTrouvee) => p.autre_numero || p.autre_courriel || p.montre.some((m) => SENSIBLES.includes(m));
/** Les pages gardées avant la 2.3.3 ne disent pas encore qu'elles sont des PDF. */
const estPdf = (p: PageTrouvee) => p.pdf || /[./]pdf([?#]|$)/i.test(p.adresse);
const sansBarre = (a: string) => a.replace(/#.*$/, "").replace(/\/$/, "");
const erronee = (p: PageTrouvee) => p.montre.includes("Numéro erroné");

/** La trouvaille à enregistrer quand l'utilisateur demande le retrait d'une page. */
function enTrouvaille(p: PageTrouvee): Trouvaille {
  const montre = p.montre.filter((m) => SENSIBLES.includes(m));
  return {
    ...demandes.VIDE, adresse: p.adresse, montre: montre.length ? montre : ["Autre"],
    souhait: erronee(p) ? "corriger" : "retirer", numero: p.numero, deja_lue: p.dans_page,
  };
}

const badgeDonnee = (m: string) => `<span class="ui-badge ${SENSIBLES.includes(m) || INCONNUS.includes(m) ? "ui-badge--destructive" : "ui-badge--outline"}">${esc(m)}</span>`;
const badges = (l: PageTrouvee[]) => {
  const vus = [...new Set(l.flatMap((p) => [...p.montre, ...(p.autre_numero ? ["Numéro inconnu"] : []), ...(p.autre_courriel ? ["Adresse inconnue"] : []), ...(p.montre.length ? [] : ["À vérifier"])]))];
  // Dans l'en-tête d'un domaine, les données gênantes suffisent quand il y en a.
  const graves = vus.filter((m) => SENSIBLES.includes(m) || INCONNUS.includes(m));
  return (l.length > 1 && graves.length ? graves : vus).map(badgeDonnee).join("");
};

/** Chemin de la page, sans le domaine déjà écrit au-dessus ; le sous-domaine reste s'il y en a un. */
function chemin(p: PageTrouvee, dom: string): string {
  const sous = p.hote.replace(/^www\./, "");
  const reste = p.adresse.replace(/^https?:\/\/[^/]+/, "") || "/";
  let lisible = reste;
  try {
    lisible = decodeURIComponent(reste);
  } catch {
    // Adresse mal encodée : montrée telle quelle.
  }
  return (sous === dom ? "" : sous) + lisible;
}

function page(p: PageTrouvee, demande: Trouvaille | undefined, dom: string): string {
  return `<li class="page" data-page="${esc(p.adresse)}">
    <div class="page__tete">${lienExterne(p.adresse, p.titre || p.hote)}${estPdf(p) ? `<span class="ui-badge ui-badge--outline">PDF</span>` : ""}${p.nouvelle ? `<span class="ui-badge">Nouveau</span>` : ""}${demande ? `<span class="ui-badge ui-badge--outline">${esc(ETATS[demande.etat] ?? demande.etat)}</span>` : ""}
      <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ecarter="${esc(p.adresse)}" aria-label="Ce n’est pas moi, ${esc(p.titre || p.hote)}">Ce n’est pas moi</button></div>
    <p class="petit muet mono page__adresse">${esc(chemin(p, dom))}</p>
    <p class="page__montre">${badges([p])}</p>
    ${p.extrait ? `<p class="petit">${esc(p.extrait)}</p>` : ""}
    ${p.lue ? "" : `<p class="petit muet">${p.montre.length ? "Page que Reflet n’a pas pu lire : jugée sur l’extrait du moteur." : estPdf(p) ? "Le moteur propose ce PDF, mais Reflet n’a pas pu le lire (souvent un document scanné) : ouvrez-le pour vérifier." : "Le moteur la propose, mais Reflet n’a pas pu la lire : ouvrez-la pour vérifier."}</p>`}
    ${p.autre_numero ? `<p class="petit muet">Un numéro absent de votre profil figure à côté de votre nom. Ouvrez la page ; s’il est faux, ajoutez-le à <a class="lien" href="#profil">votre profil</a> comme « Numéro erroné » pour demander sa correction.</p>` : ""}
    ${p.autre_courriel ? `<p class="petit muet">Une adresse de courriel absente de votre profil figure à côté de votre nom, ou le porte. Ouvrez la page ; si c’est une de vos anciennes adresses, ajoutez-la à <a class="lien" href="#profil">votre profil</a> pour la chercher aussi dans les fuites.</p>` : ""}
    ${p.lue && !p.montre.length ? `<p class="petit muet">Votre prénom et votre nom y figurent, mais pas côte à côte : ouvrez-le pour vérifier.</p>` : ""}</li>`;
}

/** Filtre choisi, gardé quand l'écran se redessine. */
let filtreChoisi: "" | "pdf" | "traiter" = "";

/** Domaines ouverts ou fermés à la main, gardés quand l'écran se redessine. */
const ouverts = new Map<string, boolean>();

/** Un bloc à déplier par domaine, avec toutes ses pages. */
function bloc(dom: string, l: PageTrouvee[], dem: Map<string, Trouvaille>, rang: number): string {
  const graves = l.filter(sensible);
  const reste = (graves.length ? graves : l).filter((p) => !dem.has(sansBarre(p.adresse)));
  const faite = l.some((p) => dem.has(sansBarre(p.adresse)));
  const verbe = reste.some(erronee) ? "Demander la correction" : "Demander le retrait";
  const n = l.filter((p) => p.nouvelle).length;
  return `<li><details class="ui-card domaine" data-site="${esc(dom)}" ${(ouverts.get(dom) ?? (graves.length > 0 && rang < OUVERTS)) ? "open" : ""}>
    <summary><h3 class="domaine__nom">${esc(dom)}</h3><span class="petit muet">${esc(pluriel(l.length, "page", "pages"))}</span>${n ? `<span class="ui-badge">${n > 1 ? `${n} nouvelles` : "Nouveau"}</span>` : ""}<span class="domaine__montre">${badges(l)}</span></summary>
    <ul class="domaine__pages">${[...graves, ...l.filter((p) => !sensible(p))].map((p) => page(p, dem.get(sansBarre(p.adresse)), dom)).join("")}</ul>
    <div class="ligne-actions">${reste.length ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-demander="${esc(reste.map((p) => p.adresse).join(" "))}">${I.courriel}${verbe}${reste.length > 1 ? ` (${reste.length} pages)` : ""}</button>` : ""}${faite ? `<a class="ui-btn ui-btn--outline ui-btn--sm" href="#exposees/demandes">Voir la demande</a>` : ""}</div></details></li>`;
}

function comptes(l: Compte[]): string {
  return `<table class="tableau"><thead><tr><th scope="col">Service</th><th scope="col">Votre identifiant</th><th scope="col"><span class="sr">Actions</span></th></tr></thead><tbody>${l
    .map(
      (c) => `<tr data-compte><th scope="row">${esc(c.service)}${c.nouveau ? ` <span class="ui-badge">Nouveau</span>` : ""}</th><td class="mono">${esc(c.identifiant)}</td>
      <td><div class="ligne-actions">${lienExterne(c.adresse, "Voir le profil")}<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ecarter="${esc(c.adresse)}" aria-label="Ce n’est pas moi, ${esc(c.service)}">Ce n’est pas moi</button></div></td></tr>`,
    )
    .join("")}</tbody></table>`;
}

function registres(l: Inscription[], demarches: Demarche[]): string {
  return `<section class="ui-card" aria-labelledby="t-registres"><h2 id="t-registres">Registres officiels : ${esc(pluriel(l.length, "entrée à votre nom", "entrées à votre nom"))}</h2>
    <ul class="domaine__pages photos__liste">${l
      .map((r) => {
        const titre = r.titre || r.role || r.registre;
        return `<li class="page" data-registre><div class="page__tete">${lienExterne(r.adresse, titre)}${r.nouveau ? `<span class="ui-badge">Nouveau</span>` : ""}<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-ecarter="${esc(r.adresse)}" aria-label="Ce n’est pas moi, ${esc(titre)}">Ce n’est pas moi</button></div>
      <p class="petit muet">${esc([r.registre, r.titre ? r.role : "", r.lieu, r.date ? dateLongue(r.date) : "", r.active ? "" : "cessée"].filter(Boolean).join(", "))}.</p>
      <p class="page__montre">${r.montre.map(badgeDonnee).join("")}</p>
      <p class="petit muet">${r.confirme ? "L’année de naissance publiée est la vôtre." : "Même nom que vous, sans année de naissance pour trancher : ce peut être un homonyme."}</p></li>`;
      })
      .join("")}</ul>
    <details class="replie"><summary>Masquer ce qui peut l’être</summary>${fiches(demarches)}<p class="petit">${aRelire()}</p></details></section>`;
}

function tableauRecherches(liste: Recherche[]): string {
  const groupes = new Map<string, Map<string, Recherche[]>>();
  for (const r of liste) {
    const g = groupes.get(r.groupe) ?? new Map<string, Recherche[]>();
    const memes = g.get(r.titre) ?? [];
    if (!memes.some((x) => x.adresse === r.adresse)) g.set(r.titre, [...memes, r]);
    groupes.set(r.groupe, g);
  }
  return [...groupes]
    .map(
      ([g, m]) => `<div class="section"><h3 class="petit muet">${esc(g)}</h3><table class="tableau tableau--recherches"><tbody>${[...m]
        .map(([t, l]) => `<tr><td>${esc(t)}</td><td><div class="ligne-actions">${l.map((r) => lienExterne(r.adresse, r.moteur)).join("")}</div></td></tr>`)
        .join("")}</tbody></table></div>`,
    )
    .join("");
}

function trouve(v: VeilleVue, dem: Map<string, Trouvaille>, aLaMain: Recherche[], demarches: Demarche[]): string {
  const b = v.bilan;
  // Les nouvelles d'abord ; le cœur a déjà trié par gravité.
  const nPdf = (b?.pages ?? []).filter(estPdf).length;
  const aTraiter = (p: PageTrouvee) => sensible(p) && !dem.has(sansBarre(p.adresse));
  const nTraiter = (b?.pages ?? []).filter(aTraiter).length;
  const filtre = filtreChoisi === "pdf" && nPdf > 0;
  const traiter = filtreChoisi === "traiter" && nTraiter > 0;
  const pages = (b?.pages ?? []).filter((p) => (filtre ? estPdf(p) : !traiter || aTraiter(p))).sort((x, y) => Number(y.nouvelle) - Number(x.nouvelle));
  const sites = new Map<string, PageTrouvee[]>();
  for (const p of pages) sites.set(domaine(p.hote), [...(sites.get(domaine(p.hote)) ?? []), p]);
  // Chaque domaine paraît une seule fois, dans la partie de sa page la plus gênante.
  const tous = [...sites];
  const graves = tous.filter(([, l]) => l.some(sensible));
  const citent = tous.filter(([, l]) => !l.some(sensible) && l.some((p) => p.montre.length));
  const illisibles = tous.filter(([, l]) => l.every((p) => !p.montre.length && !sensible(p)));
  const total = (l: typeof tous) => l.reduce((n, [, x]) => n + x.length, 0);
  const sur = (l: typeof tous) => (l.length > 1 ? `, sur ${l.length} sites` : "");
  const liste = (l: typeof tous) => {
    const c = l.map(([d, x], i) => bloc(d, x, dem, i));
    return `<ul class="fiches">${c.slice(0, MONTREES).join("")}</ul>${c.length > MONTREES ? `<details class="replie"><summary>${esc(pluriel(c.length - MONTREES, "autre site", "autres sites"))}</summary><ul class="fiches">${c.slice(MONTREES).join("")}</ul></details>` : ""}`;
  };
  const suite = (id: string, l: typeof tous, un: string, plusieurs: string, aide: string) =>
    l.length ? `<h2 id="${id}">${esc(pluriel(total(l), un, plusieurs) + sur(l))}</h2><p class="petit muet">${esc(aide)}</p>${liste(l)}` : "";
  const nGraves = pages.filter(sensible).length;
  const ecartees = v.ecartees.length + v.comptes_ecartes.length + v.registres_ecartes.length;
  const parties: [string, string][] = [];
  if (b) parties.push(["t-pages", `Pages (${b.pages.length})`]);
  if (v.registres.length) parties.push(["t-registres", `Registres (${v.registres.length})`]);
  if (v.comptes.length) parties.push(["t-comptes", `Comptes (${v.comptes.length})`]);
  if (ecartees) parties.push(["ecartes", `Écartés (${ecartees})`]);
  parties.push(["a-la-main", "Chercher à la main"]);
  return `${parties.length > 2 ? sommaire("Parties des résultats", parties) : ""}${
    b
      ? `<section class="section" id="resultats" aria-labelledby="t-pages"><div class="section__tete"><h2 id="t-pages">${nGraves ? esc(pluriel(nGraves, "page montre vos coordonnées", "pages montrent vos coordonnées") + sur(graves)) : filtre ? "Aucun PDF trouvé ne montre vos coordonnées" : "Aucune page trouvée ne montre vos coordonnées"}</h2><div class="ligne-actions">${nTraiter ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-filtre="traiter" aria-pressed="${traiter}">À traiter (${nTraiter})</button>` : ""}${nPdf ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-filtre="pdf" aria-pressed="${filtre}">PDF seulement (${nPdf})</button>` : ""}${tous.length > 1 ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-deplier>Tout déplier</button>` : ""}</div></div>
      ${b.disparues.length ? `<p class="rappel">${I.enOrdre}<span>${esc(pluriel(b.disparues.length, "page que Reflet connaissait ne montre", "pages que Reflet connaissait ne montrent"))} plus rien de vous.</span></p>` : ""}
      ${graves.length ? liste(graves) : ""}
      ${suite("t-citent", citent, "page cite votre nom ou un pseudo", "pages citent votre nom ou un pseudo", "Sans coordonnées. Ce peut être un homonyme.")}
      ${suite("t-illisibles", illisibles, "page à vérifier vous-même", "pages à vérifier vous-même", "Réseaux sociaux fermés aux logiciels, PDF scannés.")}
      <p class="petit muet">${esc(pluriel(b.questions, "recherche", "recherches"))}${b.restantes ? ` (${esc(pluriel(b.restantes, "autre reste", "autres restent"))} à faire)` : ""} le ${esc(dateLongue(b.le))}, ${esc(pluriel(b.ecartees, "page écartée", "pages écartées"))} (rien de votre profil dedans). Un moteur ne voit pas tout : les réseaux sociaux fermés et les annuaires lui échappent souvent.</p></section>`
      : ""
  }
  ${v.registres.length ? registres(v.registres, demarches.filter((d) => d.cas === "registre")) : ""}
  ${
    v.comptes.length
      ? `<section class="ui-card" aria-labelledby="t-comptes"><h2 id="t-comptes">${esc(pluriel(v.comptes.length, "compte existe", "comptes existent"))} à vos pseudos</h2>
      <p class="petit">Un pseudo peut appartenir à quelqu’un d’autre : ouvrez le profil pour vérifier. Si c’est un vieux compte à vous, connectez-vous et supprimez-le, il peut fuir à son tour.</p>
      ${comptes(v.comptes)}</section>`
      : ""
  }
  ${
    ecartees
      ? `<details class="ui-card replie" id="ecartes"><summary>${esc(pluriel(ecartees, "résultat écarté", "résultats écartés"))} (« Ce n’est pas moi »)</summary><ul class="liste-ecartes">${[
          ...v.ecartees.map((p) => [p.adresse, p.titre || p.hote]),
          ...v.comptes_ecartes.map((c) => [c.adresse, `${c.service}, ${c.identifiant}`]),
          ...v.registres_ecartes.map((r) => [r.adresse, r.titre || r.registre]),
        ]
          .map(([a, t]) => `<li><span><strong>${esc(t)}</strong><br><span class="petit muet mono page__adresse">${esc(a)}</span></span><button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-remettre="${esc(a)}">Remettre</button></li>`)
          .join("")}</ul></details>`
      : ""
  }
  <details class="ui-card replie" id="a-la-main"><summary>Chercher à la main dans votre navigateur (Google, Bing, annuaires, photos)</summary><div class="section">
    <p class="petit muet">Une page gênante ? <a class="lien" href="#exposees/demandes/nouvelle">Notez-la</a> pour préparer le courrier.</p>
    ${tableauRecherches(aLaMain)}
  </div></details>`;
}

function badge(l: LigneDonnee): string {
  if (l.etat === "exposee") return `<span class="ui-badge ui-badge--destructive">Exposée</span>`;
  if (l.etat === "rien") return `<span class="ui-badge ui-badge--success">Rien trouvé</span>`;
  if (l.etat === "partiel") return `<span class="ui-badge ui-badge--outline">Recherche incomplète</span>`;
  return `<span class="ui-badge ui-badge--outline">Pas encore cherchée</span>`;
}

function detail(l: LigneDonnee): string {
  const v: string[] = [];
  if (l.pages) v.push(`<a class="lien" href="#exposees">Sur ${esc(pluriel(l.pages, "page", "pages"))}</a>`);
  if (l.registres) v.push(`<a class="lien" href="#exposees">Dans ${esc(pluriel(l.registres, "entrée de registre", "entrées de registres"))}</a>`);
  if (l.fuites) v.push(`<a class="lien" href="#fuites">${esc(pluriel(l.fuites, "fuite", "fuites"))} à traiter</a>`);
  if (!v.length && l.le) v.push(`Le ${esc(dateLongue(l.le))}`);
  if (l.genre === "telephone" && l.nature) v.push(esc(l.nature));
  if (l.genre === "naissance" || l.genre === "adresse") v.push("Jamais envoyée : comparée aux pages sur votre ordinateur");
  return v.join(". ") + (v.length ? "." : "");
}

const fiches = (liste: Demarche[]) =>
  `<ul class="fiches">${liste
    .map(
      (d) => `<li class="fiche"><div class="fiche__corps fiche__corps--seul"><p><strong>${esc(d.titre)}</strong></p><p class="petit">${esc(d.texte)}</p>
            ${d.cas === "page-web" || d.cas === "numero-errone" ? `<p><a class="ui-btn ui-btn--outline ui-btn--sm" href="#exposees/demandes/nouvelle">${I.plus}Noter une page</a></p>` : ""}
            ${d.lien ? `<p>${lienExterne(d.lien, "Ouvrir la page officielle")}</p>` : ""}</div></li>`,
    )
    .join("")}</ul>`;

function listeDemarches(liste: Demarche[]): string {
  return CAS.filter(([c]) => liste.some((d) => d.cas === c))
    .map(
      ([c, titre]) => `<details class="replie"><summary>${esc(titre)}</summary>${fiches(liste.filter((d) => d.cas === c))}</details>`,
    )
    .join("");
}

function donnees(v: ExpositionVue): string {
  const n = v.lignes.filter((l) => l.etat === "exposee").length;
  return `<section class="ui-card" aria-labelledby="t-donnees">
      <div class="section__tete"><h2 id="t-donnees">${n ? esc(pluriel(n, "donnée exposée", "données exposées")) : "Vos données"}</h2><a class="ui-btn ui-btn--outline ui-btn--sm" href="#profil">${I.profil}Modifier le profil</a></div>
      ${
        v.lignes.length
          ? `<table class="tableau tableau--donnees"><thead><tr><th scope="col">Donnée</th><th scope="col">État</th><th scope="col">Détail</th></tr></thead><tbody>${v.lignes
              .map(
                (l) => `<tr data-cle="${esc(l.cle)}"><th scope="row"><span class="petit muet">${esc(l.libelle)}</span><br><span class="donnee__valeur${l.genre === "telephone" || l.genre === "courriel" ? " mono" : ""}">${esc(l.genre === "naissance" ? dateLongue(l.valeur) : l.valeur)}</span></th>
                <td>${badge(l)}</td><td class="petit">${detail(l)}</td></tr>`,
              )
              .join("")}</tbody></table>`
          : `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos numéros et vos adresses dans <a class="lien" href="#profil">votre profil</a>.</span></p>`
      }</section>
    <section class="ui-card" aria-labelledby="t-dem">
      <h2 id="t-dem">Effacer ou se protéger ${v.territoire === "metropole" ? "en métropole" : "en Nouvelle-Calédonie"}</h2>
      ${listeDemarches(v.demarches)}
      <p class="petit">${aRelire()}. Vérifiez les démarches et les liens avant de vous y fier.</p>
    </section>`;
}

export async function afficher(main: HTMLElement, param = "") {
  const [premier, ...reste] = param.split("/");
  const onglet = (["demandes", "donnees", "carte", "photos"] as Onglet[]).find((o) => o === premier) ?? "trouve";
  const [v, veille, vue, recherches] = await Promise.all([api.expositionLire(), api.veilleLire(), api.trouvaillesLire(), api.recherchesLire()]);
  const dem = new Map(vue.trouvailles.map((t) => [sansBarre(t.adresse), t]));
  const ouvertes = vue.trouvailles.filter(demandes.ouverte).length;
  const onglets: [Onglet, string, string][] = [
    ["trouve", "#exposees", `Trouvé${veille.bilan ? ` (${veille.bilan.pages.length})` : ""}`],
    ["carte", "#exposees/carte", "Carte"],
    ["photos", "#exposees/photos", "Photos"],
    ["demandes", "#exposees/demandes", `Mes demandes${ouvertes ? ` (${ouvertes})` : ""}`],
    ["donnees", "#exposees/donnees", "État par donnée"],
  ];
  let plan = "";
  if (onglet === "carte") {
    const [e, f] = await Promise.all([api.etatInitial(), api.fuitesListe()]);
    plan = carte(construire({ lignes: v.lignes, pseudos: e.profil.pseudos, pages: veille.bilan?.pages ?? [], comptes: veille.comptes, registres: veille.registres, fuites: f.fuites, demandes: vue.trouvailles }), veille.bilan !== null);
  }
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Mes données exposées", "Où votre nom, vos numéros et vos adresses apparaissent, et comment les faire effacer.")}
    <nav class="ui-tabs ui-tabs--block onglets" aria-label="Mes données exposées">${onglets
      .map(([id, h, t]) => `<a class="ui-tabs__trigger" href="${h}" ${id === onglet ? 'aria-current="true"' : ""} data-onglet="${id}">${esc(t)}</a>`)
      .join("")}</nav>
    ${onglet === "trouve" ? carteVerification(veille.derniere, veille.questions, veille.moteurs) + trouve(veille, dem, [...v.recherches, ...recherches], v.demarches) : ""}
    ${plan}
    ${onglet === "donnees" ? donnees(v) : ""}
    ${onglet === "demandes" ? `<div data-demandes></div>` : ""}
    ${onglet === "photos" ? `<div class="section" data-photos></div>` : ""}</section>`;

  for (const a of $$<HTMLAnchorElement>("[data-onglet]", main)) a.addEventListener("click", () => (ongletClique = true));
  if (ongletClique) main.querySelector<HTMLElement>('[data-onglet][aria-current="true"]')?.focus({ preventScroll: true });
  ongletClique = false;

  brancherSommaire(main.querySelector<HTMLElement>(".ecran")!);
  if (onglet === "demandes") demandes.afficher(main.querySelector<HTMLElement>("[data-demandes]")!, vue, reste.join("/"));

  if (onglet === "carte") brancherCarte(main);
  if (onglet === "photos")
    await photos.afficher(main.querySelector<HTMLElement>("[data-photos]")!, veille.bilan !== null, new Set(vue.trouvailles.map((t) => t.adresse)), async (adresse) => {
      const p = (veille.bilan?.pages ?? []).find((x) => x.adresse === adresse);
      const base = p ? enTrouvaille(p) : { ...demandes.VIDE, adresse, montre: [] };
      try {
        const t = await api.trouvailleEnregistrer({ ...base, montre: [...base.montre.filter((m) => m !== "Autre"), "Photo"] });
        annoncer("Page ajoutée à vos demandes, courrier prêt");
        location.hash = `#exposees/demandes/courrier-${t.id}`;
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });

  const ecarter = async (adresse: string, oui: boolean) => {
    try {
      await api.veilleEcarter(adresse, oui);
      await relire();
      annoncer(oui ? "Écarté. « Remettre » se trouve en bas de l’écran." : "Remis dans les résultats");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  };
  for (const b of $$<HTMLButtonElement>("[data-ecarter]", main)) b.addEventListener("click", () => void ecarter(b.dataset.ecarter!, true));
  for (const b of $$<HTMLButtonElement>("[data-remettre]", main)) b.addEventListener("click", () => void ecarter(b.dataset.remettre!, false));
  for (const d of $$<HTMLDetailsElement>("details[data-site]", main))
    d.querySelector("summary")?.addEventListener("click", () => ouverts.set(d.dataset.site!, !d.open));
  for (const b of $$<HTMLButtonElement>("[data-filtre]", main))
    b.addEventListener("click", async () => {
      const f = b.dataset.filtre as "pdf" | "traiter";
      filtreChoisi = filtreChoisi === f ? "" : f;
      await relire();
      document.querySelector<HTMLElement>(`[data-filtre="${f}"]`)?.focus({ preventScroll: true });
    });
  main.querySelector("[data-deplier]")?.addEventListener("click", (ev) => {
    const b = ev.currentTarget as HTMLButtonElement;
    const ouvrir = b.textContent === "Tout déplier";
    for (const d of $$<HTMLDetailsElement>("#resultats details", main)) {
      d.open = ouvrir;
      if (d.dataset.site) ouverts.set(d.dataset.site, ouvrir);
    }
    b.textContent = ouvrir ? "Tout replier" : "Tout déplier";
  });
  for (const b of $$<HTMLButtonElement>("[data-demander]", main))
    b.addEventListener("click", async () => {
      b.disabled = true;
      const adresses = b.dataset.demander!.split(" ");
      const pages = (veille.bilan?.pages ?? []).filter((p) => adresses.includes(p.adresse));
      try {
        let premiere: Trouvaille | undefined;
        for (const p of pages) {
          const t = await api.trouvailleEnregistrer(enTrouvaille(p));
          premiere ??= t;
        }
        annoncer(pages.length > 1 ? `${pages.length} pages ajoutées à vos demandes${new Set(pages.map((p) => p.hote.replace(/^www\./, ""))).size === 1 ? ", un seul courrier" : ""}` : "Page ajoutée à vos demandes, courrier prêt");
        if (premiere) location.hash = `#exposees/demandes/courrier-${premiere.id}`;
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
}
