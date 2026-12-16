// Onglet « Photos » (spec 016) : photos suivies, copies trouvées, et données cachées d'un fichier
// avant publication. Aucune image ne part d'ici : les recherches inversées s'ouvrent d'un clic.
import { api } from "../api";
import { lienExterne } from "../composants";
import { dateHeure, dateLongue, pluriel } from "../format";
import { I } from "../icones";
import { relire } from "../navigation";
import type { Album, Examen, Photo, Progression } from "../types";
import { $, $$, annoncer, erreur, esc, occupe } from "../ui";
import { verificationEnCours } from "../verification";

const MOTEURS: [string, string, string][] = [
  ["Google Lens", "https://lens.google.com/uploadbyurl?url=", "https://lens.google.com/"],
  ["Bing", "https://www.bing.com/images/search?view=detailv2&iss=sbi&q=imgurl:", "https://www.bing.com/visualsearch"],
  ["TinEye", "https://tineye.com/search?url=", "https://tineye.com/"],
];
const TAILLE_MAX = 25 * 1024 * 1024;

let enCours = false;
let etat: Progression | null = null;
let suivie = false;
/** Fichier en cours d'examen : gardé en mémoire le temps de l'écran, jamais ailleurs. */
let fichier: { nom: string; donnees: string; examen: Examen } | null = null;

const moteurs = (image: string) => MOTEURS.map(([n, avec, sans]) => lienExterne(image ? avec + encodeURIComponent(image) : sans, n)).join("");

function avancement(): string {
  const pct = etat?.total ? Math.round((etat.fait / etat.total) * 100) : 0;
  return `<p class="petit">${etat?.total ? `Pages relues : ${etat.fait} sur ${etat.total}` : "Lecture des photos de vos comptes"}</p>
    <div class="jauge jauge--large" role="progressbar" aria-label="Avancement de la comparaison" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${pct}"><span style="width:${pct}%"></span></div>`;
}

function ligne(p: Photo): string {
  return `<li class="page" data-photo="${esc(p.id)}"><div class="page__tete"><strong>${esc(p.nom)}${p.compte ? "" : ` le ${esc(dateLongue(p.ajoutee_le))}`}</strong>${p.compte ? "" : `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-oublier="${esc(p.id)}">Ne plus suivre</button>`}</div>
    <div class="ligne-actions photos__moteurs">${p.image ? `<span class="petit muet">Chercher cette photo :</span>` : `<span class="petit muet">Déposez le fichier vous-même :</span>`}${moteurs(p.image)}</div></li>`;
}

function copies(a: Album, demandees: Set<string>): string {
  if (!a.le || !a.photos.length) return "";
  const noms = new Map(a.photos.map((p) => [p.id, p.nom]));
  return `<section class="ui-card" aria-labelledby="t-copies"><h2 id="t-copies">${a.copies.length ? `${esc(pluriel(a.copies.length, "page reprend", "pages reprennent"))} une de vos photos` : "Aucune copie dans les pages trouvées"}</h2>
    ${
      a.copies.length
        ? `<ul class="domaine__pages photos__liste">${a.copies
            .map(
              (c) => `<li class="page" data-copie><div class="page__tete">${lienExterne(c.page, c.titre || c.hote)}${
                demandees.has(c.page) ? `<span class="ui-badge ui-badge--outline">Demande notée</span>` : `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-demander-photo="${esc(c.page)}" aria-label="Demander le retrait, ${esc(c.titre || c.hote)}">${I.courriel}Demander le retrait</button>`
              }</div><p class="petit muet">${esc(c.hote.replace(/^www\./, ""))}, même image que « ${esc(noms.get(c.photo) ?? "Photo suivie")} ».</p></li>`,
            )
            .join("")}</ul>`
        : ""
    }
    <p class="petit muet">${esc(pluriel(a.images, "image comparée", "images comparées"))} sur ${esc(pluriel(a.pages, "page", "pages"))} le ${esc(dateHeure(a.le))}. Reflet ne regarde que les pages déjà trouvées : pour le reste du web, utilisez les recherches par image ci-dessus.</p></section>`;
}

