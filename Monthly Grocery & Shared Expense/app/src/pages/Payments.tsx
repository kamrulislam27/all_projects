import { useState } from "react";
import { Pencil, Plus, Trash2, Download } from "lucide-react";
import { useApp } from "../context/AppContext";
import { apiPost } from "../lib/api";
import { exportPaymentsCsv, formatDate } from "../lib/csv";
import { formatCents, parseAmountToCents, todayIso } from "../lib/money";
import type { Payment } from "../lib/types";

const METHODS = ["Cash", "Bank Transfer", "PayNow", "GrabPay", "Other"];

interface FormState {
  id: string | null;
  date: string;
  memberId: string;
  amount: string;
  method: string;
  notes: string;
}

const emptyForm = (memberId: string): FormState => ({
  id: null,
  date: todayIso(),
  memberId,
  amount: "",
  method: "Cash",
  notes: "",
});

export default function Payments() {
  const { month, settings, members, payments, reload, toast, isAdmin } = useApp();
  const [open, setOpen] = useState(false);
  const [form, setForm] = useState<FormState>(emptyForm(members[0]?.id ?? ""));
  const [busy, setBusy] = useState(false);
  const [personFilter, setPersonFilter] = useState("all");

  const sorted = [...payments].sort((a, b) => b.date.localeCompare(a.date));
  const visible = sorted.filter((p) => personFilter === "all" || p.memberId === personFilter);
  const nameOf = (id: string) => members.find((m) => m.id === id)?.name ?? id;

  const openAdd = () => {
    setForm(emptyForm(members[0]?.id ?? ""));
    setOpen(true);
  };
  const openEdit = (p: Payment) => {
    setForm({
      id: p.id,
      date: p.date,
      memberId: p.memberId,
      amount: String(p.amountCents / 100),
      method: p.method,
      notes: p.notes,
    });
    setOpen(true);
  };

  const save = async () => {
    const amountCents = parseAmountToCents(form.amount);
    if (amountCents === null || amountCents <= 0) {
      toast("Enter a valid positive amount.", "error");
      return;
    }
    if (!form.memberId) {
      toast("Select a person.", "error");
      return;
    }
    const payload = {
      date: form.date,
      memberId: form.memberId,
      amountCents,
      method: form.method,
      notes: form.notes.trim(),
    };
    setBusy(true);
    try {
      await apiPost(form.id ? "updatePayment" : "addPayment", form.id ? { id: form.id, ...payload } : payload);
      toast(form.id ? "Payment updated." : "Payment recorded.");
      setOpen(false);
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to save payment.", "error");
    } finally {
      setBusy(false);
    }
  };

  const remove = async (p: Payment) => {
    if (!window.confirm(`Delete ${nameOf(p.memberId)}'s payment of ${formatCents(p.amountCents, settings.currency)}?`)) return;
    try {
      await apiPost("deletePayment", { id: p.id });
      toast("Payment deleted.");
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to delete payment.", "error");
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-bold text-slate-900">Payments</h1>
        <div className="flex gap-2">
          <button className="btn btn-ghost" onClick={() => exportPaymentsCsv(month, visible, members, settings.currency)}>
            <Download size={14} /> CSV
          </button>
          {isAdmin && (
            <button className="btn btn-primary" onClick={openAdd}>
              <Plus size={14} /> Record payment
            </button>
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <select className="input max-w-44" value={personFilter} onChange={(ev) => setPersonFilter(ev.target.value)} aria-label="Filter by person">
          <option value="all">All people</option>
          {members.map((m) => (
            <option key={m.id} value={m.id}>{m.name}</option>
          ))}
        </select>
        <span className="text-xs text-slate-500">{visible.length} of {payments.length} shown</span>
      </div>

      <div className="card overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="bg-slate-50 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Date</th>
              <th className="px-4 py-2 font-medium">Person</th>
              <th className="px-4 py-2 font-medium">Amount Paid</th>
              <th className="px-4 py-2 font-medium">Method</th>
              {isAdmin && <th className="px-4 py-2 font-medium">Actions</th>}
            </tr>
          </thead>
          <tbody>
            {visible.length === 0 && (
              <tr>
                <td colSpan={isAdmin ? 5 : 4} className="px-4 py-6 text-center text-slate-500">
                  No payments recorded this month.
                </td>
              </tr>
            )}
            {visible.map((p) => (
              <tr key={p.id} className="border-t border-slate-100">
                <td className="px-4 py-2 text-slate-600">{formatDate(p.date)}</td>
                <td className="px-4 py-2 font-medium text-slate-800">
                  {nameOf(p.memberId)}
                  {p.notes && <div className="text-xs font-normal text-slate-500">{p.notes}</div>}
                </td>
                <td className="px-4 py-2">{formatCents(p.amountCents, settings.currency)}</td>
                <td className="px-4 py-2 text-slate-600">{p.method}</td>
                {isAdmin && (
                  <td className="px-4 py-2">
                    <div className="flex gap-2">
                      <button className="text-slate-500 hover:text-blue-600" onClick={() => openEdit(p)} aria-label="Edit">
                        <Pencil size={14} />
                      </button>
                      <button className="text-slate-500 hover:text-red-600" onClick={() => remove(p)} aria-label="Delete">
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </td>
                )}
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr className="border-t border-slate-200 bg-slate-50">
              <td className="px-4 py-2 font-semibold text-slate-800" colSpan={2}>
                Total contributed
              </td>
              <td className="px-4 py-2 font-bold text-slate-900">
                {formatCents(visible.reduce((a, p) => a + p.amountCents, 0), settings.currency)}
              </td>
              <td colSpan={isAdmin ? 2 : 1} />
            </tr>
          </tfoot>
        </table>
      </div>

      {open && (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-slate-900/40 p-4">
          <div className="card w-full max-w-md p-5">
            <div className="mb-4 text-sm font-semibold text-slate-800">
              {form.id ? "Edit payment" : "Record payment"}
            </div>
            <div className="flex flex-col gap-3">
              <div className="grid grid-cols-2 gap-3">
                <label className="text-xs font-medium text-slate-600">
                  Date
                  <input className="input mt-1" type="date" value={form.date} onChange={(ev) => setForm({ ...form, date: ev.target.value })} />
                </label>
                <label className="text-xs font-medium text-slate-600">
                  Person
                  <select className="input mt-1" value={form.memberId} onChange={(ev) => setForm({ ...form, memberId: ev.target.value })}>
                    {members.map((m) => (
                      <option key={m.id} value={m.id}>{m.name}</option>
                    ))}
                  </select>
                </label>
              </div>
              <label className="text-xs font-medium text-slate-600">
                Amount paid ({settings.currency})
                <input className="input mt-1" value={form.amount} onChange={(ev) => setForm({ ...form, amount: ev.target.value })} />
              </label>
              <label className="text-xs font-medium text-slate-600">
                Method
                <select className="input mt-1" value={form.method} onChange={(ev) => setForm({ ...form, method: ev.target.value })}>
                  {METHODS.map((m) => (
                    <option key={m}>{m}</option>
                  ))}
                </select>
              </label>
              <label className="text-xs font-medium text-slate-600">
                Notes
                <textarea className="input mt-1" rows={2} value={form.notes} onChange={(ev) => setForm({ ...form, notes: ev.target.value })} />
              </label>
            </div>
            <div className="mt-4 flex justify-end gap-2">
              <button className="btn btn-ghost" onClick={() => setOpen(false)}>Cancel</button>
              <button className="btn btn-primary" disabled={busy} onClick={save}>
                {busy ? "Saving…" : "Save"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
