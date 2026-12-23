// Navigation entre écrans, sans dépendre du module de démarrage.
let routeur: () => Promise<void> = async () => {};

/** Vrai quand l'écran en cours tient une saisie non enregistrée. */
let saisieEnAttente: () => boolean = () => false;
let perte = "";

/** L'écran déclare sa saisie et ce qui serait perdu ; le routeur l'oublie à chaque changement d'écran. */
export function proteger(f: () => boolean = () => false, perdu = "") {
  saisieEnAttente = f;
  perte = perdu;
}

export const aProteger = () => saisieEnAttente();
export const ceQuiSeraitPerdu = () => perte;

export function enregistrerRouteur(f: () => Promise<void>) {
  routeur = f;
}

/** Réaffiche l'écran en cours, à la même hauteur. */
export async function relire() {
  const y = window.scrollY;
  await routeur();
  window.scrollTo(0, y);
}

export function aller(ancre: string) {
  if (location.hash === `#${ancre}`) void routeur();
  else location.hash = ancre;
}

/** Les pastilles de la navigation se recalculent. */
export function signalerChangement() {
  window.dispatchEvent(new CustomEvent("reflet:changement"));
}
