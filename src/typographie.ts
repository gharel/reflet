// Typographie française : espace insécable avant « ? ! : ; » et à l'intérieur des guillemets,
// posée sur tout texte affiché (y compris les données des sources), sauf le code et les adresses.

const AVANT = / ([?!:;»])/g;
const APRES = /(«) /g;

export function corriger(texte: string): string {
  return texte.replace(AVANT, " $1").replace(APRES, "$1 ");
}

function exclu(n: Node): boolean {
  const e = n.parentElement;
  return !e || !!e.closest(".mono, code, pre, textarea, script, style");
}

export function corrigerArbre(racine: Node) {
  const parcours = document.createTreeWalker(racine, NodeFilter.SHOW_TEXT);
  for (let n = parcours.nextNode(); n; n = parcours.nextNode()) {
    const t = n.nodeValue ?? "";
    if ((t.includes(" ") || t.includes("«")) && !exclu(n)) {
      const c = corriger(t);
      if (c !== t) n.nodeValue = c;
    }
  }
}

/** Surveille une zone : chaque contenu ajouté est corrigé. */
export function surveiller(racine: HTMLElement) {
  corrigerArbre(racine);
  new MutationObserver((liste) => {
    for (const m of liste) for (const n of m.addedNodes) corrigerArbre(n);
  }).observe(racine, { childList: true, subtree: true });
}
