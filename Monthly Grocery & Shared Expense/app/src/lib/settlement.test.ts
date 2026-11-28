import { describe, expect, it } from "vitest";
import { computeBalances, computeSettlements } from "./settlement";
import type { Member } from "./types";

const members: Member[] = [
  { id: "p1", name: "Person 1", active: true },
  { id: "p2", name: "Person 2", active: true },
  { id: "p3", name: "Person 3", active: true },
];

describe("computeBalances", () => {
  it("matches the acceptance example", () => {
    const expenses = [{ amountCents: 100000 }];
    const payments = [
      { memberId: "p1", amountCents: 40000 },
      { memberId: "p2", amountCents: 30000 },
      { memberId: "p3", amountCents: 30000 },
    ];
    const balances = computeBalances(members, expenses, payments);
    expect(balances).toEqual([
      { memberId: "p1", name: "Person 1", paidCents: 40000, shareCents: 33334, balanceCents: 6666 },
      { memberId: "p2", name: "Person 2", paidCents: 30000, shareCents: 33333, balanceCents: -3333 },
      { memberId: "p3", name: "Person 3", paidCents: 30000, shareCents: 33333, balanceCents: -3333 },
    ]);
  });
  it("ignores inactive members", () => {
    const inactive = [members[0], { id: "p2", name: "Person 2", active: false }, members[2]];
    const balances = computeBalances(inactive, [{ amountCents: 100000 }], []);
    expect(balances.map((b) => b.shareCents)).toEqual([50000, 50000]);
    expect(balances.map((b) => b.memberId)).toEqual(["p1", "p3"]);
  });
});

describe("computeSettlements", () => {
  it("greedily matches debtors to creditors for the example", () => {
    const balances = computeBalances(
      members,
      [{ amountCents: 100000 }],
      [
        { memberId: "p1", amountCents: 40000 },
        { memberId: "p2", amountCents: 30000 },
        { memberId: "p3", amountCents: 30000 },
      ]
    );
    expect(computeSettlements(balances)).toEqual([
      { fromMemberId: "p2", toMemberId: "p1", amountCents: 3333 },
      { fromMemberId: "p3", toMemberId: "p1", amountCents: 3333 },
    ]);
  });
  it("returns no transfers when balances are settled", () => {
    const balances = computeBalances(
      members,
      [{ amountCents: 300000 }],
      [
        { memberId: "p1", amountCents: 100000 },
        { memberId: "p2", amountCents: 100000 },
        { memberId: "p3", amountCents: 100000 },
      ]
    );
    expect(computeSettlements(balances)).toEqual([]);
  });
  it("handles multi-creditor splits", () => {
    const balances = computeBalances(
      members,
      [{ amountCents: 90000 }],
      [
        { memberId: "p1", amountCents: 60000 },
        { memberId: "p2", amountCents: 10000 },
        { memberId: "p3", amountCents: 20000 },
      ]
    );
    const transfers = computeSettlements(balances);
    expect(transfers).toEqual([
      { fromMemberId: "p2", toMemberId: "p1", amountCents: 20000 },
      { fromMemberId: "p3", toMemberId: "p1", amountCents: 10000 },
    ]);
  });
});