function resultat(): string {
  if (!fichier) return "";
  const e = fichier.examen;
  return `<div class="section" data-examen><h3>${esc(fichier.nom)}</h3>
    ${
      e.cachees.length
        ? `${e.position ? `<div class="ui-alert ui-alert--destructive" role="note">${I.aTraiter}<div><p class="ui-alert__title">Cette photo dit où elle a été prise</p><p class="ui-alert__description">La position figure dans le fichier. Publiée telle quelle, elle peut révéler votre domicile.</p></div></div>` : ""}
      <dl class="valeurs">${e.cachees.map(([k, v]) => `<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join("")}</dl>`
        : `<p class="rappel">${I.enOrdre}<span>Aucune donnée cachée reconnue dans ce fichier.</span></p>`
    }
    <div class="ligne-actions">${e.cachees.length ? `<button type="button" class="ui-btn ui-btn--sm" data-nettoyer>${I.importer}Enregistrer une copie nettoyée</button>` : ""}
      ${e.empreinte ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-suivre-photo>Suivre cette photo</button>` : `<span class="petit muet">Image trop simple ou trop petite pour être suivie.</span>`}</div></div>`;
}

const enBase64 = (f: File) =>
  new Promise<string>((resoudre, rejeter) => {
    const l = new FileReader();
    l.onload = () => resoudre(String(l.result).split(",")[1] ?? "");
    l.onerror = () => rejeter(new Error("Fichier illisible"));
    l.readAsDataURL(f);
  });

export async function afficher(zone: HTMLElement, cherche: boolean, demandees: Set<string>, demander: (page: string) => Promise<void>) {
  const a = await api.photosLire();
  if (!suivie) {
    suivie = true;
    void api.suivre((p) => {
      if (!enCours || p.etape !== "photos") return;
      etat = p;
      const z = document.querySelector("[data-avancement]");
      if (z) z.innerHTML = avancement();
    });
  }
  const bouton = enCours
    ? `<button type="button" class="ui-btn ui-btn--outline" data-arret-photos>Arrêter</button>`
    : `<button type="button" class="ui-btn" data-comparer ${cherche ? "" : "disabled"}>${I.recherche}Comparer</button>`;
  zone.innerHTML = `<section class="ui-card" aria-labelledby="t-photos"><div class="section__tete"><h2 id="t-photos">Vos photos suivies</h2>${bouton}</div>
      <p class="petit">Reflet compare les photos publiques de vos comptes aux images des pages déjà trouvées. Il compare des images, jamais des visages, et n’en envoie aucune.</p>
      ${cherche ? "" : `<p class="rappel">${I.information}<span>Lancez d’abord « Tout vérifier » dans <a class="lien" href="#exposees">Trouvé</a> : la comparaison part des pages et des comptes trouvés.</span></p>`}
      ${enCours ? `<div data-avancement>${avancement()}</div>` : ""}
      ${a.photos.length ? `<ul class="domaine__pages photos__liste">${a.photos.map(ligne).join("")}</ul>` : a.le ? `<p class="petit muet">Aucun de vos comptes trouvés ne publie de photo lisible. Vous pouvez suivre un fichier ci-dessous.</p>` : ""}
      ${a.photos.some((p) => p.image) ? `<p class="petit muet">Ouvrir une recherche par image transmet l’adresse de la photo au moteur choisi.</p>` : ""}</section>
    ${copies(a, demandees)}
    <section class="ui-card" aria-labelledby="t-avant"><h2 id="t-avant">Avant de publier une photo</h2>
      <p class="petit">Un fichier photo peut contenir la position, l’appareil et la date. Reflet les montre et enregistre une copie sans elles. Le fichier n’est ni envoyé ni gardé.</p>
      <div class="ui-field"><label class="ui-label" for="fichier-photo">Photo à examiner</label><input class="ui-input" type="file" id="fichier-photo" accept="image/jpeg,image/png,image/webp,image/gif"></div>
      <div data-resultat aria-live="polite">${resultat()}</div></section>`;

  zone.querySelector("[data-comparer]")?.addEventListener("click", async () => {
    if (verificationEnCours()) return annoncer("Attendez la fin de « Tout vérifier »", "erreur");
    enCours = true;
    etat = null;
    const la = () => document.querySelector("[data-photos]");
    const fini = api.photosComparer();
    await relire();
    try {
      const r = await fini;
      annoncer(r.copies.length ? `${pluriel(r.copies.length, "page reprend", "pages reprennent")} une de vos photos` : r.photos.length ? "Aucune copie dans les pages trouvées" : "Aucune photo à comparer");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    } finally {
      enCours = false;
    }
    if (la()) await relire();
  });
  zone.querySelector("[data-arret-photos]")?.addEventListener("click", (ev) => {
    (ev.currentTarget as HTMLButtonElement).disabled = true;
    void api.verificationArreter();
  });
  for (const b of $$<HTMLButtonElement>("[data-oublier]", zone))
    b.addEventListener("click", async () => {
      try {
        await api.photoRetirer(b.dataset.oublier!);
        await relire();
        annoncer("Photo oubliée");
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  for (const b of $$<HTMLButtonElement>("[data-demander-photo]", zone))
    b.addEventListener("click", () => {
      b.disabled = true;
      void demander(b.dataset.demanderPhoto!);
    });

  const r = $("[data-resultat]", zone);
  const brancher = () => {
    r.querySelector<HTMLButtonElement>("[data-nettoyer]")?.addEventListener("click", async (ev) => {
      try {
        const chemin = await occupe(ev.currentTarget as HTMLButtonElement, "Enregistrement…", () => api.photoNettoyer(fichier!.donnees, fichier!.nom));
        annoncer(`Copie nettoyée enregistrée : ${chemin}`);
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
    r.querySelector<HTMLButtonElement>("[data-suivre-photo]")?.addEventListener("click", async () => {
      try {
        await api.photoSuivre(fichier!.examen.empreinte);
        fichier = null;
        await relire();
        annoncer("Photo suivie par son empreinte. Lancez « Comparer ».");
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  };
  brancher();
  $<HTMLInputElement>("#fichier-photo", zone).addEventListener("change", async (ev) => {
    const f = (ev.currentTarget as HTMLInputElement).files?.[0];
    fichier = null;
    r.innerHTML = "";
    if (!f) return;
    try {
      if (/\.(heic|heif)$/i.test(f.name)) throw new Error("Reflet ne lit pas le format HEIC : exportez la photo en JPEG depuis votre téléphone.");
      if (f.size > TAILLE_MAX) throw new Error("Photo trop lourde : 25 Mo au plus.");
      r.innerHTML = `<p class="etat-chargement" role="status"><span class="rond" aria-hidden="true"></span>Lecture du fichier…</p>`;
      const donnees = await enBase64(f);
      fichier = { nom: f.name, donnees, examen: await api.photoExaminer(donnees) };
      r.innerHTML = resultat();
      brancher();
    } catch (e) {
      r.innerHTML = `<p class="rappel" role="alert">${I.aSurveiller}<span>${esc(erreur(e))}</span></p>`;
    }
  });
}
