import { describe, expect, it } from "vitest";
import { concerne, etatDe } from "./hygiene";

const f = { id: "fb", titre: "", services: ["facebook"], risque: "", geste: "", chemin: "", lien: "", verifie: "" };

describe("hygiène", () => {
  it("filtre par service", () => {
    expect(concerne(f, ["google"])).toBe(false);
    expect(concerne({ ...f, services: [] }, [])).toBe(true);
  });
  it("état par défaut", () => {
    expect(etatDe(f, { etats: {}, services: [] })).toBe("sans-objet");
    expect(etatDe(f, { etats: {}, services: ["facebook"] })).toBe("a-faire");
    expect(etatDe(f, { etats: { fb: { etat: "fait", le: "" } }, services: [] })).toBe("fait");
  });
});
