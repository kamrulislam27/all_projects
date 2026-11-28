import type { BalanceRow, Member, Settlement } from "./types";
import { sumCents } from "./money";

export interface ShareResult {
  shares: number[];
  totalCents: number;
}

export function fairShares(totalCents: number, memberCount: number): ShareResult {
  if (memberCount <= 0) return { shares: [], totalCents };
  const base = Math.floor(totalCents / memberCount);
  const remainder = totalCents - base * memberCount;
  const shares = new Array<number>(memberCount).fill(base);
  for (let i = 0; i < remainder; i++) shares[i] += 1;
  return { shares, totalCents };
}

export function computeBalances(
  members: Member[],
  expenses: { amountCents: number }[],
  payments: { memberId: string; amountCents: number }[]
): BalanceRow[] {
  const active = members.filter((m) => m.active);
  const totalCents = sumCents(expenses.map((e) => e.amountCents));
  const { shares } = fairShares(totalCents, active.length);
  const paidById = new Map<string, number>();
  for (const p of payments) {
    paidById.set(p.memberId, (paidById.get(p.memberId) ?? 0) + p.amountCents);
  }
  return active.map((m, i) => {
    const paidCents = paidById.get(m.id) ?? 0;
    const shareCents = shares[i];
    return {
      memberId: m.id,
      name: m.name,
      paidCents,
      shareCents,
      balanceCents: paidCents - shareCents,
    };
  });
}

export interface Transfer {
  fromMemberId: string;
  toMemberId: string;
  amountCents: number;
}

export function computeSettlements(balances: BalanceRow[], completed: Settlement[] = []): Transfer[] {
  const effective = balances.map((b) => {
    let balanceCents = b.balanceCents;
    for (const s of completed) {
      if (s.status !== "completed") continue;
      if (s.fromMemberId === b.memberId) balanceCents += s.amountCents;
      if (s.toMemberId === b.memberId) balanceCents -= s.amountCents;
    }
    return { ...b, balanceCents };
  });
  const debtors = effective
    .filter((b) => b.balanceCents < 0)
    .map((b) => ({ id: b.memberId, remaining: -b.balanceCents }))
    .sort((a, b) => b.remaining - a.remaining);
  const creditors = effective
    .filter((b) => b.balanceCents > 0)
    .map((b) => ({ id: b.memberId, remaining: b.balanceCents }))
    .sort((a, b) => b.remaining - a.remaining);

  const transfers: Transfer[] = [];
  let di = 0;
  let ci = 0;
  while (di < debtors.length && ci < creditors.length) {
    const amount = Math.min(debtors[di].remaining, creditors[ci].remaining);
    if (amount > 0) {
      transfers.push({
        fromMemberId: debtors[di].id,
        toMemberId: creditors[ci].id,
        amountCents: amount,
      });
    }
    debtors[di].remaining -= amount;
    creditors[ci].remaining -= amount;
    if (debtors[di].remaining === 0) di++;
    if (creditors[ci].remaining === 0) ci++;
  }
  return transfers;
}
