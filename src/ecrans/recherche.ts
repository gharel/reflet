// Rechercher (spec 005) : un champ qui reconnaît numéro, domaine, courriel ou nom de société.
import { api } from "../api";
import { chargement, teteEcran } from "../composants";
import { ilYa, numeroLisible } from "../format";
import { I } from "../icones";
import { aller } from "../navigation";
import type { Requete, ResultatRecherche } from "../types";
import { $, annoncer, confirmer, erreur, esc } from "../ui";

/** Écran où mène une saisie reconnue ; `null` pour une recherche par nom. */
export function destination(r: Requete): string | null {
  switch (r.type) {
    case "ridet":
      return `entreprise/${r.valeur.entreprise}`;
    case "siren":
    case "siret":
      return `entreprise/${r.valeur}`;
    case "domaine":
      return `domaine/${r.valeur}`;
    case "courriel":
    case "en-tetes":
      return "courriel";
    default:
      return null;
  }
}

/** Dernière recherche par nom et sa liste, pour y revenir depuis une fiche. */
let derniere: { saisie: string; res: ResultatRecherche } | null = null;

/** Adresse du lien de retour des fiches. */
export const retourRecherche = () => (derniere ? `#recherche/${encodeURIComponent(derniere.saisie)}` : "#recherche");

/** Ce que la saisie a été reconnue, en clair. */
export function libelle(r: Requete): string {
  switch (r.type) {
    case "ridet":
      return `RIDET ${numeroLisible(r.valeur.entreprise)}${r.valeur.etablissement ? `, établissement ${r.valeur.etablissement}` : ""}, fiche de l’entreprise`;
    case "siren":
      return `SIREN ${numeroLisible(r.valeur)}, fiche de l’entreprise`;
    case "siret":
      return `SIRET ${numeroLisible(r.valeur)}, fiche de l’entreprise`;
    case "domaine":
      return `domaine ${r.valeur}, fiche du domaine et du site`;
    case "courriel":
      return "adresse de courriel, vérification de l’expéditeur";
    case "en-tetes":
      return "en-têtes d’un message, vérification de l’expéditeur";
    default:
      return "nom de société, recherche dans le RIDET et le répertoire national";
  }
}

