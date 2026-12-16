// Fuites de données (spec 002) : adresses du profil vérifiées auprès de Have I Been Pwned,
// mot de passe vérifié par k-anonymat.
import { api } from "../api";
import { chargement, lienExterne, teteEcran } from "../composants";
import { dateLongue, ilYa, nombre, pluriel } from "../format";
import { I } from "../icones";
import { signalerChangement } from "../navigation";
import type { Fuite } from "../types";
import { $, $$, annoncer, erreur, esc, occupe } from "../ui";

function carteFuite(f: Fuite): string {
  const traitee = f.etat === "traitee";
  const mdp = f.donnees.includes("Mots de passe");
  return `<li class="ui-card" data-fuite="${esc(f.nom)}" data-courriel="${esc(f.courriel)}">
    <div class="section__tete"><h3 class="ui-card__title">${esc(f.titre || f.nom)}</h3>
      <span class="ui-badge ${traitee ? "ui-badge--success" : mdp ? "ui-badge--destructive" : "ui-badge--warning"}">${traitee ? "Traitée" : mdp ? "Mot de passe exposé" : "À traiter"}</span></div>
    <p class="petit muet">${esc(f.courriel)} · fuite du ${esc(dateLongue(f.date))}${f.domaine ? ` · ${esc(f.domaine)}` : ""}</p>
    <div class="pastilles">${f.donnees.map((d) => `<span class="ui-badge ui-badge--outline">${esc(d)}</span>`).join("")}</div>
    ${f.description ? `<details><summary class="petit">Ce qui s’est passé (en anglais, d’après la source)</summary><p class="petit muet">${esc(f.description)}</p></details>` : ""}
    <div class="petit"><strong>Que faire</strong><ul class="liste">
      ${mdp ? `<li>Changez le mot de passe de ${esc(f.titre || f.nom)}, et partout où vous utilisiez le même.</li>` : ""}
      <li>Activez la double authentification sur ce service s’il la propose (voir le <a class="lien" href="#hygiene">parcours d’hygiène</a>).</li>
      ${f.donnees.some((d) => /téléphone|postales|naissance/i.test(d)) ? "<li>Attendez-vous à des appels ou messages qui citent ces informations pour gagner votre confiance.</li>" : ""}
    </ul></div>
    <div class="ligne-actions">
      ${f.domaine ? lienExterne(`https://${f.domaine}`, `Aller sur ${f.domaine}`) : ""}
      <button type="button" class="ui-btn ui-btn--outline ui-btn--sm" data-marquer="${traitee ? "a-traiter" : "traitee"}">${traitee ? "Remettre à traiter" : "Marquer comme traitée"}</button>
    </div></li>`;
}

export async function afficher(main: HTMLElement) {
  const [etat, init] = await Promise.all([api.fuitesListe(), api.etatInitial()]);
  const courriels = init.profil.courriels;
  const aTraiter = etat.fuites.filter((f) => f.etat !== "traitee");
  const traitees = etat.fuites.filter((f) => f.etat === "traitee");
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Fuites de données", "Vos adresses de courriel apparaissent-elles dans des fuites connues ? Et vos mots de passe ?")}
    <section class="ui-card" aria-labelledby="t-adresses">
      <div class="section__tete"><h2 id="t-adresses">Vos adresses</h2>
        ${courriels.length ? `<button type="button" class="ui-btn" id="verifier">${I.fuite}Vérifier mes adresses</button>` : ""}</div>
      ${
        courriels.length
          ? `<table class="tableau"><thead><tr><th>Adresse</th><th>Dernière vérification</th><th class="nombre">Fuites</th><th><span class="sr">Copier</span></th></tr></thead><tbody>${courriels
              .map(
                (c) =>
                  `<tr><td class="mono">${esc(c)}</td><td>${etat.verifications[c] ? esc(ilYa(etat.verifications[c])) : "jamais"}</td><td class="nombre">${esc(nombre(etat.fuites.filter((f) => f.courriel === c).length))}</td><td class="nombre"><button type="button" class="ui-btn ui-btn--ghost ui-btn--sm" data-copier-adresse="${esc(c)}" aria-label="Copier ${esc(c)}">${I.copier}Copier</button></td></tr>`,
              )
              .join("")}</tbody></table>`
          : `<p class="petit">Ajoutez vos adresses de courriel dans <a class="lien" href="#profil">votre profil</a> pour les vérifier.</p>`
      }
      ${
        etat.a_cle_hibp
          ? `<p class="petit muet">Chaque adresse se vérifie une fois par jour au plus, auprès de Have I Been Pwned.</p>`
          : `<p class="rappel">${I.cle}<span>Sans clé d’API, copiez une adresse avec son bouton, puis collez-la dans la recherche de Have I Been Pwned, que « Vérifier mes adresses » ouvre dans votre navigateur. Pour vérifier depuis Reflet, ajoutez votre clé dans les <a class="lien" href="#reglages">Réglages</a> (abonnement payant de Have I Been Pwned).</span></p>`
      }
      <div id="resultat-verif"></div>
    </section>
    <section class="section" aria-labelledby="t-fuites">
      <div class="section__tete"><h2 id="t-fuites">${aTraiter.length ? esc(pluriel(aTraiter.length, "fuite à traiter", "fuites à traiter")) : "Fuites à traiter"}</h2></div>
      ${
        aTraiter.length
          ? `<ul class="fiches">${aTraiter.map(carteFuite).join("")}</ul>`
          : `<p class="rappel">${I.enOrdre}<span>${etat.fuites.length ? "Toutes les fuites connues sont traitées." : courriels.length && Object.keys(etat.verifications).length ? "Aucune fuite connue pour vos adresses vérifiées." : "Aucune fuite enregistrée pour l’instant."}</span></p>`
      }
      ${
        traitees.length
          ? `<details class="replie"><summary>${esc(pluriel(traitees.length, "fuite traitée", "fuites traitées"))}</summary><ul class="fiches">${traitees.map(carteFuite).join("")}</ul></details>`
          : ""
      }
    </section>
    <section class="ui-card" aria-labelledby="t-mdp">
      <h2 id="t-mdp">Vérifier un mot de passe</h2>
      <p class="petit">Le mot de passe ne quitte pas l’ordinateur : Reflet en calcule l’empreinte et n’envoie que ses 5 premiers caractères. Il n’est ni enregistré, ni noté au journal.</p>
      <form class="barre-recherche" id="form-mdp">
        <label class="sr" for="mdp">Mot de passe à vérifier</label>
        <input class="ui-input" type="password" id="mdp" autocomplete="off" placeholder="Mot de passe">
        <button class="ui-btn ui-btn--outline" type="submit">Vérifier</button>
      </form>
      <p id="resultat-mdp" class="petit" role="status"></p>
    </section></section>`;

  for (const b of $$<HTMLButtonElement>("[data-copier-adresse]", main))
    b.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(b.dataset.copierAdresse!);
        annoncer("Adresse copiée");
      } catch {
        annoncer("Copie impossible : sélectionnez l’adresse à la main", "erreur");
      }
    });

  main.querySelector("#verifier")?.addEventListener("click", async (ev) => {
    const b = ev.currentTarget as HTMLButtonElement;
    const zone = $("#resultat-verif", main);
    if (!etat.a_cle_hibp) {
      if (courriels.length === 1) {
        await navigator.clipboard.writeText(courriels[0]).catch(() => undefined);
        annoncer("Adresse copiée : collez-la dans la recherche de Have I Been Pwned");
      }
      await api.ouvrirLien("https://haveibeenpwned.com/");
      return;
    }
    zone.innerHTML = chargement("Vérification en cours, quelques secondes par adresse…");
    await occupe(b, "Vérification…", async () => {
      try {
        const r = await api.fuitesVerifier();
        const nouvelles = r.reduce((n, x) => n + x.nouvelles, 0);
        const erreurs = r.filter((x) => x.statut === "erreur");
        annoncer(nouvelles ? `${pluriel(nouvelles, "nouvelle fuite", "nouvelles fuites")}` : "Aucune nouvelle fuite");
        signalerChangement();
        await afficher(main);
        if (erreurs.length)
          $("#resultat-verif", main).innerHTML = `<p class="petit" role="alert">${erreurs.map((x) => `${esc(x.courriel)} : ${esc(x.message)}`).join("<br>")}</p>`;
      } catch (e) {
        zone.innerHTML = `<p class="petit" role="alert">${esc(erreur(e))}</p>`;
      }
    });
  });

  for (const b of $$<HTMLButtonElement>("[data-marquer]", main)) {
    b.addEventListener("click", async () => {
      const li = b.closest<HTMLElement>("[data-fuite]")!;
      await api.fuiteMarquer(li.dataset.courriel!, li.dataset.fuite!, b.dataset.marquer!);
      signalerChangement();
      await afficher(main);
    });
  }

  $("#form-mdp", main).addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const champ = $<HTMLInputElement>("#mdp", main);
    const sortie = $("#resultat-mdp", main);
    if (!champ.value) return;
    await occupe($<HTMLButtonElement>('#form-mdp button', main), "Vérification…", async () => {
      try {
        const n = await api.motDePasseVerifier(champ.value);
        sortie.innerHTML = n
          ? `<strong>Trouvé dans ${esc(nombre(n))} fuite${n > 1 ? "s" : ""}.</strong> Ne l’utilisez plus nulle part : il fait partie des listes que les pirates essaient en premier.`
          : `<strong>Absent des fuites connues.</strong> Cela ne dit pas qu’il est solide : gardez-le unique et long.`;
      } catch (e) {
        sortie.textContent = erreur(e);
      } finally {
        champ.value = "";
      }
    });
  });
}
