// Réglages (specs 008 et 019), du plus utile au plus rare.
import { api } from "../api";
import { brancherSommaire, lienExterne, sommaire, teteEcran } from "../composants";
import { octets } from "../format";
import { I } from "../icones";
import { signalerChangement } from "../navigation";
import { ouvrirNotes } from "../notes";
import { NOTES } from "../notes-version";
import { $, $$, annoncer, confirmer, erreur, esc, occupe } from "../ui";

export async function afficher(main: HTMLElement) {
  const r = await api.reglagesLire();
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Réglages")}
    ${sommaire("Parties des réglages", [["t-hebdo", "Vérification automatique"], ["t-nav", "Navigateur"], ["t-firecrawl", "Clé Firecrawl"], ["t-donnees", "Vos données"], ["t-version", "Version"], ["t-effacer", "Tout effacer"]])}
    <section class="ui-card" aria-labelledby="t-hebdo"><h2 id="t-hebdo">Vérification automatique</h2>
      <label class="case"><input type="checkbox" id="hebdo" ${r.veille_hebdo ? "checked" : ""}>Tout vérifier chaque semaine, même Reflet fermé</label>
      <p class="petit muet">Le lundi à midi, ou dès que l’ordinateur s’allume. Windows vous prévient seulement s’il y a du nouveau. Votre nom, votre commune, vos numéros, vos adresses de courriel et vos pseudos partent alors chaque semaine vers les mêmes services que « Tout vérifier ». C’est une tâche planifiée de votre compte, sans droits particuliers ; décocher la retire.</p></section>
    <section class="ui-card" aria-labelledby="t-nav"><h2 id="t-nav">Recherches dans mon navigateur</h2>
      <p class="petit">Une petite extension fait les recherches de Reflet dans votre navigateur, une toutes les 20 à 40 secondes par moteur. Reflet lit ensuite les pages et les PDF trouvés.</p>
      <div class="ui-alert" role="note">${I.aSurveiller}<div><p class="ui-alert__title">À savoir avant d’activer</p><p class="ui-alert__description">Google et d’autres moteurs interdisent les recherches automatiques dans leurs conditions. Ils peuvent demander un contrôle ou limiter votre connexion pour un temps. L’extension s’arrête alors et vous prévient ; elle ne contourne rien.</p></div></div>
      <form class="formulaire" id="form-nav">
        <fieldset class="moteurs"><legend class="ui-label">Moteurs à utiliser</legend>${r.moteurs_proposes
          .map(([m, n]) => `<label class="case"><input type="checkbox" name="moteur" value="${esc(m)}" ${r.moteurs.includes(m) ? "checked" : ""}>${esc(n)}</label>`)
          .join("")}</fieldset>
        <div class="ligne-actions"><button class="ui-btn ${r.moteurs.length ? "ui-btn--outline" : ""}" type="submit">${r.moteurs.length ? "Enregistrer" : "Activer"}</button>
          ${r.moteurs.length ? `<button type="button" class="ui-btn ui-btn--ghost" id="nav-retirer">${I.supprimer}Désactiver</button>` : ""}</div>
      </form>
      ${
        r.moteurs.length
          ? `<h3 class="moteurs__installer">Installer l’extension, une seule fois</h3>
      <ol class="liste petit">
        <li>Ouvrez la page des extensions : <span class="mono">chrome://extensions</span> dans Chrome, <span class="mono">brave://extensions</span> dans Brave, <span class="mono">edge://extensions</span> dans Edge.</li>
        <li>Activez « Mode développeur ».</li>
        <li>Cliquez sur « Charger l’extension non empaquetée » (Edge : « Charger l’élément décompressé »), puis collez le chemin du dossier : <span class="mono page__adresse">${esc(r.dossier_extension)}</span></li>
        <li>Revenez ici et testez la liaison.</li>
      </ol>
      <div class="ligne-actions"><button type="button" class="ui-btn ui-btn--outline" id="nav-copier">${I.copier}Copier le chemin</button>
        <button type="button" class="ui-btn ui-btn--outline" id="nav-tester">Tester la liaison</button>
        <button type="button" class="ui-btn ui-btn--ghost" id="nav-dossier">Ouvrir le dossier</button></div>
      <p class="petit" id="nav-etat" role="status"></p>`
          : ""
      }</section>
    <section class="ui-card" aria-labelledby="t-firecrawl"><h2 id="t-firecrawl">Clé Firecrawl, facultative</h2>
      <p class="petit">La recherche marche sans clé, dans une limite par jour. Si vous l’atteignez, une clé gratuite la prolonge : un compte Firecrawl, sans carte bancaire, donne 1 000 crédits par mois, et permet 30 résultats par recherche au lieu de 10. Une vérification en prend 6 par recherche. Offre lue le 16 décembre 2026.</p>
      <p class="petit">${r.a_cle_firecrawl ? `<span class="ui-badge ui-badge--success">Clé enregistrée</span>` : `<span class="ui-badge ui-badge--outline">Aucune clé, rien à faire</span>`}</p>
      <form class="barre-recherche" id="form-cle">
        <label class="sr" for="cle">Clé d’API Firecrawl</label>
        <input class="ui-input" type="password" id="cle" autocomplete="off" placeholder="${r.a_cle_firecrawl ? "Remplacer la clé" : "Coller la clé"}">
        <button class="ui-btn ui-btn--outline" type="submit">${I.cle}Enregistrer</button>
      </form>
      <div class="ligne-actions">
        <button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-lien="https://www.firecrawl.dev/app/api-keys">Obtenir une clé</button>
        ${r.a_cle_firecrawl ? `<button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="tester">Tester la clé</button><button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" id="retirer-cle">Retirer la clé</button>` : ""}
      </div></section>
    <section class="ui-card" aria-labelledby="t-donnees"><h2 id="t-donnees">Vos données</h2>
      <p class="petit">Chiffrées sur cet ordinateur (${esc(octets(r.taille))}), dans <span class="mono">${esc(r.dossier)}</span>. La clé de chiffrement est rangée dans le Gestionnaire d’identification de Windows.</p>
      <details class="replie"><summary>Exporter vos données</summary><form class="formulaire" id="form-export">
        <div class="ui-field"><label class="ui-label" for="mdp-export">Mot de passe de l’export</label>
          <input class="ui-input" type="password" id="mdp-export" autocomplete="new-password" minlength="8" required>
          <p class="ui-field__description">8 caractères au moins. Sans lui, le fichier exporté est illisible : Reflet ne peut pas le retrouver.</p></div>
        <div class="ligne-actions"><button class="ui-btn ui-btn--outline" type="submit">${I.exporter}Exporter</button></div>
      </form></details>
      <details class="replie"><summary>Importer un export</summary><form class="formulaire" id="form-import">
        <div class="ui-field"><label class="ui-label" for="fichier-import">Fichier à importer</label><input class="ui-input" type="file" id="fichier-import" accept=".json" required></div>
        <div class="ui-field"><label class="ui-label" for="mdp-import">Mot de passe du fichier</label><input class="ui-input" type="password" id="mdp-import" autocomplete="off" required></div>
        <label class="case"><input type="checkbox" id="fusion" checked>Ajouter aux données actuelles plutôt que les remplacer</label>
        <div class="ligne-actions"><button class="ui-btn ui-btn--outline" type="submit">${I.importer}Importer</button></div>
      </form></details></section>
    <section class="ui-card" aria-labelledby="t-memoire"><h2 id="t-memoire">Résultats gardés</h2>
      <p class="petit">Reflet garde, chiffrés ici, les pages et les comptes trouvés, et ceux que vous avez écartés : c’est ainsi qu’il reconnaît les nouveautés. Il ne garde jamais le texte complet des pages.</p>
      <p><button type="button" class="ui-btn ui-btn--outline" id="oublier">${I.supprimer}Oublier ces résultats</button></p></section>
    <section class="ui-card" aria-labelledby="t-cons"><h2 id="t-cons">Fiches gardées en mémoire</h2>
      <form class="barre-recherche" id="form-cons" style="max-width:420px">
        <label class="sr" for="jours">Durée en jours</label>
        <input class="ui-input" type="number" id="jours" min="1" max="90" value="${r.conservation_jours}" style="max-width:120px">
        <span class="petit" style="align-self:center">jours</span>
        <button class="ui-btn ui-btn--outline" type="submit">Enregistrer</button>
      </form>
      <p class="petit muet">Pendant ce délai, une fiche rouverte s’affiche sans interroger à nouveau les sources. « Relire les sources » force la lecture.</p></section>
    <section class="ui-card" aria-labelledby="t-version"><h2 id="t-version">Version de Reflet</h2>
      <p class="petit">Vous utilisez Reflet ${esc(__VERSION__)}. Reflet ne cherche jamais de mise à jour tout seul : ce bouton interroge GitHub, sans envoyer de données de votre profil.</p>
      <div class="ligne-actions"><button type="button" class="ui-btn ui-btn--outline" id="version-chercher">${I.relire}Chercher une nouvelle version</button>
        <button type="button" class="ui-btn ui-btn--outline" id="notes">Notes de version</button>
        <button type="button" class="ui-btn ui-btn--ghost" data-lien="https://github.com/gharel/reflet/releases">Voir les versions</button></div>
      <p class="petit" id="version-etat" role="status"></p></section>
    <section class="ui-card" aria-labelledby="t-hotes"><h2 id="t-hotes">Sources autorisées</h2>
      <p class="petit">Reflet refuse toute requête vers un autre hôte, sauf le site que vous analysez vous-même et ceux des pages trouvées.</p>
      <details><summary class="petit">${r.hotes.length} hôtes</summary><p class="petit mono">${r.hotes.map(esc).join(", ")}</p></details></section>
    <section class="ui-card" aria-labelledby="t-effacer"><h2 id="t-effacer">Tout effacer</h2>
      <p class="petit">Efface le profil, les fuites, le parcours, les trouvailles, l’historique, le journal et votre clé d’API. Les rapports enregistrés dans Documents restent.</p>
      <p><button type="button" class="ui-btn ui-btn--destructive" id="effacer">${I.supprimer}Tout effacer</button></p></section>
  </section>`;

  brancherSommaire(main.querySelector<HTMLElement>(".ecran")!);
  $("#notes", main).addEventListener("click", () => ouvrirNotes("Reflet", NOTES));
  $("#version-chercher", main).addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Recherche…", async () => {
      const etat = $("#version-etat", main);
      try {
        const n = await api.versionChercher();
        etat.innerHTML = n.plus_recente
          ? `<strong>Reflet ${esc(n.version)} est disponible.</strong> ${lienExterne("https://github.com/gharel/reflet/releases/latest", "Télécharger cette version")}`
          : "Vous avez la dernière version publiée.";
      } catch (e) {
        etat.textContent = erreur(e);
      }
    }),
  );
  $<HTMLInputElement>("#hebdo", main).addEventListener("change", async (ev) => {
    const c = ev.currentTarget as HTMLInputElement;
    const voulu = c.checked;
    c.disabled = true;
    try {
      await api.veilleHebdoRegler(voulu);
      annoncer(voulu ? "Vérification hebdomadaire activée" : "Vérification hebdomadaire désactivée");
    } catch (e) {
      c.checked = !voulu;
      annoncer(erreur(e), "erreur");
    }
    c.disabled = false;
  });
  const reglerMoteurs = async (moteurs: string[], dit: string) => {
    try {
      await api.navigateurRegler(moteurs);
      annoncer(dit);
      await afficher(main);
      main.querySelector("#t-nav")?.scrollIntoView({ block: "start" });
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  };
  $("#form-nav", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const choix = $$<HTMLInputElement>('#form-nav [name="moteur"]:checked', main).map((c) => c.value);
    if (!choix.length && !r.moteurs.length) return annoncer("Choisissez au moins un moteur", "erreur");
    await reglerMoteurs(choix, choix.length ? "Moteurs enregistrés" : "Recherches dans le navigateur désactivées");
  });
  main.querySelector("#nav-retirer")?.addEventListener("click", async () => {
    if (await confirmer("Désactiver l’extension ?", "Reflet retire sa liaison avec le navigateur et le dossier de l’extension. Vous pourrez ensuite la supprimer de la page des extensions.", "Désactiver", true))
      await reglerMoteurs([], "Recherches dans le navigateur désactivées");
  });
  main.querySelector("#nav-copier")?.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(r.dossier_extension);
      annoncer("Chemin copié");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  main.querySelector("#nav-dossier")?.addEventListener("click", () => void api.navigateurDossier().catch((e) => annoncer(erreur(e), "erreur")));
  main.querySelector("#nav-tester")?.addEventListener("click", (ev) =>
    occupe(ev.currentTarget as HTMLButtonElement, "Test…", async () => {
      const etat = $("#nav-etat", main);
      try {
        etat.textContent = (await api.navigateurTester())
          ? "L’extension répond. « Tout vérifier » s’en servira."
          : "Pas de réponse. Vérifiez que le navigateur est ouvert et l’extension activée, attendez une minute, puis recommencez.";
      } catch (e) {
        etat.textContent = erreur(e);
      }
    }),
  );
  $("#oublier", main).addEventListener("click", async () => {
    if (!(await confirmer("Oublier les résultats ?", "La prochaine vérification repartira de zéro, sans nouveautés signalées. Vos demandes et vos fuites restent.", "Oublier", true))) return;
    try {
      await api.veilleOublier();
      signalerChangement();
      annoncer("Résultats oubliés");
    } catch (e) {
      annoncer(erreur(e), "erreur");
    }
  });
  $("#form-cle", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const c = $<HTMLInputElement>("#cle", main);
    if (!c.value.trim()) return;
    try {
      await api.cleFirecrawlEnregistrer(c.value.trim());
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
        annoncer(await api.cleFirecrawlTester());
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    }),
  );
  main.querySelector("#retirer-cle")?.addEventListener("click", async () => {
    if (await confirmer("Retirer la clé ?", "Elle sera effacée du Gestionnaire d’identification de Windows.", "Retirer", true)) {
      await api.cleFirecrawlEnregistrer("");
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
