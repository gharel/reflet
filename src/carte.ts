// Carte de mes données (spec 017) : quelles pages montrent ensemble quelles données du profil.
// Calcul pur, sans aucune requête, à partir de ce que Reflet a déjà trouvé.
import { domaine } from "./format";
import type { Compte, Fuite, Inscription, LigneDonnee, PageTrouvee, Trouvaille } from "./types";

export interface Donnee { cle: string; libelle: string; valeur: string; nature: string }
export interface Source { id: string; genre: "site" | "compte" | "fuite" | "registre"; nom: string; cles: string[]; pages: PageTrouvee[] }
/** Une étape : la donnée atteinte, et la page qui la montre avec la précédente. */
export interface Etape { donnee: Donnee; par: string; adresse: string }
export interface Carte { donnees: Donnee[]; sources: Source[]; couper: PageTrouvee[]; chemins: Etape[][] }

export interface Matiere {
  lignes: LigneDonnee[]; pseudos: string[]; pages: PageTrouvee[]; comptes: Compte[]; registres: Inscription[];
  fuites: Fuite[]; demandes: Trouvaille[];
}

const sansBarre = (a: string) => a.replace(/#.*$/, "").replace(/\/$/, "");
/** Numéro faux publié à côté du nom : il ne mène pas à vous. */
export const estErrone = (d: Donnee) => d.nature.startsWith("Numéro erroné");
/** Données qui permettent de vous joindre ou de vous trouver : le bout d'un chemin. */
const joint = (d: Donnee) => (d.cle.startsWith("tel:") && !estErrone(d)) || d.cle === "adresse" || d.cle === "naissance";
const unique = <T>(l: T[]) => [...new Set(l)];

/** Le plus court chemin d'une donnée à une donnée sensible, page après page. */
function chemin(depart: Donnee, donnees: Map<string, Donnee>, liens: { cles: string[]; nom: string; adresse: string }[]): Etape[] | null {
  const venu = new Map<string, { de: string; par: string; adresse: string } | null>([[depart.cle, null]]);
  const file = [depart.cle];
  for (let i = 0; i < file.length; i++) {
    const ici = file[i];
    const d = donnees.get(ici)!;
    if (i > 0 && joint(d)) {
      const etapes: Etape[] = [];
      for (let c: string | undefined = ici; c; c = venu.get(c)?.de) {
        const v = venu.get(c);
        etapes.unshift({ donnee: donnees.get(c)!, par: v?.par ?? "", adresse: v?.adresse ?? "" });
      }
      return etapes;
    }
    for (const l of liens.filter((x) => x.cles.includes(ici)))
      for (const c of l.cles)
        if (!venu.has(c)) {
          venu.set(c, { de: ici, par: l.nom, adresse: l.adresse });
          file.push(c);
        }
  }
  return null;
}

export function construire(m: Matiere): Carte {
  const toutes = new Map<string, Donnee>();
  for (const p of m.pseudos) toutes.set(`pseudo:${p}`, { cle: `pseudo:${p}`, libelle: "Pseudo", valeur: p, nature: "" });
  for (const l of m.lignes) toutes.set(l.cle, { cle: l.cle, libelle: l.libelle, valeur: l.valeur, nature: l.nature });
  const connues = (cles: string[]) => unique(cles).filter((c) => toutes.has(c));
  /** Les pages gardées avant la 2.5 disent « Pseudo » sans dire lequel : sûr s'il n'y en a qu'un. */
  const clesDe = (p: PageTrouvee) =>
    connues(p.montre.includes("Pseudo") && !p.cles.some((c) => c.startsWith("pseudo:")) && m.pseudos.length === 1 ? [...p.cles, `pseudo:${m.pseudos[0]}`] : p.cles);

  const demandes = new Map(m.demandes.map((t) => [sansBarre(t.adresse), t.etat]));
  const pages = m.pages.filter((p) => demandes.get(sansBarre(p.adresse)) !== "retiree" && clesDe(p).length);

  const sources = new Map<string, Source>();
  const ajouter = (id: string, genre: Source["genre"], nom: string, cles: string[], page?: PageTrouvee) => {
    const c = connues(cles);
    if (!c.length) return;
    const s = sources.get(id) ?? { id, genre, nom, cles: [], pages: [] };
    s.cles = unique([...s.cles, ...c]);
    if (page) s.pages.push(page);
    sources.set(id, s);
  };
  for (const p of pages) ajouter(`site:${domaine(p.hote)}`, "site", domaine(p.hote), clesDe(p), p);
  for (const c of m.comptes) ajouter(`compte:${c.service}`, "compte", c.service, [`pseudo:${c.identifiant}`, `courriel:${c.identifiant}`]);
  for (const r of m.registres) ajouter(`registre:${r.registre}`, "registre", r.registre, r.cles);
  for (const f of m.fuites.filter((f) => f.etat !== "traitee")) ajouter(`fuite:${f.nom}`, "fuite", f.titre || f.nom, [`courriel:${f.courriel}`]);

  const liste = [...sources.values()].sort((a, b) => b.cles.length - a.cles.length || b.pages.length - a.pages.length || a.nom.localeCompare(b.nom, "fr"));
  const vues = new Set(liste.flatMap((s) => s.cles));
  const donnees = [...toutes.values()].filter((d) => vues.has(d.cle));

  const graves = (p: PageTrouvee) => clesDe(p).filter((c) => joint(toutes.get(c)!)).length;
  const couper = pages
    .filter((p) => clesDe(p).length > 1 && !demandes.has(sansBarre(p.adresse)))
    .sort((a, b) => clesDe(b).length - clesDe(a).length || graves(b) - graves(a))
    .slice(0, 3);

  const liens = pages.map((p) => ({ cles: clesDe(p), nom: p.titre || p.hote, adresse: p.adresse }));
  const departs = donnees.filter((d) => d.cle.startsWith("pseudo:"));
  const nom = toutes.get("nom");
  if (nom && vues.has("nom")) departs.push(nom);
  const chemins = departs
    .map((d) => chemin(d, toutes, liens))
    .filter((c): c is Etape[] => c !== null)
    .slice(0, 3);
  return { donnees, sources: liste, couper, chemins };
}

/** Range les sources de part et d'autre, près des données qu'elles montrent : moins de traits croisés. */
export function disposer(sources: Source[], donnees: Donnee[], max = 24): { gauche: Source[]; droite: Source[] } {
  const rang = new Map(donnees.map((d, i) => [d.cle, i]));
  const centre = (s: Source) => s.cles.reduce((n, c) => n + (rang.get(c) ?? 0), 0) / s.cles.length;
  const l = sources.slice(0, max).sort((a, b) => centre(a) - centre(b));
  return { gauche: l.filter((_, i) => i % 2 === 0), droite: l.filter((_, i) => i % 2 === 1) };
}
