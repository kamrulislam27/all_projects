import { useMemo } from "react";
import { ArrowLeftRight, Receipt, Scale, Wallet } from "lucide-react";
import { useApp } from "../context/AppContext";
import { formatDate } from "../lib/csv";
import { formatCents, monthLabel, sumCents } from "../lib/money";
import { computeBalances } from "../lib/settlement";

export default function Dashboard() {
  const { month, settings, members, expenses, payments, settlements } = useApp();
  const balances = useMemo(
    () => computeBalances(members, expenses, payments),
    [members, expenses, payments]
  );
  const totalExpenses = sumCents(expenses.map((e) => e.amountCents));
  const totalPayments = sumCents(payments.map((p) => p.amountCents));
  const remainingToContribute = Math.max(0, totalExpenses - totalPayments);
  const excess = Math.max(0, totalPayments - totalExpenses);
  const fairShare = balances[0]?.shareCents ?? 0;
  const recent = [...expenses].sort((a, b) => b.date.localeCompare(a.date)).slice(0, 5);

  return (
    <div className="flex flex-col gap-4">
      <h1 className="text-lg font-bold text-slate-900">{monthLabel(month)} overview</h1>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div className="card p-4">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-500">
            <Receipt size={14} /> Total grocery expenses
          </div>
          <div className="mt-1 text-2xl font-bold text-slate-900">{formatCents(totalExpenses, settings.currency)}</div>
        </div>
        <div className="card p-4">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-500">
            <Scale size={14} /> Fair share per person
          </div>
          <div className="mt-1 text-2xl font-bold text-slate-900">{formatCents(fairShare, settings.currency)}</div>
          <div className="mt-1 text-xs text-slate-500">Total ÷ {balances.length || 3} members</div>
        </div>
        <div className="card p-4">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-500">
            <Wallet size={14} /> Total contributions
          </div>
          <div className="mt-1 text-2xl font-bold text-slate-900">{formatCents(totalPayments, settings.currency)}</div>
        </div>
        <div className="card p-4">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-500">
            <ArrowLeftRight size={14} /> Remaining to contribute
          </div>
          <div className="mt-1 text-2xl font-bold text-orange-600">{formatCents(remainingToContribute, settings.currency)}</div>
          {excess > 0 && (
            <div className="mt-1 text-xs font-medium text-emerald-600">
              Excess contributions: {formatCents(excess, settings.currency)}
            </div>
          )}
        </div>
      </div>

      <div className="card overflow-hidden">
        <div className="border-b border-slate-200 px-4 py-3 text-sm font-semibold text-slate-800">
          Individual financial summary
        </div>
        <table className="w-full text-sm">
          <thead>
            <tr className="bg-slate-50 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Person</th>
              <th className="px-4 py-2 font-medium">Total Paid</th>
              <th className="px-4 py-2 font-medium">Should Pay</th>
              <th className="px-4 py-2 font-medium">Balance</th>
              <th className="px-4 py-2 font-medium">Status</th>
            </tr>
          </thead>
          <tbody>
            {balances.map((b) => (
              <tr key={b.memberId} className="border-t border-slate-100">
                <td className="px-4 py-2 font-medium text-slate-800">{b.name}</td>
                <td className="px-4 py-2">{formatCents(b.paidCents, settings.currency)}</td>
                <td className="px-4 py-2">{formatCents(b.shareCents, settings.currency)}</td>
                <td
                  className={`px-4 py-2 font-semibold ${
                    b.balanceCents > 0 ? "text-emerald-600" : b.balanceCents < 0 ? "text-red-600" : "text-slate-500"
                  }`}
                >
                  {formatCents(b.balanceCents, settings.currency)}
                </td>
                <td className="px-4 py-2 text-xs font-medium text-slate-600">
                  {b.balanceCents > 0 ? "To Receive" : b.balanceCents < 0 ? "To Pay" : "Balanced"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="card overflow-hidden">
        <div className="border-b border-slate-200 px-4 py-3 text-sm font-semibold text-slate-800">
          Recent expenses
        </div>
        {recent.length === 0 ? (
          <div className="px-4 py-3 text-sm text-slate-500">No expenses recorded this month.</div>
        ) : (
          <table className="w-full text-sm">
            <thead>
              <tr className="bg-slate-50 text-left text-xs text-slate-500">
                <th className="px-4 py-2 font-medium">Date</th>
                <th className="px-4 py-2 font-medium">Item</th>
                <th className="px-4 py-2 font-medium">Purchased From</th>
                <th className="px-4 py-2 font-medium">Amount</th>
              </tr>
            </thead>
            <tbody>
              {recent.map((e) => (
                <tr key={e.id} className="border-t border-slate-100">
                  <td className="px-4 py-2 text-slate-600">{formatDate(e.date)}</td>
                  <td className="px-4 py-2 font-medium text-slate-800">{e.item}</td>
                  <td className="px-4 py-2 text-slate-600">{e.purchasedFrom}</td>
                  <td className="px-4 py-2">{formatCents(e.amountCents, settings.currency)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {settlements.length > 0 && (
        <div className="card p-4 text-sm text-slate-600">
          {settlements.filter((s) => s.status === "pending").length} settlement(s) pending this month.
        </div>
      )}
    </div>
  );
}
