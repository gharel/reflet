import { describe, expect, it } from "vitest";
import { destination } from "./recherche";

describe("destination d’une saisie", () => {
  it("numéros et domaines", () => {
    expect(destination({ type: "ridet", valeur: { entreprise: "0132720", etablissement: null } })).toBe("entreprise/0132720");
    expect(destination({ type: "siret", valeur: "55210055400013" })).toBe("entreprise/55210055400013");
    expect(destination({ type: "domaine", valeur: "opt.nc" })).toBe("domaine/opt.nc");
    expect(destination({ type: "courriel", valeur: "a@b.nc" })).toBe("courriel");
    expect(destination({ type: "nom", valeur: "boulangerie" })).toBeNull();
  });
});