export async function afficher(main: HTMLElement, param = "") {
  const init = await api.etatInitial();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Rechercher une entreprise ou un domaine", "Vérifiez qu’une société existe et qu’elle est active, et à qui appartient un site, avant de signer ou de payer.")}
    <form class="barre-recherche" id="form-rech" role="search">
      <label class="sr" for="saisie">Nom, numéro, site ou domaine</label>
      <input class="ui-input" id="saisie" value="${esc(param)}" placeholder="Nom de société, RIDET, SIREN, SIRET, site ou domaine" autocomplete="off" autofocus>
      <button class="ui-btn" type="submit">${I.recherche}Rechercher</button>
    </form>
    <p class="aide-saisie" id="reconnu" aria-live="polite"></p>
    <p class="aide-saisie" id="aide-recherche">Reflet reconnaît un RIDET (7 chiffres, ou 10 avec l’établissement), un SIREN (9), un SIRET (14), une adresse de site ou un nom de domaine. Sinon, il cherche le nom dans le RIDET et le répertoire national.</p>
    <div id="resultats"></div>
    <section class="section" aria-labelledby="t-hist">
      <div class="section__tete"><h2 id="t-hist">Historique</h2>
        ${init.historique.length ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="effacer-hist">${I.supprimer}Effacer l’historique</button>` : ""}</div>
      ${
        init.historique.length
          ? `<ul class="liste-liens">${init.historique
              .map(
                (h) =>
                  `<li><a href="#${h.genre === "domaine" ? "domaine" : "entreprise"}/${encodeURIComponent(h.cle)}">${h.genre === "domaine" ? I.web : I.batiment}<span>${esc(h.titre)}</span><span class="muet">${esc(h.genre === "domaine" ? "domaine" : numeroLisible(h.cle))} · ${esc(ilYa(h.le))}</span></a></li>`,
              )
              .join("")}</ul>`
          : `<p class="petit muet">Aucune recherche pour l’instant.</p>`
      }
    </section></section>`;

  const lancer = async (saisie: string, relire = false) => {
    const zone = $("#resultats", main);
    const r = await api.reconnaitre(saisie);
    const d = destination(r);
    if (d) {
      if (r.type === "courriel" || r.type === "en-tetes") sessionStorage.setItem("reflet:courriel", saisie);
      aller(d);
      return;
    }
    const gardee = !relire && derniere?.saisie === saisie ? derniere.res : null;
    if (!gardee) zone.innerHTML = chargement("Recherche dans le RIDET et le répertoire national…");
    try {
      const res = gardee ?? (await api.entrepriseChercher(saisie));
      // Une liste incomplète (source en panne) se redemande au retour.
      derniere = res.erreurs.length ? null : { saisie, res };
      zone.innerHTML = `<section class="section" aria-labelledby="t-res"><h2 id="t-res">${res.candidats.length ? `${res.candidats.length} résultat${res.candidats.length > 1 ? "s" : ""}` : "Aucun résultat"}</h2>
        ${res.erreurs.map((e) => `<p class="petit" role="alert">${esc(e)}</p>`).join("")}
        ${
          res.candidats.length
            ? `<div class="defile"><table class="tableau"><thead><tr><th>Entreprise</th><th>Numéro</th><th>Lieu</th><th>Activité</th></tr></thead><tbody>${res.candidats
                .map(
                  (c) =>
                    `<tr><td><a class="lien" href="#entreprise/${esc(c.numero)}">${esc(c.denomination)}</a>${c.actif ? "" : ` <span class="ui-badge ui-badge--destructive">Fermée</span>`}</td><td class="mono">${c.pays === "nc" ? "RIDET " : "SIREN "}${esc(numeroLisible(c.numero))}</td><td>${esc(c.lieu)}</td><td class="petit">${esc(c.activite)}</td></tr>`,
                )
                .join("")}</tbody></table></div>`
            : `<p class="petit muet">Essayez une partie du nom, sans forme juridique, ou le numéro RIDET ou SIREN.</p>`
        }</section>`;
    } catch (e) {
      zone.innerHTML = `<p role="alert">${esc(erreur(e))}</p>`;
    }
  };

  // Ce que Reflet a reconnu, pendant la frappe (calcul local, aucune requête).
  const champ = $<HTMLInputElement>("#saisie", main);
  let minuterie = 0;
  const montrer = async () => {
    // L'écran a pu changer pendant l'attente.
    if (!champ.isConnected) return;
    const v = champ.value.trim();
    const z = $("#reconnu", main);
    const aide = $("#aide-recherche", main);
    if (v.length < 3) {
      z.textContent = "";
      aide.hidden = false;
      return;
    }
    const r = await api.reconnaitre(v);
    z.textContent = `Reconnu\u00a0: ${libelle(r)}`;
    aide.hidden = true;
  };
  champ.addEventListener("input", () => {
    window.clearTimeout(minuterie);
    minuterie = window.setTimeout(() => void montrer(), 180);
  });
  champ.focus();
  if (param) void montrer();

  $("#form-rech", main).addEventListener("submit", (ev) => {
    ev.preventDefault();
    const v = $<HTMLInputElement>("#saisie", main).value.trim();
    if (v.length < 3) return annoncer("Tapez au moins 3 caractères", "erreur");
    history.replaceState(null, "", `#recherche/${encodeURIComponent(v)}`);
    void lancer(v, true);
  });
  main.querySelector("#effacer-hist")?.addEventListener("click", async () => {
    if (await confirmer("Effacer l’historique ?", "Les fiches gardées en mémoire s’effacent aussi.", "Effacer", true)) {
      await api.historiqueEffacer();
      derniere = null;
      await afficher(main);
    }
  });
  if (param) void lancer(param);
}
