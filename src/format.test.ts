import { describe, expect, it } from "vitest";
import { dateLocale, dateLongue, ilYa, masquerCourriel, numeroLisible, pluriel, remplir, accorder, domaine, lienCourriel, duree, resultatLisible } from "./format";

describe("format", () => {
  it("la date d’un fichier est celle de l’ordinateur, même tôt le matin", () => {
    expect(dateLocale(new Date(2026, 11, 27, 0, 5))).toBe("2026-12-27");
    expect(dateLocale(new Date(2026, 11, 27, 23, 55))).toBe("2026-12-27");
  });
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

  it("prépare un courriel, sans corps s’il est trop long", () => {
    const court = lienCourriel("contact@site.example", "Objet é", "Une\nligne");
    expect(court).toEqual({ lien: "mailto:contact@site.example?subject=Objet%20%C3%A9&body=Une%0D%0Aligne", complet: true });
    const long = lienCourriel("contact@site.example", "Objet", "é".repeat(1000));
    expect(long.complet).toBe(false);
    expect(long.lien).not.toContain("body");
  });

  it("accorde un courrier qui vise plusieurs pages", () => {
    expect(accorder("au sujet de la page suivante : x\nCette page publie")).toBe("au sujet des pages suivantes : x\nCes pages publient");
  });

  it("regroupe les sous-domaines", () => {
    const d = ["www.linkedin.com", "fr.linkedin.com", "la1ere.franceinfo.fr", "dass.gouv.nc", "shop.exemple.co.uk", "marie.blogspot.com", "exemple.nc"].map(domaine);
    expect(d).toEqual(["linkedin.com", "linkedin.com", "franceinfo.fr", "dass.gouv.nc", "exemple.co.uk", "marie.blogspot.com", "exemple.nc"]);
  });
});

describe("journal en mots", () => {
  it("dit le résultat et garde le code", () => {
    expect(resultatLisible("200")).toBe("Réussi (200)");
    expect(resultatLisible("404")).toBe("Introuvable (404)");
    expect(resultatLisible("429")).toBe("Limite atteinte (429)");
    expect(resultatLisible("503")).toBe("Panne du site (503)");
    expect(resultatLisible("délai dépassé")).toBe("Délai dépassé");
  });
  it("donne la durée en secondes", () => {
    expect(duree(412)).toBe("0,4 s");
    expect(duree(60000)).toBe("60 s");
  });
});
