import { useEffect, useMemo, useState } from "react";
import { Bar, BarChart, Cell, Pie, PieChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { useApp } from "../context/AppContext";
import { fetchHistory } from "../lib/api";
import { currentMonthKey, formatCents, monthLabel, sumCents } from "../lib/money";
import type { MonthState } from "../lib/types";

const COLORS = ["#2563eb", "#f59e0b", "#10b981", "#ef4444", "#8b5cf6", "#06b6d4", "#84cc16", "#fb7185"];

export default function Analytics() {
  const { settings, expenses, payments, members, month, toast } = useApp();
  const [year, setYear] = useState(currentMonthKey().slice(0, 4));
  const [history, setHistory] = useState<MonthState | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let active = true;
    setLoading(true);
    fetchHistory(year)
      .then((data) => {
        if (active) setHistory(data);
      })
      .catch((err) => {
        if (active) toast(err instanceof Error ? err.message : "Failed to load analytics.", "error");
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [year, toast]);

  const monthlyBars = useMemo(() => {
    if (!history) return [];
    const months = new Set<string>();
    history.expenses.forEach((e) => months.add(e.month));
    return [...months].sort().map((month) => ({
      month,
      label: monthLabel(month),
      expensesCents: sumCents(history.expenses.filter((e) => e.month === month).map((e) => e.amountCents)),
    }));
  }, [history]);

  const categoryPie = useMemo(() => {
    const totals = new Map<string, number>();
    expenses.forEach((e) => totals.set(e.category, (totals.get(e.category) ?? 0) + e.amountCents));
    return [...totals.entries()]
      .sort((a, b) => b[1] - a[1])
      .map(([category, amountCents]) => ({ name: category || "Other", value: amountCents }));
  }, [expenses]);

  const paymentPie = useMemo(() => {
    const totals = new Map<string, number>();
    payments.forEach((p) => totals.set(p.memberId, (totals.get(p.memberId) ?? 0) + p.amountCents));
    return [...totals.entries()]
      .sort((a, b) => b[1] - a[1])
      .map(([memberId, amountCents]) => ({
        name: members.find((m) => m.id === memberId)?.name ?? memberId,
        value: amountCents,
      }));
  }, [payments, members]);

  const shopStats = useMemo(() => {
    const map = new Map<string, { count: number; cents: number }>();
    expenses.forEach((e) => {
      const s = map.get(e.purchasedFrom) ?? { count: 0, cents: 0 };
      s.count += 1;
      s.cents += e.amountCents;
      map.set(e.purchasedFrom, s);
    });
    return [...map.entries()]
      .map(([name, v]) => ({ name, count: v.count, amountCents: v.cents }))
      .sort((a, b) => b.amountCents - a.amountCents || b.count - a.count);
  }, [expenses]);
  const topShop = shopStats[0] ?? null;
  const mostFrequentShop = [...shopStats].sort((a, b) => b.count - a.count)[0] ?? null;

  const yearShopStats = useMemo(() => {
    if (!history) return [];
    const map = new Map<string, number>();
    history.expenses.forEach((e) => map.set(e.purchasedFrom, (map.get(e.purchasedFrom) ?? 0) + e.amountCents));
    return [...map.entries()]
      .map(([name, amountCents]) => ({ name, amountCents }))
      .sort((a, b) => b.amountCents - a.amountCents);
  }, [history]);

  const tooltipFormatter = (value: unknown) => formatCents(Number(value ?? 0), settings.currency);

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-bold text-slate-900">Analytics</h1>
        <input
          className="input w-24"
          type="number"
          value={year}
          onChange={(ev) => setYear(ev.target.value)}
          aria-label="Year"
        />
      </div>

      <div className="card p-4">
        <div className="mb-3 text-sm font-semibold text-slate-800">Monthly expenses ({year})</div>
        {loading ? (
          <div className="py-10 text-center text-sm text-slate-500">Loading…</div>
        ) : monthlyBars.length === 0 ? (
          <div className="py-10 text-center text-sm text-slate-500">No expense data for {year}.</div>
        ) : (
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={monthlyBars}>
                <XAxis dataKey="label" tick fontSize={12} />
                <YAxis tickFormatter={(v: number) => formatCents(v, settings.currency)} fontSize={12} />
                <Tooltip formatter={tooltipFormatter} />
                <Bar dataKey="expensesCents" fill="#2563eb" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        )}
      </div>

      <div className="card p-4">
        <div className="mb-3 flex items-center justify-between gap-3">
          <div className="text-sm font-semibold text-slate-800">Shop spending ({monthLabel(month)})</div>
          {topShop && (
            <div className="text-xs text-slate-500">
              Top spend: <span className="font-medium text-slate-700">{topShop.name}</span>
              {mostFrequentShop && <> · Most frequent: <span className="font-medium text-slate-700">{mostFrequentShop.name}</span></>}
            </div>
          )}
        </div>
        {shopStats.length === 0 ? (
          <div className="py-10 text-center text-sm text-slate-500">No purchases this month.</div>
        ) : (
          <>
            <div className="h-56">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={shopStats}>
                  <XAxis dataKey="name" tick fontSize={12} />
                  <YAxis tickFormatter={(v: number) => formatCents(v, settings.currency)} fontSize={12} />
                  <Tooltip formatter={tooltipFormatter} />
                  <Bar dataKey="amountCents" fill="#f59e0b" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
            <div className="mt-2 overflow-hidden">
              <table className="w-full text-sm">
                <thead>
                  <tr className="bg-slate-50 text-left text-xs text-slate-500">
                    <th className="px-4 py-2 font-medium">Shop</th>
                    <th className="px-4 py-2 font-medium">Purchases</th>
                    <th className="px-4 py-2 font-medium">Total spent</th>
                  </tr>
                </thead>
                <tbody>
                  {shopStats.map((s) => (
                    <tr key={s.name} className="border-t border-slate-100">
                      <td className="px-4 py-2 font-medium text-slate-800">{s.name}</td>
                      <td className="px-4 py-2 text-slate-600">{s.count}</td>
                      <td className="px-4 py-2">{formatCents(s.amountCents, settings.currency)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </>
        )}
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <div className="card p-4">
          <div className="mb-3 text-sm font-semibold text-slate-800">Expenses by category</div>
          {categoryPie.length === 0 ? (
            <div className="py-10 text-center text-sm text-slate-500">No expenses this month.</div>
          ) : (
            <div className="h-56">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie data={categoryPie} dataKey="value" nameKey="name" outerRadius={90} label>
                    {categoryPie.map((entry, i) => (
                      <Cell key={entry.name} fill={COLORS[i % COLORS.length]} />
                    ))}
                  </Pie>
                  <Tooltip formatter={tooltipFormatter} />
                </PieChart>
              </ResponsiveContainer>
            </div>
          )}
        </div>

        <div className="card p-4">
          <div className="mb-3 text-sm font-semibold text-slate-800">Contributions by person</div>
          {paymentPie.length === 0 ? (
            <div className="py-10 text-center text-sm text-slate-500">No payments this month.</div>
          ) : (
            <div className="h-56">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie data={paymentPie} dataKey="value" nameKey="name" outerRadius={90} label>
                    {paymentPie.map((entry, i) => (
                      <Cell key={entry.name} fill={COLORS[i % COLORS.length]} />
                    ))}
                  </Pie>
                  <Tooltip formatter={tooltipFormatter} />
                </PieChart>
              </ResponsiveContainer>
            </div>
          )}
        </div>
      </div>

      <div className="card p-4">
        <div className="mb-3 text-sm font-semibold text-slate-800">Shop spending across {year}</div>
        {loading ? (
          <div className="py-10 text-center text-sm text-slate-500">Loading…</div>
        ) : yearShopStats.length === 0 ? (
          <div className="py-10 text-center text-sm text-slate-500">No purchase data for {year}.</div>
        ) : (
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={yearShopStats}>
                <XAxis dataKey="name" tick fontSize={12} />
                <YAxis tickFormatter={(v: number) => formatCents(v, settings.currency)} fontSize={12} />
                <Tooltip formatter={tooltipFormatter} />
                <Bar dataKey="amountCents" fill="#10b981" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        )}
      </div>
    </div>
  );
}
