import { describe, expect, it } from "vitest";
import { ICONS } from "./icons";

const numbers = (d: string): number[] => (d.match(/-?\d*\.?\d+/g) ?? []).map(Number);
const count = (d: string, command: string): number => d.split(command).length - 1;

describe("settings symbol", () => {
  const [outline, hole, ...rest] = ICONS.settings;

  it("is one closed outline and a hole, nothing else", () => {
    expect(rest).toEqual([]);
    expect(outline).toMatch(/z$/);
    expect(hole).toMatch(/z$/);
  });

  it("has eight teeth: a gear, not the rays of a sun", () => {
    // Each tooth is a flat top with two flanks: four corners; the root between two teeth is an arc.
    expect(count(outline, "L")).toBeGreaterThanOrEqual(24);
    expect(count(outline, "A")).toBe(8);
  });

  it("stays inside the 16 grid with room for the stroke", () => {
    const all = ICONS.settings.flatMap(numbers).filter((n) => n !== 0);
    expect(Math.min(...all)).toBeGreaterThanOrEqual(0.75);
    expect(Math.max(...all)).toBeLessThanOrEqual(15.25);
  });
});
