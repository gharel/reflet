// Navigation entre écrans, sans dépendre du module de démarrage.
let routeur: () => Promise<void> = async () => {};

export function enregistrerRouteur(f: () => Promise<void>) {
  routeur = f;
}

export function aller(ancre: string) {
  if (location.hash === `#${ancre}`) void routeur();
  else location.hash = ancre;
}

/** Les pastilles de la navigation se recalculent. */
export function signalerChangement() {
  window.dispatchEvent(new CustomEvent("reflet:changement"));
}
