// Mes données exposées (spec 010) : chaque donnée du profil, son état, les recherches qui
// l'associent à votre nom (ouvertes dans le navigateur) et les démarches pour l'effacer ou s'en protéger.
import { api } from "../api";
import { aRelire, lienExterne, teteEcran } from "../composants";
import { dateLongue } from "../format";
import { I } from "../icones";
import type { Demarche, LigneDonnee, Recherche } from "../types";
import { $$, annoncer, erreur, esc } from "../ui";
import { brancherVeille, carteVeille, pagesPour } from "../veille";

const ETATS: [string, string][] = [["", "À vérifier"], ["exposee", "Exposée"], ["rien", "Rien trouvé"]];

const CAS: [string, string][] = [
  ["page-web", "Une page publie vos données"],
  ["numero-errone", "Un numéro erroné à côté de votre nom"],
  ["annuaire", "Les annuaires"],
  ["demarchage", "Le démarchage"],
  ["fuite", "Les fuites de données"],
  ["identite", "Pièce d’identité"],
  ["banque", "Coordonnées bancaires"],
];

function badge(l: LigneDonnee): string {
  if (l.etat === "exposee") return `<span class="ui-badge ui-badge--destructive">Exposée</span>`;
  if (l.etat === "rien") return `<span class="ui-badge ui-badge--success">Rien trouvé</span>`;
  return `<span class="ui-badge ui-badge--outline">À vérifier</span>`;
}

function aide(l: LigneDonnee): string {
  const n = pagesPour(l.cle);
  const trouve = n === null ? "" : n ? `Sur ${n} page${n > 1 ? "s" : ""} de la dernière recherche. ` : "Sur aucune page de la dernière recherche. ";
  return trouve + aideFixe(l);
}

function aideFixe(l: LigneDonnee): string {
  if (l.genre === "courriel")
    return l.fuites ? `${l.fuites} fuite${l.fuites > 1 ? "s" : ""} à traiter. <a class="lien" href="#fuites">Voir les fuites</a>` : `Vérifiée dans <a class="lien" href="#fuites">Fuites de données</a>.`;
  if (l.genre === "telephone") return `${esc(l.nature || "Le mien")}. `;
  if (l.genre === "naissance" || l.genre === "adresse") return "Jamais envoyée : Reflet la compare, sur votre ordinateur, aux pages trouvées.";
  return "";
}

function ligne(l: LigneDonnee): string {
  const valeur = l.genre === "naissance" ? dateLongue(l.valeur) : l.valeur;
  return `<tr data-cle="${esc(l.cle)}">
    <th scope="row"><span class="petit muet">${esc(l.libelle)}</span><br><span class="donnee__valeur${l.genre === "telephone" || l.genre === "courriel" ? " mono" : ""}">${esc(valeur)}</span></th>
    <td>${badge(l)}<p class="petit muet">${aide(l)}</p></td>
    <td><label class="sr" for="etat-${esc(l.cle)}">État de ${esc(l.libelle.toLowerCase())}</label>
      <select class="ui-select" id="etat-${esc(l.cle)}" data-etat>${ETATS.map(([v, t]) => `<option value="${v}" ${l.etat === v ? "selected" : ""}>${t}</option>`).join("")}</select></td></tr>`;
}

function recherches(liste: Recherche[]): string {
  const groupes = new Map<string, Map<string, Recherche[]>>();
  for (const r of liste) {
    const g = groupes.get(r.groupe) ?? new Map<string, Recherche[]>();
    g.set(r.titre, [...(g.get(r.titre) ?? []), r]);
    groupes.set(r.groupe, g);
  }
  return [...groupes]
    .map(
      ([g, m]) => `<div class="section"><h3 class="petit muet">${esc(g)}</h3><table class="tableau tableau--recherches"><tbody>${[...m]
        .map(([t, l]) => `<tr><td>${esc(t)}</td><td><div class="ligne-actions">${l.map((r) => lienExterne(r.adresse, r.moteur)).join("")}</div></td></tr>`)
        .join("")}</tbody></table></div>`,
    )
    .join("");
}

