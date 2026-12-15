// Vérifier un courriel (spec 006) : une adresse ou les en-têtes d'un message reçu.
import { api } from "../api";
import { aRelire, constats, teteEcran, valeurs } from "../composants";
import { I } from "../icones";
import { $, annoncer, erreur, esc, occupe } from "../ui";

const ETATS: Record<string, string> = { pass: "Réussi", fail: "Échoué", softfail: "Échec léger", none: "Absent", neutral: "Neutre", "": "Non indiqué" };

export async function afficher(main: HTMLElement) {
  const reprise = sessionStorage.getItem("reflet:courriel") ?? "";
  sessionStorage.removeItem("reflet:courriel");
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Vérifier un courriel", "Un message vous demande de payer, de changer un RIB ou de cliquer ? Collez l’adresse de l’expéditeur, ou mieux, les en-têtes complets du message.")}
    <form class="formulaire" id="form-courriel">
      <div class="ui-field"><label class="ui-label" for="saisie-courriel">Adresse ou en-têtes du message</label>
        <textarea class="ui-textarea" id="saisie-courriel" rows="8" placeholder="facturation@exemple.nc, ou les en-têtes complets">${esc(reprise)}</textarea>
        <p class="ui-field__description">Reflet lit les en-têtes sur cet ordinateur et n’interroge que le DNS du domaine de l’expéditeur.</p></div>
      <details class="replie"><summary>Où trouver les en-têtes d’un message</summary>
        <ul class="liste petit">
          <li><strong>Outlook (Windows)</strong>\u00a0: ouvrez le message, Fichier, Propriétés, puis copiez le cadre «\u00a0En-têtes Internet\u00a0».</li>
          <li><strong>Outlook sur le web</strong>\u00a0: les trois points du message, Afficher, Afficher les détails du message.</li>
          <li><strong>Gmail</strong>\u00a0: les trois points du message, Afficher l’original, puis Copier dans le presse-papiers.</li>
          <li><strong>Thunderbird</strong>\u00a0: Affichage, Source du message (Ctrl+U).</li>
          <li><strong>Sur téléphone</strong>\u00a0: rarement possible\u00a0; transférez le message en pièce jointe vers votre ordinateur.</li>
        </ul>${aRelire()}</details>
      <div class="ligne-actions"><button class="ui-btn" type="submit">${I.courriel}Analyser</button></div>
    </form>
    <div id="resultat-courriel" aria-live="polite"></div></section>`;
  const form = $<HTMLFormElement>("#form-courriel", main);
  const lancer = async () => {
    const saisie = $<HTMLTextAreaElement>("#saisie-courriel", form).value.trim();
    if (!saisie) return;
    await occupe($<HTMLButtonElement>('button[type="submit"]', form), "Analyse…", async () => {
      try {
        const a = await api.courrielAnalyser(saisie);
        $("#resultat-courriel", main).innerHTML = `<section class="ui-card"><h2>Résultat</h2>${constats(a.constats)}${valeurs([
          ["Expéditeur", a.expediteur],
          ["Domaine", a.domaine ? `<a class="lien" href="#domaine/${esc(a.domaine)}">${esc(a.domaine)}</a>` : "", true],
          ["Répondre à", a.repondre_a],
          ["Adresse de retour", a.chemin_retour],
          ["SPF", a.spf || a.dkim || a.dmarc ? ETATS[a.spf] ?? a.spf : ""],
          ["DKIM", a.spf || a.dkim || a.dmarc ? ETATS[a.dkim] ?? a.dkim : ""],
          ["DMARC", a.spf || a.dkim || a.dmarc ? ETATS[a.dmarc] ?? a.dmarc : ""],
          ["Serveurs traversés", a.relais ? String(a.relais) : ""],
        ])}${a.domaine ? `<p><a class="ui-btn ui-btn--outline ui-btn--sm" href="#domaine/${esc(a.domaine)}">Voir la fiche du domaine ${esc(a.domaine)}</a></p>` : ""}</section>`;
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  };
  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    void lancer();
  });
  if (reprise) void lancer();
}
