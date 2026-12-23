// Fiche entreprise (spec 005).
import { api } from "../api";
import { chargement, constats, echec, lienExterne, source, teteEcran, valeurs } from "../composants";
import { dateLongue, numeroLisible } from "../format";
import { I } from "../icones";
import { aller, signalerChangement } from "../navigation";
import { rapportEntreprise } from "../rapport";
import type { FicheEntreprise } from "../types";
import { $, annoncer, erreur, esc, occupe } from "../ui";
import { enregistrerRapport } from "./rapports";
import { retourRecherche } from "./recherche";

export function rendreFiche(f: FicheEntreprise): string {
  const nc = f.pays === "nc";
  const enseignes = f.enseignes.slice(0, 6);
  return `${constats(f.constats)}
    <div class="grille grille--2">
      <section class="ui-card" aria-labelledby="t-id"><h2 id="t-id">Identité</h2>${valeurs([
        [nc ? "RIDET" : "SIREN", numeroLisible(f.numero)],
        ["Dénomination", f.denomination],
        ["Sigle", f.sigle],
        ["Enseignes", enseignes.length ? enseignes.join(", ") + (f.enseignes.length > 6 ? ` et ${f.enseignes.length - 6} autres` : "") : ""],
        ["Forme juridique", f.forme],
        ["Activité", f.activite],
        ["Créée le", f.date_creation ? dateLongue(f.date_creation) : ""],
        ["Fermée le", f.date_fermeture ? dateLongue(f.date_fermeture) : ""],
        [f.entrepreneur_individuel ? "Commune" : "Siège", f.lieu],
        ["Effectif", f.effectif],
      ])}</section>
      <section class="ui-card" aria-labelledby="t-dir"><h2 id="t-dir">Dirigeants</h2>${
        f.dirigeants.length
          ? `<table class="tableau"><tbody>${f.dirigeants.map((d) => `<tr><td>${esc(d.nom)}</td><td class="muet">${esc(d.qualite)}</td></tr>`).join("")}</tbody></table>
             <p class="tres-petit muet">Tels que le registre les publie. Reflet ne cherche pas ces personnes ailleurs.</p>`
          : `<p class="petit muet">${nc ? "Le RIDET en données ouvertes ne publie pas les dirigeants." : "Aucun dirigeant publié."}</p>`
      }</section>
    </div>
    ${
      f.etablissements.length
        ? `<section class="ui-card" aria-labelledby="t-etab"><h2 id="t-etab">Établissements${nc ? " actifs" : ""} (${f.etablissements.length})</h2>
          <div class="defile"><table class="tableau"><thead><tr><th>Numéro</th><th>Nom</th><th>Lieu</th></tr></thead><tbody>${f.etablissements
            .slice(0, 50)
            .map((e) => `<tr><td class="mono">${esc(e.numero)}${e.siege ? ` <span class="ui-badge ui-badge--secondary">Siège</span>` : ""}</td><td>${esc(e.libelle)}</td><td>${esc(e.lieu)}</td></tr>`)
            .join("")}</tbody></table></div></section>`
        : ""
    }
    ${
      nc
        ? ""
        : `<section class="ui-card" aria-labelledby="t-bodacc"><h2 id="t-bodacc">Annonces légales (BODACC)</h2>${
            f.annonces.length
              ? `<table class="tableau"><thead><tr><th>Date</th><th>Annonce</th><th><span class="sr">Lien</span></th></tr></thead><tbody>${f.annonces
                  .map((a) => `<tr><td>${esc(dateLongue(a.date))}</td><td>${esc(a.famille)}${a.nature ? ` : ${esc(a.nature)}` : ""}<br><span class="tres-petit muet">${esc(a.tribunal)}</span></td><td>${lienExterne(a.lien, "Voir")}</td></tr>`)
                  .join("")}</tbody></table>`
              : `<p class="petit muet">Aucune annonce publiée.</p>`
          }</section>`
    }
    <section class="section" aria-label="Sources">${f.sources
      .map((s) => (s.erreur ? `<p class="petit" role="alert">${esc(s.nom)} indisponible : ${esc(s.erreur)}</p>` : source(s.nom, s.lu_le, s.lien)))
      .join("")}</section>`;
}

export async function afficher(main: HTMLElement, param = "") {
  const saisie = decodeURIComponent(param);
  const charger = async (forcer: boolean) => {
    main.innerHTML = `<section class="ecran">${teteEcran("Fiche entreprise")}${chargement("Lecture des registres…")}</section>`;
    try {
      const f = await api.entrepriseFiche(saisie, forcer);
      signalerChangement();
      main.innerHTML = `<section class="ecran">
        <p><a class="lien" href="${esc(retourRecherche())}">${I.retour}Rechercher</a></p>
        ${teteEcran(
          f.denomination || `Numéro ${numeroLisible(f.numero)}`,
          `${f.pays === "nc" ? "RIDET" : "SIREN"} ${numeroLisible(f.numero)}${f.lieu ? ` · ${f.lieu}` : ""}`,
          `<button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="copier-numero">${I.copier}Copier le numéro</button>
           <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="relire">${I.relire}Relire les sources</button>
           <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" id="rapport">${I.rapport}Enregistrer un rapport</button>`,
        )}
        ${rendreFiche(f)}
        <section class="ui-card" aria-labelledby="t-site"><h2 id="t-site">Son site</h2>
          <p class="petit">Vous connaissez le site ou l’adresse de courriel de cette entreprise\u00a0? Vérifiez à qui appartient le domaine, et si ses mentions légales citent bien ce numéro.</p>
          <form class="barre-recherche" id="form-site" style="max-width:560px">
            <label class="sr" for="site-entreprise">Site ou domaine de l’entreprise</label>
            <input class="ui-input" id="site-entreprise" placeholder="exemple.nc" autocomplete="off">
            <button class="ui-btn ui-btn--outline" type="submit">Vérifier le domaine</button>
          </form></section></section>`;
      $("#form-site", main).addEventListener("submit", async (ev) => {
        ev.preventDefault();
        const v = $<HTMLInputElement>("#site-entreprise", main).value.trim();
        if (!v) return;
        const r = await api.reconnaitre(v.includes("@") ? v.split("@")[1] : v);
        if (r.type === "domaine") aller(`domaine/${r.valeur}`);
        else annoncer("Ce n’est pas un nom de domaine", "erreur");
      });
      $("#copier-numero", main).addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(f.numero);
          annoncer("Numéro copié");
        } catch {
          annoncer("Copie impossible", "erreur");
        }
      });
      $("#relire", main).addEventListener("click", () => void charger(true));
      $("#rapport", main).addEventListener("click", async (ev) =>
        occupe(ev.currentTarget as HTMLButtonElement, "Enregistrement…", () => enregistrerRapport(`Fiche ${f.denomination || f.numero}`, rapportEntreprise(f))),
      );
    } catch (e) {
      main.innerHTML = `<section class="ecran">${teteEcran("Fiche entreprise")}${echec("Fiche impossible à lire", erreur(e), "relire")}</section>`;
      main.querySelector("[data-relancer]")?.addEventListener("click", () => void charger(true));
      annoncer(erreur(e), "erreur");
    }
  };
  await charger(false);
}
