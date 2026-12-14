import { describe, expect, it } from "vitest";
import { errorMessage, toErrorInfo } from "./errors";

describe("toErrorInfo", () => {
  it("takes the code and detail the shell sends", () => {
    expect(toErrorInfo({ code: "network", detail: "timed out" })).toEqual({ code: "network", detail: "timed out" });
  });

  it("turns anything else into a failed installation, keeping the text", () => {
    expect(toErrorInfo("boom")).toEqual({ code: "install", detail: "boom" });
    expect(toErrorInfo({ code: "nonsense" })).toMatchObject({ code: "install" });
    expect(toErrorInfo(null)).toMatchObject({ code: "install" });
  });
});

describe("errorMessage", () => {
  it("speaks the language of the window and names the app where the text does", () => {
    expect(errorMessage({ code: "running", detail: "" }, "Siderea Show", "en")).toBe("Siderea Show is running. Quit it first.");
    expect(errorMessage({ code: "network", detail: "" }, "x", "de")).toBe("GitHub ist nicht erreichbar. Prüfe die Verbindung.");
  });
});
