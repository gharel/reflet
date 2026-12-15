// Rechercher (spec 005) : un champ qui reconnaît numéro, domaine, courriel ou nom de société.
import { api } from "../api";
import { chargement, teteEcran } from "../composants";
import { ilYa, numeroLisible } from "../format";
import { I } from "../icones";
import { aller } from "../navigation";
import type { Requete } from "../types";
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

export async function afficher(main: HTMLElement, param = "") {
  const init = await api.etatInitial();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Rechercher une entreprise ou un domaine", "Vérifiez qu’une société existe et qu’elle est active, et à qui appartient un site, avant de signer ou de payer.")}
    <form class="barre-recherche" id="form-rech" role="search">
      <label class="sr" for="saisie">Nom, numéro, site ou domaine</label>
      <input class="ui-input" id="saisie" value="${esc(param)}" placeholder="Nom de société, RIDET, SIREN, SIRET, site ou domaine" autocomplete="off" autofocus>
      <button class="ui-btn" type="submit">${I.recherche}Rechercher</button>
    </form>
    <p class="aide-saisie">Reflet reconnaît un RIDET (7 chiffres, ou 10 avec l’établissement), un SIREN (9), un SIRET (14), une adresse de site ou un nom de domaine. Sinon, il cherche le nom dans le RIDET et le répertoire national.</p>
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

  const lancer = async (saisie: string) => {
    const zone = $("#resultats", main);
    const r = await api.reconnaitre(saisie);
    const d = destination(r);
    if (d) {
      if (r.type === "courriel" || r.type === "en-tetes") sessionStorage.setItem("reflet:courriel", saisie);
      aller(d);
      return;
    }
    zone.innerHTML = chargement("Recherche dans le RIDET et le répertoire national…");
    try {
      const res = await api.entrepriseChercher(saisie);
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

  $("#form-rech", main).addEventListener("submit", (ev) => {
    ev.preventDefault();
    const v = $<HTMLInputElement>("#saisie", main).value.trim();
    if (v.length < 3) return annoncer("Tapez au moins 3 caractères", "erreur");
    history.replaceState(null, "", `#recherche/${encodeURIComponent(v)}`);
    void lancer(v);
  });
  main.querySelector("#effacer-hist")?.addEventListener("click", async () => {
    if (await confirmer("Effacer l’historique ?", "Les fiches gardées en mémoire s’effacent aussi.", "Effacer", true)) {
      await api.historiqueEffacer();
      await afficher(main);
    }
  });
  if (param) void lancer(param);
}
