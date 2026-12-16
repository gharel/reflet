// Réglages (spec 008) : clé Have I Been Pwned, conservation, export et import, tout effacer.
import { api } from "../api";
import { teteEcran } from "../composants";
import { octets } from "../format";
import { I } from "../icones";
import { signalerChangement } from "../navigation";
import { $, annoncer, confirmer, erreur, esc, occupe } from "../ui";

export async function afficher(main: HTMLElement) {
  const r = await api.reglagesLire();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Réglages")}
    <section class="ui-card" aria-labelledby="t-brave"><h2 id="t-brave">Clé Brave Search</h2>
      <p class="petit">Permet la recherche automatique. La clé s’obtient sur le site de Brave (offre « Search »), qui demande une carte bancaire : 5 dollars de crédit sont offerts chaque mois, soit environ 1 000 recherches, puis 5 dollars les 1 000. Une recherche complète en compte 40 au plus. Tarifs lus le 16 décembre 2026.</p>
      <p class="petit">${r.a_cle_brave ? `<span class="ui-badge ui-badge--success">Clé enregistrée</span>` : `<span class="ui-badge ui-badge--outline">Aucune clé</span>`}</p>
      <form class="barre-recherche" id="form-cle-brave">
        <label class="sr" for="cle-brave">Clé Brave Search</label>
        <input class="ui-input" type="password" id="cle-brave" autocomplete="off" placeholder="${r.a_cle_brave ? "Remplacer la clé" : "Coller la clé"}">
        <button class="ui-btn ui-btn--outline" type="submit">${I.cle}Enregistrer</button>
      </form>
      <div class="ligne-actions">
        <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-lien="https://api-dashboard.search.brave.com/">Obtenir une clé</button>
        ${r.a_cle_brave ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="tester-brave">Tester la clé</button><button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="retirer-brave">Retirer la clé</button>` : ""}
      </div></section>
    <section class="ui-card" aria-labelledby="t-hibp"><h2 id="t-hibp">Clé Have I Been Pwned</h2>
      <p class="petit">Permet de vérifier vos adresses depuis Reflet. La clé s’obtient par un abonnement payant sur haveibeenpwned.com et se range dans le Gestionnaire d’identification de Windows, jamais dans un fichier.</p>
      <p class="petit">${r.a_cle_hibp ? `<span class="ui-badge ui-badge--success">Clé enregistrée</span>` : `<span class="ui-badge ui-badge--outline">Aucune clé</span>`}</p>
      <form class="barre-recherche" id="form-cle">
        <label class="sr" for="cle">Clé d’API</label>
        <input class="ui-input" type="password" id="cle" autocomplete="off" placeholder="${r.a_cle_hibp ? "Remplacer la clé" : "Coller la clé"}">
        <button class="ui-btn ui-btn--outline" type="submit">${I.cle}Enregistrer</button>
      </form>
      <div class="ligne-actions">
        <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-lien="https://haveibeenpwned.com/API/Key">Obtenir une clé</button>
        ${r.a_cle_hibp ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="tester">Tester la clé</button><button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="retirer-cle">Retirer la clé</button>` : ""}
      </div></section>
    <section class="ui-card" aria-labelledby="t-cons"><h2 id="t-cons">Fiches gardées en mémoire</h2>
      <form class="barre-recherche" id="form-cons" style="max-width:420px">
        <label class="sr" for="jours">Durée en jours</label>
        <input class="ui-input" type="number" id="jours" min="1" max="90" value="${r.conservation_jours}" style="max-width:120px">
        <span class="petit" style="align-self:center">jours</span>
        <button class="ui-btn ui-btn--outline" type="submit">Enregistrer</button>
      </form>
      <p class="petit muet">Pendant ce délai, une fiche rouverte s’affiche sans interroger à nouveau les sources. « Relire les sources » force la lecture.</p></section>
    <section class="ui-card" aria-labelledby="t-donnees"><h2 id="t-donnees">Vos données</h2>
      <p class="petit">Chiffrées sur cet ordinateur (${esc(octets(r.taille))}), dans <span class="mono">${esc(r.dossier)}</span>. La clé de chiffrement est rangée dans le Gestionnaire d’identification de Windows.</p>
      <form class="formulaire" id="form-export">
        <div class="ui-field"><label class="ui-label" for="mdp-export">Mot de passe de l’export</label>
          <input class="ui-input" type="password" id="mdp-export" autocomplete="new-password" minlength="8" required>
          <p class="ui-field__description">8 caractères au moins. Sans lui, le fichier exporté est illisible : Reflet ne peut pas le retrouver.</p></div>
        <div class="ligne-actions"><button class="ui-btn ui-btn--outline" type="submit">${I.exporter}Exporter</button></div>
      </form>
      <form class="formulaire" id="form-import">
        <div class="ui-field"><label class="ui-label" for="fichier-import">Fichier à importer</label><input class="ui-input" type="file" id="fichier-import" accept=".json" required></div>
        <div class="ui-field"><label class="ui-label" for="mdp-import">Mot de passe du fichier</label><input class="ui-input" type="password" id="mdp-import" autocomplete="off" required></div>
        <label class="case"><input type="checkbox" id="fusion" checked>Ajouter aux données actuelles plutôt que les remplacer</label>
        <div class="ligne-actions"><button class="ui-btn ui-btn--outline" type="submit">${I.importer}Importer</button></div>
      </form></section>
    <section class="ui-card" aria-labelledby="t-hotes"><h2 id="t-hotes">Sources autorisées</h2>
      <p class="petit">Reflet refuse toute requête vers un autre hôte, sauf le site que vous analysez vous-même et les pages trouvées par la recherche automatique.</p>
      <details><summary class="petit">${r.hotes.length} hôtes</summary><p class="petit mono">${r.hotes.map(esc).join(", ")}</p></details></section>
    <section class="ui-card" aria-labelledby="t-effacer"><h2 id="t-effacer">Tout effacer</h2>
      <p class="petit">Efface le profil, les fuites, le parcours, les trouvailles, l’historique, le journal et vos clés d’API. Les rapports enregistrés dans Documents restent.</p>
      <p><button type="button" class="ui-btn ui-btn--destructive" id="effacer">${I.supprimer}Tout effacer</button></p></section>
  </section>`;

  $("#form-cle-brave", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const c = $<HTMLInputElement>("#cle-brave", main);
    if (!c.value.trim()) return;
    try {
      await api.cleBraveEnregistrer(c.value.trim());
      c.value = "";
      annoncer("Clé enregistrée");
      await afficher(main);
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  main.querySelector("#tester-brave")?.addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Test…", async () => {
      try {
        annoncer(await api.cleBraveTester());
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    }),
  );
  main.querySelector("#retirer-brave")?.addEventListener("click", async () => {
    if (await confirmer("Retirer la clé ?", "Elle sera effacée du Gestionnaire d’identification de Windows.", "Retirer", true)) {
      await api.cleBraveEnregistrer("");
      await afficher(main);
    }
  });
  $("#form-cle", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const c = $<HTMLInputElement>("#cle", main);
    if (!c.value.trim()) return;
    try {
      await api.cleHibpEnregistrer(c.value.trim());
      c.value = "";
      annoncer("Clé enregistrée");
      await afficher(main);
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  main.querySelector("#tester")?.addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Test…", async () => {
      try {
        annoncer(await api.cleHibpTester());
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    }),
  );
  main.querySelector("#retirer-cle")?.addEventListener("click", async () => {
    if (await confirmer("Retirer la clé ?", "Elle sera effacée du Gestionnaire d’identification de Windows.", "Retirer", true)) {
      await api.cleHibpEnregistrer("");
      await afficher(main);
    }
  });
  $("#form-cons", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    try {
      await api.reglagesConservation(Number($<HTMLInputElement>("#jours", main).value));
      annoncer("Durée enregistrée");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  $("#form-export", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const m = $<HTMLInputElement>("#mdp-export", main);
    await occupe($<HTMLButtonElement>("#form-export button", main), "Export…", async () => {
      try {
        const chemin = await api.donneesExporter(m.value);
        m.value = "";
        annoncer(`Exporté : ${chemin}`);
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  });
  $("#form-import", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const f = $<HTMLInputElement>("#fichier-import", main).files?.[0];
    const m = $<HTMLInputElement>("#mdp-import", main);
    const fusion = $<HTMLInputElement>("#fusion", main).checked;
    if (!f) return;
    if (!fusion && !(await confirmer("Remplacer vos données ?", "Les données actuelles seront remplacées par celles du fichier.", "Remplacer", true))) return;
    try {
      await api.donneesImporter(await f.text(), m.value, fusion);
      m.value = "";
      annoncer("Données importées");
      signalerChangement();
      await afficher(main);
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  $("#effacer", main).addEventListener("click", async () => {
    if (await confirmer("Tout effacer ?", "Vos données Reflet seront effacées de cet ordinateur. Cette action est définitive.", "Tout effacer", true)) {
      try {
        await api.toutEffacer();
        location.hash = "";
        location.reload();
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    }
  });
}
