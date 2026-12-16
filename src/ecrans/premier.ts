// Premier lancement (spec 001) : ce que fait Reflet, ce qu'il ne fait pas, ce qui part sur le réseau.
import { api } from "../api";
import { I } from "../icones";
import { $, esc } from "../ui";

const ETAPES = [
  {
    titre: "Bienvenue dans Reflet",
    corps: `<p>Reflet vous montre ce que le web renvoie, sous deux angles.</p>
      <ul class="liste"><li><strong>Moi</strong> : vos adresses dans les fuites de données, ce qu’un inconnu trouve en tapant votre nom, et une liste de réglages pour réduire votre exposition.</li>
      <li><strong>Entreprises et domaines</strong> : qui se cache derrière une société, un site ou l’expéditeur d’un courriel, avant de signer ou de payer.</li></ul>`,
  },
  {
    titre: "Ce que Reflet ne fait pas",
    corps: `<p>Reflet ne cherche pas d’informations sur une autre personne. Le volet Moi ne travaille que sur votre propre profil, et le volet Entreprises ne cherche que des sociétés, des sites et des domaines.</p>
      <p>Il ne retrouve ni numéro de téléphone, ni adresse personnelle, ni compte de réseau social d’un tiers, même sur demande.</p>`,
  },
  {
    titre: "Ce qui part sur le réseau",
    corps: `<p>Rien ne part tant que vous ne lancez pas une vérification. Ensuite, seulement vers des sources publiques : registres d’entreprises (RIDET, Recherche d’entreprises de l’État, BODACC), registres de noms de domaine, DNS, journaux de certificats, le site que vous analysez, deux services de fuites connues (XposedOrNot, LeakCheck) un moteur de recherche (Firecrawl), les pages qu’il trouve et des services où un compte peut exister à vos pseudos.</p>
      <p>Chaque requête est notée dans le journal des requêtes. Vos résultats restent chiffrés sur cet ordinateur.</p>`,
  },
];

export async function afficher(main: HTMLElement) {
  let i = 0;
  const rendre = () => {
    const e = ETAPES[i];
    main.innerHTML = `<section class="premier ecran" aria-labelledby="titre-premier">
      <div class="etapes" aria-hidden="true">${ETAPES.map((_, j) => `<span data-fait="${j <= i}"></span>`).join("")}</div>
      <header class="ecran__tete"><p class="muet petit">Étape ${i + 1} sur ${ETAPES.length}</p><h1 id="titre-premier" tabindex="-1">${esc(e.titre)}</h1></header>
      <div class="ui-card">${e.corps}</div>
      <div class="ligne-actions">
        ${i > 0 ? `<button type="button" class="ui-btn ui-btn--outline" id="precedent">${I.retour}Précédent</button>` : ""}
        <button type="button" class="ui-btn" id="suivant">${i < ETAPES.length - 1 ? "Continuer" : "Commencer"}</button>
        ${i < ETAPES.length - 1 ? `<button type="button" class="ui-btn ui-btn--ghost" id="passer">Passer</button>` : ""}
      </div></section>`;
    $("#suivant", main).addEventListener("click", () => (i < ETAPES.length - 1 ? (i++, rendre()) : void finir()));
    main.querySelector("#precedent")?.addEventListener("click", () => (i--, rendre()));
    main.querySelector("#passer")?.addEventListener("click", () => void finir());
    $("h1", main).focus();
  };
  const finir = async () => {
    await api.terminerPremierLancement();
    window.dispatchEvent(new CustomEvent("reflet:premier-fait"));
  };
  rendre();
}
