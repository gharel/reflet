// Journal des requêtes (spec 008) : chaque requête sortie de Reflet, clés masquées.
import { api } from "../api";
import { teteEcran } from "../composants";
import { dateHeure, duree, nombre, resultatLisible } from "../format";
import { I } from "../icones";
import { $, confirmer, esc } from "../ui";

export async function afficher(main: HTMLElement) {
  const j = await api.journalLire();
  const sources = [...new Set(j.map((e) => e.source))].sort();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Journal des requêtes", "Toutes les requêtes que Reflet a envoyées, les plus récentes d’abord. Les 500 dernières sont gardées ; les clés n’y figurent jamais.", j.length ? `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="vider">${I.supprimer}Vider le journal</button>` : "")}
    ${
      j.length
        ? `<div class="ligne-actions"><label class="ui-label" for="filtre">Source</label><select class="ui-select" id="filtre" style="max-width:240px"><option value="">Toutes (${esc(nombre(j.length))})</option>${sources.map((s) => `<option>${esc(s)}</option>`).join("")}</select></div>
          <div class="defile"><table class="tableau"><thead><tr><th>Heure</th><th>Source</th><th>Adresse</th><th>Résultat</th><th class="nombre">Durée</th></tr></thead><tbody id="lignes"></tbody></table></div>`
        : `<p class="petit muet">Aucune requête pour l’instant.</p>`
    }</section>`;
  const rendre = (filtre: string) => {
    const corps = main.querySelector("#lignes");
    if (!corps) return;
    corps.innerHTML = [...j]
      .reverse()
      .filter((e) => !filtre || e.source === filtre)
      .map((e) => `<tr><td>${esc(dateHeure(e.heure))}</td><td>${esc(e.source)}</td><td class="mono">${esc(e.adresse)}</td><td>${esc(resultatLisible(e.resultat))}</td><td class="nombre">${esc(duree(e.duree_ms))}</td></tr>`)
      .join("");
  };
  rendre("");
  main.querySelector("#filtre")?.addEventListener("change", (ev) => rendre((ev.target as HTMLSelectElement).value));
  main.querySelector("#vider")?.addEventListener("click", async () => {
    if (await confirmer("Vider le journal ?", "Les requêtes notées seront effacées.", "Vider", true)) {
      await api.journalEffacer();
      await afficher(main);
    }
  });
  void $;
}
