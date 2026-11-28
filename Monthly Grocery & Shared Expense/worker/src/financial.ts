export interface BalanceRow {
  memberId: string;
  name: string;
  paidCents: number;
  shareCents: number;
  balanceCents: number;
}

export interface Transfer {
  fromMemberId: string;
  toMemberId: string;
  amountCents: number;
}

export function fairShares(totalCents: number, memberCount: number): number[] {
  if (memberCount <= 0) return [];
  const base = Math.floor(totalCents / memberCount);
  const remainder = totalCents - base * memberCount;
  const shares = new Array<number>(memberCount).fill(base);
  for (let i = 0; i < remainder; i++) shares[i] += 1;
  return shares;
}

export function computeBalances(
  members: { id: string; name: string }[],
  expenses: { amountCents: number }[],
  payments: { memberId: string; amountCents: number }[]
): BalanceRow[] {
  const totalCents = expenses.reduce((a, e) => a + e.amountCents, 0);
  const shares = fairShares(totalCents, members.length);
  const paidById = new Map<string, number>();
  for (const p of payments) {
    paidById.set(p.memberId, (paidById.get(p.memberId) ?? 0) + p.amountCents);
  }
  return members.map((m, i) => {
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

export function computeSettlements(balances: BalanceRow[]): Transfer[] {
  const debtors = balances
    .filter((b) => b.balanceCents < 0)
    .map((b) => ({ id: b.memberId, remaining: -b.balanceCents }))
    .sort((a, b) => b.remaining - a.remaining);
  const creditors = balances
    .filter((b) => b.balanceCents > 0)
    .map((b) => ({ id: b.memberId, remaining: b.balanceCents }))
    .sort((a, b) => b.remaining - a.remaining);

  const transfers: Transfer[] = [];
  let di = 0;
  let ci = 0;
  while (di < debtors.length && ci < creditors.length) {
    const amount = Math.min(debtors[di].remaining, creditors[ci].remaining);
    if (amount > 0) {
      transfers.push({ fromMemberId: debtors[di].id, toMemberId: creditors[ci].id, amountCents: amount });
    }
    debtors[di].remaining -= amount;
    creditors[ci].remaining -= amount;
    if (debtors[di].remaining === 0) di++;
    if (creditors[ci].remaining === 0) ci++;
  }
  return transfers;
}

export function remainingToContribute(expensesCents: number, paymentsCents: number): number {
  return Math.max(0, expensesCents - paymentsCents);
}
