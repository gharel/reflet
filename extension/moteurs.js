// Moteurs proposés : adresse d'une recherche. `pages` : la deuxième page s'ouvre par l'adresse.
export const MOTEURS = {
  google: { pages: true, adresse: (q, p) => `https://www.google.com/search?hl=fr&q=${q}${p ? `&start=${p * 10}` : ""}` },
  bing: { pages: true, adresse: (q, p) => `https://www.bing.com/search?setlang=fr&q=${q}${p ? `&first=${p * 10 + 1}` : ""}` },
  duckduckgo: { pages: false, adresse: (q) => `https://duckduckgo.com/?kl=fr-fr&ia=web&q=${q}` },
  brave: { pages: true, adresse: (q, p) => `https://search.brave.com/search?source=web&q=${q}${p ? `&offset=${p}` : ""}` },
  qwant: { pages: false, adresse: (q) => `https://www.qwant.com/?l=fr&t=web&q=${q}` },
  ecosia: { pages: true, adresse: (q, p) => `https://www.ecosia.org/search?method=index&q=${q}${p ? `&p=${p}` : ""}` },
};

/** Adresse d'une recherche, ou `null` si le moteur est inconnu. */
export const adresse = (moteur, question, page = 0) => (Object.hasOwn(MOTEURS, moteur) ? MOTEURS[moteur].adresse(encodeURIComponent(question), page) : null);

/** Attente entre deux recherches d'un même moteur : 20 à 40 secondes. */
export const attente = (hasard = Math.random()) => Math.round((20 + hasard * 20) * 1000);
