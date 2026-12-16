// Rapports (spec 007) : bilan personnel et fiches, enregistrés dans Documents\Reflet.
import { api } from "../api";
import { construire } from "../carte";
import { teteEcran } from "../composants";
import { ilYa } from "../format";
import { I } from "../icones";
import { rapportMoi } from "../rapport";
import { $, annoncer, erreur, esc, occupe } from "../ui";

/** Enregistre un rapport puis l'ouvre dans le navigateur par défaut. */
export async function enregistrerRapport(nom: string, html: string) {
  try {
    const chemin = await api.rapportEnregistrer(nom, html);
    await api.ouvrirFichier(chemin);
    annoncer("Rapport enregistré dans Documents\\Reflet");
  } catch (e) {
    annoncer(erreur(e), "erreur");
  }
}

export async function afficher(main: HTMLElement) {
  const init = await api.etatInitial();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Rapports", "Une page à garder, à imprimer ou à enregistrer en PDF. Chaque rapport cite ses sources et la date de lecture. Les adresses de courriel y sont masquées.", `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="dossier">${I.dossier}Ouvrir le dossier des rapports</button>`)}
    <div class="grille grille--2">
      <section class="ui-card" aria-labelledby="t-bilan"><h2 id="t-bilan">Mon bilan</h2>
        <p class="petit">Vos fuites, vos réglages d’hygiène, les pages, registres et comptes trouvés, ce qui les relie, et vos demandes de retrait.</p>
        <p><button type="button" class="ui-btn" id="bilan">${I.rapport}Établir mon bilan</button></p></section>
      <section class="ui-card" aria-labelledby="t-fiches"><h2 id="t-fiches">Fiches d’entreprise et de domaine</h2>
        <p class="petit">Ouvrez une fiche puis choisissez « Enregistrer un rapport ».</p>
        ${
          init.historique.length
            ? `<ul class="liste-liens">${init.historique
                .slice(0, 8)
                .map((h) => `<li><a href="#${h.genre === "domaine" ? "domaine" : "entreprise"}/${encodeURIComponent(h.cle)}">${h.genre === "domaine" ? I.web : I.batiment}<span>${esc(h.titre)}</span><span class="muet">${esc(ilYa(h.le))}</span></a></li>`)
                .join("")}</ul>`
            : `<p class="petit muet">Aucune fiche consultée. <a class="lien" href="#recherche">Rechercher</a></p>`
        }</section>
    </div></section>`;
  $("#bilan", main).addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Préparation…", async () => {
      const [f, h, t, v, x] = await Promise.all([api.fuitesListe(), api.hygieneLire(), api.trouvaillesLire(), api.veilleLire(), api.expositionLire()]);
      const carte = construire({ lignes: x.lignes, pseudos: init.profil.pseudos, pages: v.bilan?.pages ?? [], comptes: v.comptes, registres: v.registres, fuites: f.fuites, demandes: t.trouvailles });
      await enregistrerRapport(`Bilan ${new Date().toISOString().slice(0, 10)}`, rapportMoi(init.profil.prenom, f, h, t.trouvailles, v, carte));
    }),
  );
  $("#dossier", main).addEventListener("click", () => api.montrerDossier().catch((e) => annoncer(erreur(e), "erreur")));
}
