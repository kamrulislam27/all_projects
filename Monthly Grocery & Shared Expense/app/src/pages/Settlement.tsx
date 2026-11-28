import { useMemo, useState } from "react";
import { CheckCircle2, Download, RotateCcw, Trash2, Wand2 } from "lucide-react";
import { useApp } from "../context/AppContext";
import { apiPost } from "../lib/api";
import { exportSummaryCsv } from "../lib/csv";
import { formatCents } from "../lib/money";
import { computeBalances, computeSettlements } from "../lib/settlement";
import type { Settlement } from "../lib/types";

export default function Settlement() {
  const { month, settings, members, expenses, payments, settlements, reload, toast, isAdmin } = useApp();
  const [busy, setBusy] = useState(false);

  const balances = useMemo(
    () => computeBalances(members, expenses, payments),
    [members, expenses, payments]
  );
  const monthSettlements = settlements.filter((s) => s.month === month);
  const completed = monthSettlements.filter((s) => s.status === "completed");
  const suggestions = useMemo(
    () => computeSettlements(balances, completed),
    [balances, completed]
  );
  const nameOf = (id: string) => members.find((m) => m.id === id)?.name ?? id;
  const pending = monthSettlements.filter((s) => s.status === "pending");

  const createPending = async () => {
    if (suggestions.length === 0) {
      toast("Nothing to settle — everyone is even.", "success");
      return;
    }
    setBusy(true);
    try {
      for (const t of suggestions) {
        await apiPost("createSettlement", {
          month,
          fromMemberId: t.fromMemberId,
          toMemberId: t.toMemberId,
          amountCents: t.amountCents,
        });
      }
      toast(`${suggestions.length} settlement transfer(s) created as pending.`);
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to create settlements.", "error");
    } finally {
      setBusy(false);
    }
  };

  const markComplete = async (s: Settlement) => {
    try {
      await apiPost("updateSettlement", { id: s.id, status: "completed" });
      toast(`Settlement marked completed: ${nameOf(s.fromMemberId)} → ${nameOf(s.toMemberId)}.`);
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to update settlement.", "error");
    }
  };

  const undo = async (s: Settlement) => {
    if (!window.confirm(`Undo completed settlement ${nameOf(s.fromMemberId)} → ${nameOf(s.toMemberId)} (${formatCents(s.amountCents, settings.currency)})?`)) return;
    try {
      await apiPost("updateSettlement", { id: s.id, status: "pending" });
      toast(`Settlement undone: ${nameOf(s.fromMemberId)} → ${nameOf(s.toMemberId)}.`);
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to undo settlement.", "error");
    }
  };

  const remove = async (s: Settlement) => {
    if (!window.confirm(`Delete settlement ${nameOf(s.fromMemberId)} → ${nameOf(s.toMemberId)}?`)) return;
    try {
      await apiPost("deleteSettlement", { id: s.id });
      toast("Settlement deleted.");
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to delete settlement.", "error");
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-bold text-slate-900">Settlement</h1>
        <div className="flex gap-2">
          <button className="btn btn-ghost" onClick={() => exportSummaryCsv(month, balances, monthSettlements, members, settings.currency)}>
            <Download size={14} /> Summary CSV
          </button>
          {isAdmin && (
            <button className="btn btn-primary" disabled={busy} onClick={createPending}>
              <Wand2 size={14} /> {busy ? "Creating…" : "Generate suggested transfers"}
            </button>
          )}
        </div>
      </div>

      <div className="card overflow-hidden">
        <div className="border-b border-slate-200 px-4 py-3 text-sm font-semibold text-slate-800">
          Current balances
        </div>
        <table className="w-full text-sm">
          <thead>
            <tr className="bg-slate-50 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Person</th>
              <th className="px-4 py-2 font-medium">Total Paid</th>
              <th className="px-4 py-2 font-medium">Should Pay</th>
              <th className="px-4 py-2 font-medium">Balance</th>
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
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="card overflow-hidden">
        <div className="border-b border-slate-200 px-4 py-3 text-sm font-semibold text-slate-800">
          Suggested transfers
        </div>
        {suggestions.length === 0 ? (
          <div className="px-4 py-3 text-sm text-slate-500">Everyone is settled up.</div>
        ) : (
          <table className="w-full text-sm">
            <thead>
              <tr className="bg-slate-50 text-left text-xs text-slate-500">
                <th className="px-4 py-2 font-medium">Who pays</th>
                <th className="px-4 py-2 font-medium">Who receives</th>
                <th className="px-4 py-2 font-medium">Amount</th>
              </tr>
            </thead>
            <tbody>
              {suggestions.map((t, i) => (
                <tr key={i} className="border-t border-slate-100">
                  <td className="px-4 py-2 font-medium text-slate-800">{nameOf(t.fromMemberId)}</td>
                  <td className="px-4 py-2 font-medium text-slate-800">{nameOf(t.toMemberId)}</td>
                  <td className="px-4 py-2 font-semibold text-orange-600">{formatCents(t.amountCents, settings.currency)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        <div className="px-4 py-2 text-xs text-slate-500">
          Marking a settlement completed only records the transfer — payments and expenses are never modified.
        </div>
      </div>

      <div className="card overflow-hidden">
        <div className="border-b border-slate-200 px-4 py-3 text-sm font-semibold text-slate-800">
          Settlement records this month
        </div>
        {monthSettlements.length === 0 ? (
          <div className="px-4 py-3 text-sm text-slate-500">No settlement records yet.</div>
        ) : (
          <table className="w-full text-sm">
            <thead>
              <tr className="bg-slate-50 text-left text-xs text-slate-500">
                <th className="px-4 py-2 font-medium">From</th>
                <th className="px-4 py-2 font-medium">To</th>
                <th className="px-4 py-2 font-medium">Amount</th>
                <th className="px-4 py-2 font-medium">Status</th>
                {isAdmin && <th className="px-4 py-2 font-medium">Actions</th>}
              </tr>
            </thead>
            <tbody>
              {monthSettlements.map((s) => (
                <tr key={s.id} className="border-t border-slate-100">
                  <td className="px-4 py-2 font-medium text-slate-800">{nameOf(s.fromMemberId)}</td>
                  <td className="px-4 py-2 font-medium text-slate-800">{nameOf(s.toMemberId)}</td>
                  <td className="px-4 py-2">{formatCents(s.amountCents, settings.currency)}</td>
                  <td className="px-4 py-2">
                    <span
                      className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                        s.status === "completed" ? "bg-emerald-100 text-emerald-700" : "bg-orange-100 text-orange-700"
                      }`}
                    >
                      {s.status}
                    </span>
                  </td>
                  {isAdmin && (
                    <td className="px-4 py-2">
                      <div className="flex gap-2">
                        {s.status === "pending" && (
                          <button
                            className="text-slate-500 hover:text-emerald-600"
                            onClick={() => markComplete(s)}
                            aria-label="Mark completed"
                          >
                            <CheckCircle2 size={14} />
                          </button>
                        )}
                        {s.status === "completed" && (
                          <button
                            className="text-slate-500 hover:text-orange-600"
                            onClick={() => undo(s)}
                            aria-label="Undo settlement"
                          >
                            <RotateCcw size={14} />
                          </button>
                        )}
                        <button className="text-slate-500 hover:text-red-600" onClick={() => remove(s)} aria-label="Delete">
                          <Trash2 size={14} />
                        </button>
                      </div>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {pending.length > 0 && (
          <div className="px-4 py-2 text-xs text-orange-600">
            {pending.length} transfer(s) still pending.
          </div>
        )}
      </div>
    </div>
  );
}
