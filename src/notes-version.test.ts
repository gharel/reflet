import { expect, test } from "vitest";
import { NOTES } from "./notes-version";

test("les notes de version commencent par la version du projet", () => {
  expect(NOTES[0].version).toBe(__VERSION__);
});

test("les notes de version : huit nouveautés au plus, dix versions précédentes au plus", () => {
  expect(NOTES.length).toBeLessThanOrEqual(11);
  for (const n of NOTES) expect(n.points.length).toBeGreaterThan(0);
  for (const n of NOTES) expect(n.points.length).toBeLessThanOrEqual(8);
});
