import { describe, expect, it } from "vitest";
import { fairShares } from "./settlement";
import { formatCents, parseAmountToCents, shiftMonth } from "./money";

describe("parseAmountToCents", () => {
  it("parses plain decimal amounts", () => {
    expect(parseAmountToCents("10")).toBe(1000);
    expect(parseAmountToCents("10.5")).toBe(1050);
    expect(parseAmountToCents("10.55")).toBe(1055);
  });
  it("rejects invalid input", () => {
    expect(parseAmountToCents("")).toBeNull();
    expect(parseAmountToCents("abc")).toBeNull();
    expect(parseAmountToCents("1.234")).toBeNull();
    expect(parseAmountToCents("1.2345")).toBeNull();
  });
  it("accepts thousands separators", () => {
    expect(parseAmountToCents("1,000.50")).toBe(100050);
  });
});

describe("formatCents", () => {
  it("formats positive amounts", () => {
    expect(formatCents(100050, "¥")).toBe("¥1,000.50");
    expect(formatCents(33334, "¥")).toBe("¥333.34");
  });
  it("formats negative balances", () => {
    expect(formatCents(-66667, "¥")).toBe("-¥666.67");
  });
});

describe("fairShares", () => {
  it("keeps whole amounts equal", () => {
    expect(fairShares(300000, 3).shares).toEqual([100000, 100000, 100000]);
  });
  it("gives the first members the leftover cents", () => {
    expect(fairShares(100000, 3).shares).toEqual([33334, 33333, 33333]);
    expect(fairShares(100001, 3).shares).toEqual([33334, 33334, 33333]);
  });
  it("returns empty for zero members", () => {
    expect(fairShares(100, 0).shares).toEqual([]);
  });
});

describe("shiftMonth", () => {
  it("wraps across year boundaries", () => {
    expect(shiftMonth("2026-01", -1)).toBe("2025-12");
    expect(shiftMonth("2026-12", 1)).toBe("2027-01");
    expect(shiftMonth("2026-06", 3)).toBe("2026-09");
  });
});