function demarches(liste: Demarche[]): string {
  return CAS.filter(([c]) => liste.some((d) => d.cas === c))
    .map(
      ([c, titre]) => `<details class="replie"><summary>${esc(titre)}</summary><ul class="fiches">${liste
        .filter((d) => d.cas === c)
        .map(
          (d) => `<li class="fiche"><div class="fiche__corps" style="padding:14px"><p><strong>${esc(d.titre)}</strong></p><p class="petit">${esc(d.texte)}</p>
            ${d.cas === "page-web" || d.cas === "numero-errone" ? `<p><a class="ui-btn ui-btn--outline ui-btn--sm" href="#web/nouvelle">${I.plus}Noter une page</a></p>` : ""}
            ${d.lien ? `<p>${lienExterne(d.lien, "Ouvrir la page officielle")}</p>` : ""}</div></li>`,
        )
        .join("")}</ul></details>`,
    )
    .join("");
}

export async function afficher(main: HTMLElement) {
  const [v, veille] = await Promise.all([api.expositionLire(), api.veilleEtat()]);
  const exposees = v.lignes.filter((l) => l.etat === "exposee").length;
  const aVerifier = v.lignes.filter((l) => !l.etat).length;
  main.innerHTML = `<section class="ecran">
    ${teteEcran("Mes données exposées", "Où votre nom, vos numéros et vos adresses apparaissent, et comment les faire effacer.")}
    ${carteVeille(veille)}
    <section class="ui-card" aria-labelledby="t-donnees">
      <div class="section__tete"><h2 id="t-donnees">Vos données</h2><a class="ui-btn ui-btn--outline ui-btn--sm" href="#profil">${I.profil}Modifier le profil</a></div>
      ${
        v.lignes.length
          ? `<p class="petit">${exposees ? `${exposees} donnée${exposees > 1 ? "s" : ""} exposée${exposees > 1 ? "s" : ""}` : "Aucune donnée exposée notée"}${aVerifier ? `, ${aVerifier} à vérifier` : ""}.</p>
        <table class="tableau tableau--donnees"><thead><tr><th scope="col">Donnée</th><th scope="col">État</th><th scope="col">Après vérification</th></tr></thead><tbody>${v.lignes.map(ligne).join("")}</tbody></table>`
          : `<p class="rappel">${I.profil}<span>Ajoutez votre nom, vos numéros et vos adresses dans <a class="lien" href="#profil">votre profil</a>, rubrique « Données à surveiller ».</span></p>`
      }
      <p class="petit muet">Les services de fuites ne vérifient que les adresses de courriel : vos numéros passent par la recherche automatique.</p>
    </section>
    <details class="ui-card replie" id="a-la-main"><summary>Chercher à la main dans votre navigateur (Google, Bing, annuaires)</summary><div class="section">
      <p class="petit muet">Chaque recherche associe votre nom à l’une de vos données. Une page gênante : notez-la dans <a class="lien" href="#web/nouvelle">Ce que le web montre</a> pour préparer le courrier.</p>
      ${recherches(v.recherches)}
    </div></details>
    <section class="ui-card" aria-labelledby="t-dem">
      <h2 id="t-dem">Effacer ou se protéger ${v.territoire === "metropole" ? "en métropole" : "en Nouvelle-Calédonie"}</h2>
      ${demarches(v.demarches)}
      <p>${aRelire()} Les démarches et les liens sont à vérifier avant de vous y fier.</p>
    </section></section>`;

  brancherVeille(main, () => afficher(main));
  for (const s of $$<HTMLSelectElement>("[data-etat]", main)) {
    s.addEventListener("change", async () => {
      const cle = s.closest<HTMLElement>("[data-cle]")!.dataset.cle!;
      try {
        await api.expositionMarquer(cle, s.value);
        annoncer("État enregistré");
        await afficher(main);
        main.querySelector<HTMLSelectElement>(`[data-cle="${CSS.escape(cle)}"] [data-etat]`)?.focus();
      } catch (e) {
        annoncer(erreur(e), "erreur");
      }
    });
  }
}
