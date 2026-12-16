// Accueil (specs 001 et 012) : la vérification en un clic, les deux volets, ce qui reste à faire, les dernières fiches.
import { api } from "../api";
import { teteEcran } from "../composants";
import { ilYa, pluriel } from "../format";
import { I } from "../icones";
import { aller } from "../navigation";
import { $, esc } from "../ui";
import { carteVerification } from "../verification";

export async function afficher(main: HTMLElement) {
  const [e, v] = await Promise.all([api.etatInitial(), api.veilleLire()]);
  const p = e.profil;
  const pct = e.hygiene_total ? Math.round((e.hygiene_faites / e.hygiene_total) * 100) : 0;
  const profilVide = !p.courriels.length && !p.nom && !p.pseudos.length;
  // Du plus simple à clore au plus long : la première tâche est celle que Reflet conseille.
  const aFaire: string[] = [];
  const tache = (ancre: string, icone: string, texte: string, n = 1, nouveau = 0) => {
    if (!n) return;
    const neuf = nouveau ? `<span class="ui-badge">${esc(pluriel(nouveau, "nouvelle", "nouvelles"))}</span>` : "";
    const conseil = aFaire.length ? "" : "<span>Commencez par là</span>";
    aFaire.push(`<li><a href="#${ancre}">${icone}<span>${esc(texte)}</span>${neuf}<span class="liste-liens__suite">${conseil}${I.chevron}</span></a></li>`);
  };
  const demande = "exposees/demandes";
  const reste = Math.max(e.hygiene_total - e.hygiene_faites, 0);
  if (profilVide) tache("profil", I.profil, "Remplir votre profil pour lancer les vérifications");
  tache(demande, I.enOrdre, pluriel(e.a_confirmer, "page retirée à confirmer", "pages retirées à confirmer"), e.a_confirmer);
  tache(demande, I.courriel, pluriel(e.a_demander, "courrier à envoyer", "courriers à envoyer"), e.a_demander);
  tache(demande, I.courriel, pluriel(e.a_relancer, "demande sans réponse depuis un mois", "demandes sans réponse depuis un mois"), e.a_relancer);
  tache("exposees", I.web, pluriel(e.pages_a_traiter, "page montre vos coordonnées, retrait à demander", "pages montrent vos coordonnées, retrait à demander"), e.pages_a_traiter, e.pages_nouvelles);
  tache("fuites", I.fuite, pluriel(e.fuites_a_traiter, "fuite de données à traiter", "fuites de données à traiter"), e.fuites_a_traiter);
  tache("hygiene", I.hygiene, pluriel(reste, "réglage d’hygiène numérique restant", "réglages d’hygiène numérique restants"), reste);
  main.innerHTML = `<section class="ecran">
    ${teteEcran(p.prenom ? `Bonjour ${p.prenom}` : "Accueil", "Ce que le web montre de vous, et de ceux à qui vous avez affaire.")}
    ${profilVide ? "" : carteVerification(v.derniere, v.questions, v.moteurs)}
    ${aFaire.length ? `<section class="ui-card" aria-labelledby="t-afaire"><h2 id="t-afaire">À faire</h2><ul class="liste-liens">${aFaire.join("")}</ul></section>` : `<p class="rappel">${I.enOrdre}<span>Rien n’attend un geste de votre part.</span></p>`}
    <div class="grille grille--2">
      <section class="ui-card volet" aria-labelledby="t-moi">
        <div class="volet__tete">${I.profil}<h2 id="t-moi">Moi</h2></div>
        <div class="volet__jauge"><p class="petit"><strong>Hygiène numérique</strong> : ${esc(pluriel(e.hygiene_faites, "réglage fait", "réglages faits"))} sur ${e.hygiene_total}</p>
          <div class="jauge" aria-hidden="true"><span style="width:${pct}%"></span></div></div>
        <p class="petit">${v.comptes_le ? `${esc(pluriel(e.comptes, "compte trouvé", "comptes trouvés"))} à vos pseudos.` : "Vos vieux comptes n’ont pas encore été cherchés."}</p>
        <div class="ligne-actions">
          <a class="ui-btn ui-btn--outline" href="#exposees">${I.web}Mes données exposées</a>
          <a class="ui-btn ui-btn--outline" href="#hygiene">${I.hygiene}Hygiène numérique</a>
        </div>
      </section>
      <section class="ui-card volet" aria-labelledby="t-ent">
        <div class="volet__tete">${I.batiment}<h2 id="t-ent">Entreprises et domaines</h2></div>
        <form class="barre-recherche" id="form-accueil" role="search">
          <label class="sr" for="saisie-accueil">Entreprise, numéro, site ou domaine</label>
          <input class="ui-input" id="saisie-accueil" placeholder="Société, RIDET ou site" autocomplete="off">
          <button class="ui-btn ui-btn--outline" type="submit">${I.recherche}Rechercher</button>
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
