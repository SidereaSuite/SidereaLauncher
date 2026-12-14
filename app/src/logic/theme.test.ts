import { describe, expect, it } from "vitest";
import { themeFor } from "./theme";

describe("themeFor", () => {
  it("is dark for a dark system and light for a light one", () => {
    expect(themeFor(true)).toBe("dark");
    expect(themeFor(false)).toBe("light");
  });
});
