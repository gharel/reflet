// Mise en forme française : dates, nombres, pluriels.

const MOIS = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

/** « 2026-12-15… » → « 15 décembre 2026 ». */
export function dateLongue(iso: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso ?? "");
  // Certaines sources ne donnent que l'année, ou l'année et le mois.
  const mois = /^(\d{4})-(\d{2})$/.exec(iso ?? "");
  if (mois) return `${MOIS[Number(mois[2]) - 1] ?? ""} ${mois[1]}`.trim();
  if (!m) return iso ?? "";
  const j = Number(m[3]);
  return `${j === 1 ? "1er" : j} ${MOIS[Number(m[2]) - 1]} ${m[1]}`;
}

/** « 2026-12-15T09:05:00 » → « 15 décembre 2026 à 9 h 05 ». */
export function dateHeure(iso: string): string {
  const m = /T(\d{2}):(\d{2})/.exec(iso ?? "");
  return m ? `${dateLongue(iso)} à ${Number(m[1])} h ${m[2]}` : dateLongue(iso);
}

/** Le jour de l’ordinateur, « 2026-12-27 » : `toISOString` seul donnerait la veille le matin à Nouméa. */
export function dateLocale(d = new Date()): string {
  return new Date(d.getTime() - d.getTimezoneOffset() * 60_000).toISOString().slice(0, 10);
}

/** Jours écoulés depuis une date ISO. */
export function joursDepuis(iso: string, maintenant = new Date()): number | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso ?? "");
  if (!m) return null;
  const d = Date.UTC(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
  const n = Date.UTC(maintenant.getFullYear(), maintenant.getMonth(), maintenant.getDate());
  return Math.round((n - d) / 86_400_000);
}

/** « il y a 3 jours », « aujourd’hui », « hier ». */
export function ilYa(iso: string, maintenant = new Date()): string {
  const j = joursDepuis(iso, maintenant);
  if (j === null) return "";
  if (j <= 0) return "aujourd’hui";
  if (j === 1) return "hier";
  if (j < 60) return `il y a ${j} jours`;
  if (j < 730) return `il y a ${Math.round(j / 30)} mois`;
  return `il y a ${Math.floor(j / 365)} ans`;
}

export function nombre(n: number): string {
  return new Intl.NumberFormat("fr-FR").format(n).replace(/ /g, " ");
}

export function pluriel(n: number, un: string, plusieurs: string): string {
  return `${nombre(n)} ${n > 1 ? plusieurs : un}`;
}

export function octets(n: number): string {
  if (n < 1024) return `${n} o`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1).replace(".", ",")} Ko`;
  return `${(n / 1024 / 1024).toFixed(1).replace(".", ",")} Mo`;
}

/** Numéro RIDET lisible : « 0132720 » → « 0 132 720 ». SIREN : « 552 100 554 ». */
export function numeroLisible(n: string): string {
  const c = n.replace(/\D/g, "");
  if (c.length === 7) return `${c[0]} ${c.slice(1, 4)} ${c.slice(4)}`;
  if (c.length === 9) return `${c.slice(0, 3)} ${c.slice(3, 6)} ${c.slice(6)}`;
  if (c.length === 14) return `${c.slice(0, 3)} ${c.slice(3, 6)} ${c.slice(6, 9)} ${c.slice(9)}`;
  return n;
}

/** Remplit un modèle de courrier : {nom}, {adresse_page}, {donnees}, {date}, {fondement}. */
export function remplir(modele: string, valeurs: Record<string, string>): string {
  return modele.replace(/\{([a-z_]+)\}/g, (tout, cle: string) => (cle in valeurs && valeurs[cle] ? valeurs[cle] : tout));
}

/** Masque une adresse de courriel pour un rapport : « m•••@exemple.nc ». */
export function masquerCourriel(c: string): string {
  const [l, d] = c.split("@");
  if (!d) return "•••";
  return `${l.slice(0, 1)}•••@${d}`;
}

/** Met au pluriel un modèle de courrier qui vise plusieurs pages du même site. */
export function accorder(corps: string): string {
  return corps
    .replace(/de la page suivante/g, "des pages suivantes")
    .replace(/Cette page publie/g, "Ces pages publient")
    .replace(/à l’adresse suivante/g, "aux adresses suivantes");
}

/**
 * Lien `mailto:`. Windows coupe les liens trop longs : au-delà de 1 900 caractères, le corps n'y est
 * pas (`complet` est faux) et l'appelant le copie dans le presse-papiers.
 */
export function lienCourriel(a: string, objet: string, corps: string): { lien: string; complet: boolean } {
  const base = `mailto:${encodeURIComponent(a).replace(/%40/g, "@")}?subject=${encodeURIComponent(objet)}`;
  const entier = `${base}&body=${encodeURIComponent(corps.replace(/\r?\n/g, "\r\n"))}`;
  return entier.length <= 1900 ? { lien: entier, complet: true } : { lien: base, complet: false };
}

/** Sous-domaines loués à des auteurs différents : ils ne se regroupent pas. */
const HEBERGEURS = ["blogspot.com", "wordpress.com", "github.io", "over-blog.com", "canalblog.com", "myportfolio.com", "wixsite.com", "free.fr", "jimdofree.com", "weebly.com", "tumblr.com"];

/** Domaine d'un hôte, pour regrouper ses sous-domaines : « fr.linkedin.com » → « linkedin.com ». */
export function domaine(hote: string): string {
  const h = hote.toLowerCase().replace(/^www\./, "");
  if (HEBERGEURS.some((x) => h.endsWith(`.${x}`))) return h;
  const m = h.split(".");
  // « gouv.nc », « co.uk » : le nom est un cran plus à gauche.
  const deux = m.length > 2 && m[m.length - 1].length === 2 && ["co", "com", "net", "org", "gouv", "gov", "gob", "ac", "edu", "asso", "nom"].includes(m[m.length - 2]);
  return m.slice(deux ? -3 : -2).join(".");
}

/** Résultat d'une requête en mots, le code gardé entre parenthèses : « Réussi (200) ». */
export function resultatLisible(r: string): string {
  if (!/^\d{3}$/.test(r)) return r.charAt(0).toUpperCase() + r.slice(1);
  const n = Number(r);
  let mot = "Panne du site";
  if (n < 300) mot = "Réussi";
  else if (n < 400) mot = "Redirigé";
  else if (n === 404 || n === 410) mot = "Introuvable";
  else if (n === 401 || n === 403) mot = "Accès refusé";
  else if (n === 402 || n === 429) mot = "Limite atteinte";
  else if (n < 500) mot = "Demande refusée";
  return `${mot} (${r})`;
}

/** Durée d'une requête : « 0,4 s », « 60 s ». */
export function duree(ms: number): string {
  const s = ms / 1000;
  return `${s < 10 ? s.toFixed(1).replace(".", ",") : Math.round(s)} s`;
}
