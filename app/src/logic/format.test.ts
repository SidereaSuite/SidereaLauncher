import { describe, expect, it } from "vitest";
import { formatDate, formatDateTime, percent, versionWithDate } from "./format";

describe("formatDate", () => {
  it("formats the day in the language of the window", () => {
    expect(formatDate("2026-12-04T12:15:17.834Z", "de", "UTC")).toBe("04.12.2026");
    expect(formatDate("2026-12-04T12:15:17.834Z", "en", "UTC")).toBe("Dec 4, 2026");
  });

  it("answers null for no date and for a date it cannot read", () => {
    expect(formatDate(null, "en")).toBeNull();
    expect(formatDate("yesterday", "en")).toBeNull();
  });
});

describe("formatDateTime", () => {
  it("shows date and time of the last check", () => {
    expect(formatDateTime(1_765_714_320, "de", "UTC")).toBe("14.12.2025, 12:12");
  });
});

describe("versionWithDate", () => {
  it("joins version and date, and leaves out a date that is not there", () => {
    expect(versionWithDate("1.1.0", "2026-12-04T00:00:00Z", "de", "UTC")).toBe("1.1.0 · 04.12.2026");
    expect(versionWithDate("1.1.0", null, "de")).toBe("1.1.0");
  });
});

describe("percent", () => {
  it("rounds down to whole percent and caps at 100", () => {
    expect(percent(0, 200)).toBe(0);
    expect(percent(99, 200)).toBe(49);
    expect(percent(200, 200)).toBe(100);
    expect(percent(250, 200)).toBe(100);
  });

  it("is null without a usable total", () => {
    expect(percent(10, null)).toBeNull();
    expect(percent(10, 0)).toBeNull();
  });
});
