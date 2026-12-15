// Accueil (spec 001) : les deux volets, ce qui reste à faire, les dernières fiches.
import { api } from "../api";
import { teteEcran } from "../composants";
import { ilYa, nombre } from "../format";
import { I } from "../icones";
import { aller } from "../navigation";
import { $, esc } from "../ui";

export async function afficher(main: HTMLElement) {
  const e = await api.etatInitial();
  const p = e.profil;
  const pct = e.hygiene_total ? Math.round((e.hygiene_faites / e.hygiene_total) * 100) : 0;
  const profilVide = !p.courriels.length && !p.nom && !p.pseudos.length;
  const aFaire: string[] = [];
  if (profilVide) aFaire.push(`<li><a href="#profil">${I.profil}Remplir votre profil pour lancer les vérifications</a></li>`);
  if (e.fuites_a_traiter) aFaire.push(`<li><a href="#fuites">${I.fuite}${esc(nombre(e.fuites_a_traiter))} fuite${e.fuites_a_traiter > 1 ? "s" : ""} de données à traiter</a></li>`);
  if (e.hygiene_total && e.hygiene_faites < e.hygiene_total)
    aFaire.push(`<li><a href="#hygiene">${I.hygiene}${esc(nombre(e.hygiene_total - e.hygiene_faites))} réglages d’hygiène numérique restants</a></li>`);
  main.innerHTML = `<section class="ecran">
    ${teteEcran(p.prenom ? `Bonjour ${p.prenom}` : "Accueil", "Ce que le web montre de vous, et de ceux à qui vous avez affaire.")}
    ${aFaire.length ? `<section class="ui-card" aria-labelledby="t-afaire"><h2 id="t-afaire">À faire</h2><ul class="liste-liens">${aFaire.join("")}</ul></section>` : ""}
    <div class="grille grille--2">
      <section class="ui-card volet" aria-labelledby="t-moi">
        <div class="volet__tete">${I.profil}<h2 id="t-moi">Moi</h2></div>
        <div class="chiffres">
          <div class="chiffre-bloc"><strong>${esc(nombre(e.fuites_a_traiter))}</strong><span>fuites à traiter</span></div>
          <div class="chiffre-bloc"><strong>${pct} %</strong><span>du parcours d’hygiène fait</span></div>
        </div>
        <div class="jauge" role="img" aria-label="Parcours d’hygiène : ${e.hygiene_faites} sur ${e.hygiene_total}"><span style="width:${pct}%"></span></div>
        <p class="petit muet">${e.derniere_verification ? `Fuites vérifiées ${esc(ilYa(e.derniere_verification))}.` : "Fuites jamais vérifiées."}</p>
        <div class="ligne-actions">
          <a class="ui-btn" href="#fuites">${I.fuite}Vérifier mes fuites</a>
          <a class="ui-btn ui-btn--outline" href="#hygiene">Hygiène numérique</a>
        </div>
      </section>
      <section class="ui-card volet" aria-labelledby="t-ent">
        <div class="volet__tete">${I.batiment}<h2 id="t-ent">Entreprises et domaines</h2></div>
        <form class="barre-recherche" id="form-accueil" role="search">
          <label class="sr" for="saisie-accueil">Entreprise, numéro, site ou domaine</label>
          <input class="ui-input" id="saisie-accueil" placeholder="Nom, RIDET, SIREN, site ou domaine" autocomplete="off">
          <button class="ui-btn" type="submit">${I.recherche}Rechercher</button>
        </form>
        <p class="aide-saisie">Exemples\u00a0: 0132720, 552100554, opt.nc. Raccourci\u00a0: Ctrl+K, depuis n’importe quel écran.</p>
        ${
          e.historique.length
            ? `<h3 class="petit muet">Dernières fiches</h3><ul class="liste-liens">${e.historique
                .slice(0, 5)
                .map(
                  (h) =>
                    `<li><a href="#${h.genre === "domaine" ? "domaine" : "entreprise"}/${encodeURIComponent(h.cle)}">${h.genre === "domaine" ? I.web : I.batiment}<span>${esc(h.titre)}</span><span class="muet">${esc(ilYa(h.le))}</span></a></li>`,
                )
                .join("")}</ul>`
            : `<p class="petit muet">Aucune fiche consultée.</p>`
        }
        <div class="ligne-actions"><a class="ui-btn ui-btn--outline" href="#courriel">${I.courriel}Vérifier un courriel</a></div>
      </section>
    </div></section>`;
  $("#form-accueil", main).addEventListener("submit", (ev) => {
    ev.preventDefault();
    const v = $<HTMLInputElement>("#saisie-accueil", main).value.trim();
    if (v) aller(`recherche/${encodeURIComponent(v)}`);
  });
}
