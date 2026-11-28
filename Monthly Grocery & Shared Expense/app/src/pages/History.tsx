import { useEffect, useMemo, useState } from "react";
import { Download } from "lucide-react";
import { useApp } from "../context/AppContext";
import { fetchHistory } from "../lib/api";
import { currentMonthKey, formatCents, monthLabel, sumCents } from "../lib/money";
import { computeBalances } from "../lib/settlement";
import type { MonthState } from "../lib/types";

interface MonthRow {
  month: string;
  expensesCents: number;
  paymentsCents: number;
  remainingCents: number;
  paidByMember: number[];
  fairShareCents: number;
}

export default function History() {
  const { settings, toast } = useApp();
  const [year, setYear] = useState(currentMonthKey().slice(0, 4));
  const [state, setState] = useState<MonthState | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let active = true;
    setLoading(true);
    fetchHistory(year)
      .then((data) => {
        if (active) setState(data);
      })
      .catch((err) => {
        if (active) toast(err instanceof Error ? err.message : "Failed to load history.", "error");
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [year, toast]);

  const rows = useMemo<MonthRow[]>(() => {
    if (!state) return [];
    const months = new Set<string>();
    state.expenses.forEach((e) => months.add(e.month));
    state.payments.forEach((p) => months.add(p.month));
    state.settlements.forEach((s) => months.add(s.month));
    return [...months].filter(Boolean).sort((a, b) => b.localeCompare(a)).map((month) => {
      const expenses = state.expenses.filter((e) => e.month === month);
      const payments = state.payments.filter((p) => p.month === month);
      const balances = computeBalances(state.members, expenses, payments);
      return {
        month,
        expensesCents: sumCents(expenses.map((e) => e.amountCents)),
        paymentsCents: sumCents(payments.map((p) => p.amountCents)),
        remainingCents: Math.max(
          0,
          sumCents(expenses.map((e) => e.amountCents)) - sumCents(payments.map((p) => p.amountCents))
        ),
        paidByMember: state.members.map((m) => sumCents(payments.filter((p) => p.memberId === m.id).map((p) => p.amountCents))),
        fairShareCents: balances[0]?.shareCents ?? 0,
      };
    });
  }, [state]);

  const exportCsv = () => {
    if (!state) return;
    const names = state.members.map((m) => m.name);
    const header = [
      `Month`,
      `Total Expenses (${settings.currency})`,
      ...names.map((n) => `${n} Paid (${settings.currency})`),
      `Fair Share (${settings.currency})`,
      `Remaining to Contribute (${settings.currency})`,
    ];
    const lines = [
      `Year,${year}`,
      "",
      header.join(","),
      ...rows.map(
        (r) =>
          [
            r.month,
            formatCents(r.expensesCents, settings.currency),
            ...r.paidByMember.map((c) => formatCents(c, settings.currency)),
            formatCents(r.fairShareCents, settings.currency),
            formatCents(r.remainingCents, settings.currency),
          ].join(",")
      ),
    ];
    const blob = new Blob([lines.join("\r\n")], { type: "text/csv;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `history-${year}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-bold text-slate-900">History</h1>
        <div className="flex items-center gap-2">
          <input
            className="input w-24"
            type="number"
            value={year}
            onChange={(ev) => setYear(ev.target.value)}
            aria-label="Year"
          />
          <button className="btn btn-ghost" onClick={exportCsv} disabled={rows.length === 0}>
            <Download size={14} /> CSV
          </button>
        </div>
      </div>

      <div className="card overflow-hidden">
        {loading ? (
          <div className="px-4 py-6 text-center text-sm text-slate-500">Loading history…</div>
        ) : rows.length === 0 ? (
          <div className="px-4 py-6 text-center text-sm text-slate-500">No records for {year}.</div>
        ) : (
          <table className="w-full text-sm">
            <thead>
              <tr className="bg-slate-50 text-left text-xs text-slate-500">
                <th className="px-4 py-2 font-medium">Month</th>
                <th className="px-4 py-2 font-medium">Total Expenses</th>
                {(state?.members ?? []).map((m) => (
                  <th key={m.id} className="px-4 py-2 font-medium">{m.name} Paid</th>
                ))}
                <th className="px-4 py-2 font-medium">Fair Share</th>
                <th className="px-4 py-2 font-medium">Remaining</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.month} className="border-t border-slate-100">
                  <td className="px-4 py-2 font-medium text-slate-800">{monthLabel(r.month)}</td>
                  <td className="px-4 py-2">{formatCents(r.expensesCents, settings.currency)}</td>
                  {r.paidByMember.map((c, i) => (
                    <td key={i} className="px-4 py-2">{formatCents(c, settings.currency)}</td>
                  ))}
                  <td className="px-4 py-2 text-slate-600">{formatCents(r.fairShareCents, settings.currency)}</td>
                  <td className="px-4 py-2 font-semibold text-orange-600">
                    {formatCents(r.remainingCents, settings.currency)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
