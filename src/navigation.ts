// Navigation entre écrans, sans dépendre du module de démarrage.
let routeur: () => Promise<void> = async () => {};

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
