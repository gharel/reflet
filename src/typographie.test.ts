import { describe, expect, it } from "vitest";
import { corriger } from "./typographie";

describe("typographie", () => {
  it("espaces insécables", () => {
    expect(corriger("Vraiment ? Oui : « bien »")).toBe("Vraiment ? Oui : « bien »");
    expect(corriger("https://exemple.nc:443")).toBe("https://exemple.nc:443");
  });
});
