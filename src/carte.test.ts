import { describe, expect, it } from "vitest";
import { construire, disposer, type Matiere } from "./carte";
import type { LigneDonnee, PageTrouvee, Trouvaille } from "./types";

const ligne = (cle: string, valeur: string, nature = ""): LigneDonnee => ({ cle, genre: "", libelle: cle, valeur, nature, etat: "", pages: 0, registres: 0, le: "", fuites: 0 });
const page = (adresse: string, cles: string[], plus: Partial<PageTrouvee> = {}): PageTrouvee => ({
  adresse, hote: new URL(adresse).hostname, titre: "", extrait: "", montre: [], cles, numero: "", autre_numero: false, autre_courriel: false,
  lue: true, dans_page: true, nouvelle: false, pdf: false, vue_le: "", ...plus,
});
const demande = (adresse: string, etat: string) => ({ adresse, etat }) as Trouvaille;
const matiere = (m: Partial<Matiere>): Matiere => ({
  lignes: [ligne("nom", "Marie Exemple"), ligne("tel:+687123456", "12 34 56"), ligne("tel:+687987654", "98 76 54", "Numéro erroné associé à mon nom")],
  pseudos: ["marie98"], pages: [], comptes: [], registres: [], fuites: [], demandes: [], ...m,
});
const A = "https://forum.example/profil";
const B = "https://club.example/liste";

describe("carte", () => {
  it("remonte du pseudo au nom, puis au numéro", () => {
    const c = construire(matiere({ pages: [page(A, ["nom", "pseudo:marie98"]), page(B, ["nom", "tel:+687123456"])] }));
    expect(c.chemins[0].map((e) => e.donnee.cle)).toEqual(["pseudo:marie98", "nom", "tel:+687123456"]);
    expect(c.chemins[0].map((e) => e.adresse)).toEqual(["", A, B]);
  });

  it("un numéro erroné ne mène pas à vous", () => {
    expect(construire(matiere({ pages: [page(B, ["nom", "tel:+687987654"])] })).chemins).toEqual([]);
  });

  it("une page retirée disparaît, une page déjà demandée n’est plus à couper", () => {
    const pages = [page(A, ["nom", "pseudo:marie98"]), page(B, ["nom", "tel:+687123456"])];
    const c = construire(matiere({ pages, demandes: [demande(`${A}/`, "retiree"), demande(B, "demandee")] }));
    expect(c.sources.map((s) => s.nom)).toEqual(["club.example"]);
    expect(c.couper).toEqual([]);
  });

  it("la page qui relie le plus de données passe en premier, une donnée seule ne se coupe pas", () => {
    const pages = [page("https://seul.example/", ["nom"]), page(A, ["nom", "pseudo:marie98"]), page(B, ["nom", "tel:+687123456"]), page("https://tout.example/", ["nom", "pseudo:marie98", "tel:+687123456"])];
    expect(construire(matiere({ pages })).couper.map((p) => p.hote)).toEqual(["tout.example", "club.example", "forum.example"]);
  });

  it("ne garde que les données du profil", () => {
    const c = construire(matiere({ pages: [page(A, ["nom", "tel:+687000000"])] }));
    expect(c.donnees.map((d) => d.cle)).toEqual(["nom"]);
  });

  it("une ancienne page sans pseudo précisé est rattachée au seul pseudo du profil", () => {
    const pages = [page(A, [], { montre: ["Pseudo"] })];
    expect(construire(matiere({ pages })).sources[0].cles).toEqual(["pseudo:marie98"]);
    expect(construire(matiere({ pages, pseudos: ["marie98", "mex"] })).sources).toEqual([]);
  });

  it("cent pages : regroupées par domaine, vingt-quatre dessinées au plus", () => {
    const pages = Array.from({ length: 100 }, (_, i) => page(`https://s${i % 40}.site${i % 40}.example/${i}`, ["nom"]));
    const c = construire(matiere({ pages }));
    expect(c.sources).toHaveLength(40);
    const { gauche, droite } = disposer(c.sources, c.donnees);
    expect(gauche.length + droite.length).toBe(24);
  });
});
