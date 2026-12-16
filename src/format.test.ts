import { describe, expect, it } from "vitest";
import { dateLongue, ilYa, masquerCourriel, numeroLisible, pluriel, remplir } from "./format";

describe("format", () => {
  it("dates", () => {
    expect(dateLongue("2026-12-01")).toBe("1er décembre 2026");
    expect(dateLongue("2024-06")).toBe("juin 2024");
    expect(dateLongue("2024")).toBe("2024");
    expect(dateLongue("2026-03-15T10:00:00")).toBe("15 mars 2026");
    expect(ilYa("2026-12-14", new Date(2026, 11, 15))).toBe("hier");
    expect(ilYa("2026-12-15", new Date(2026, 11, 15))).toBe("aujourd’hui");
    expect(ilYa("2020-12-15", new Date(2026, 11, 15))).toBe("il y a 6 ans");
  });
  it("numéros", () => {
    expect(numeroLisible("0132720")).toBe("0 132 720");
    expect(numeroLisible("552100554")).toBe("552 100 554");
  });
  it("pluriel", () => {
    expect(pluriel(1, "fuite", "fuites")).toBe("1 fuite");
    expect(pluriel(1200, "fuite", "fuites")).toBe("1 200 fuites");
  });
  it("modèles", () => {
    expect(remplir("Bonjour, je suis {nom}. Page : {adresse_page}. {inconnu}", { nom: "Marie", adresse_page: "https://x.nc" }))
      .toBe("Bonjour, je suis Marie. Page : https://x.nc. {inconnu}");
  });
  it("courriel masqué", () => {
    expect(masquerCourriel("marie@exemple.nc")).toBe("m•••@exemple.nc");
  });
});
