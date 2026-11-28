import { useMemo, useState } from "react";
import { Pencil, Plus, Trash2, Download } from "lucide-react";
import { useApp } from "../context/AppContext";
import { apiPost } from "../lib/api";
import { exportExpensesCsv, formatDate } from "../lib/csv";
import { formatCents, parseAmountToCents, todayIso } from "../lib/money";
import type { Expense } from "../lib/types";

const CATEGORIES = ["Rice", "Vegetables", "Meat", "Fish", "Eggs", "Dairy", "Snacks", "Household", "Other"];

interface FormState {
  id: string | null;
  date: string;
  item: string;
  quantity: string;
  amount: string;
  purchasedFrom: string;
  category: string;
  notes: string;
}

const emptyForm = (): FormState => ({
  id: null,
  date: todayIso(),
  item: "",
  quantity: "1",
  amount: "",
  purchasedFrom: "",
  category: "Other",
  notes: "",
});

export default function Expenses() {
  const { month, settings, expenses, reload, toast, isAdmin } = useApp();
  const [open, setOpen] = useState(false);
  const [form, setForm] = useState<FormState>(emptyForm());
  const [busy, setBusy] = useState(false);
  const [search, setSearch] = useState("");
  const [shopFilter, setShopFilter] = useState("all");
  const [sort, setSort] = useState<"date" | "amount">("date");

  const shops = useMemo(() => [...new Set(expenses.map((e) => e.purchasedFrom))].sort(), [expenses]);
  const sorted = useMemo(() => {
    const list = [...expenses].sort((a, b) =>
      sort === "amount" ? b.amountCents - a.amountCents : b.date.localeCompare(a.date)
    );
    const q = search.trim().toLowerCase();
    return list.filter(
      (e) =>
        (shopFilter === "all" || e.purchasedFrom === shopFilter) &&
        (q === "" || e.item.toLowerCase().includes(q) || e.purchasedFrom.toLowerCase().includes(q))
    );
  }, [expenses, sort, shopFilter, search]);

  const openAdd = () => {
    setForm(emptyForm());
    setOpen(true);
  };
  const openEdit = (e: Expense) => {
    setForm({
      id: e.id,
      date: e.date,
      item: e.item,
      quantity: String(e.quantity),
      amount: String(e.amountCents / 100),
      purchasedFrom: e.purchasedFrom,
      category: e.category,
      notes: e.notes,
    });
    setOpen(true);
  };

  const save = async () => {
    const amountCents = parseAmountToCents(form.amount);
    if (amountCents === null || amountCents <= 0) {
      toast("Enter a valid positive amount.", "error");
      return;
    }
    if (!form.item.trim()) {
      toast("Item name is required.", "error");
      return;
    }
    const qty = Math.max(0, Number(form.quantity) || 0);
    const payload = {
      date: form.date,
      item: form.item.trim(),
      quantity: qty,
      amountCents,
      purchasedFrom: form.purchasedFrom.trim(),
      category: form.category,
      notes: form.notes.trim(),
    };
    setBusy(true);
    try {
      await apiPost(form.id ? "updateExpense" : "addExpense", form.id ? { id: form.id, ...payload } : payload);
      toast(form.id ? "Expense updated." : "Expense added.");
      setOpen(false);
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to save expense.", "error");
    } finally {
      setBusy(false);
    }
  };

  const remove = async (e: Expense) => {
    if (!window.confirm(`Delete "${e.item}" (${formatCents(e.amountCents, settings.currency)})?`)) return;
    try {
      await apiPost("deleteExpense", { id: e.id });
      toast("Expense deleted.");
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to delete expense.", "error");
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between">
        <h1 className="text-lg font-bold text-slate-900">Grocery expenses</h1>
        <div className="flex gap-2">
          <button className="btn btn-ghost" onClick={() => exportExpensesCsv(month, sorted, settings.currency)}>
            <Download size={14} /> CSV
          </button>
          {isAdmin && (
            <button className="btn btn-primary" onClick={openAdd}>
              <Plus size={14} /> Add expense
            </button>
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <input
          className="input max-w-52"
          placeholder="Search items or shops…"
          value={search}
          onChange={(ev) => setSearch(ev.target.value)}
        />
        <select className="input max-w-44" value={shopFilter} onChange={(ev) => setShopFilter(ev.target.value)} aria-label="Filter by shop">
          <option value="all">All shops</option>
          {shops.map((s) => (
            <option key={s} value={s}>{s}</option>
          ))}
        </select>
        <select className="input max-w-40" value={sort} onChange={(ev) => setSort(ev.target.value as "date" | "amount")} aria-label="Sort">
          <option value="date">Sort: date</option>
          <option value="amount">Sort: amount</option>
        </select>
        <span className="text-xs text-slate-500">{sorted.length} of {expenses.length} shown</span>
      </div>

      <div className="card overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="bg-slate-50 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Date</th>
              <th className="px-4 py-2 font-medium">Item</th>
              <th className="px-4 py-2 font-medium">Pcs</th>
              <th className="px-4 py-2 font-medium">Amount</th>
              <th className="px-4 py-2 font-medium">Purchased From</th>
              <th className="px-4 py-2 font-medium">Category</th>
              {isAdmin && <th className="px-4 py-2 font-medium">Actions</th>}
            </tr>
          </thead>
          <tbody>
            {sorted.length === 0 && (
              <tr>
                <td colSpan={isAdmin ? 7 : 6} className="px-4 py-6 text-center text-slate-500">
                  No expenses recorded this month.
                </td>
              </tr>
            )}
            {sorted.map((e) => (
              <tr key={e.id} className="border-t border-slate-100">
                <td className="px-4 py-2 text-slate-600">{formatDate(e.date)}</td>
                <td className="px-4 py-2 font-medium text-slate-800">
                  {e.item}
                  {e.notes && <div className="text-xs font-normal text-slate-500">{e.notes}</div>}
                </td>
                <td className="px-4 py-2 text-slate-600">{e.quantity}</td>
                <td className="px-4 py-2">{formatCents(e.amountCents, settings.currency)}</td>
                <td className="px-4 py-2 text-slate-600">{e.purchasedFrom}</td>
                <td className="px-4 py-2 text-slate-600">{e.category}</td>
                {isAdmin && (
                  <td className="px-4 py-2">
                    <div className="flex gap-2">
                      <button className="text-slate-500 hover:text-blue-600" onClick={() => openEdit(e)} aria-label="Edit">
                        <Pencil size={14} />
                      </button>
                      <button className="text-slate-500 hover:text-red-600" onClick={() => remove(e)} aria-label="Delete">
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
              <td className="px-4 py-2 font-semibold text-slate-800" colSpan={3}>
                Total
              </td>
              <td className="px-4 py-2 font-bold text-slate-900">
                {formatCents(sorted.reduce((a, e) => a + e.amountCents, 0), settings.currency)}
              </td>
              <td colSpan={isAdmin ? 3 : 2} />
            </tr>
          </tfoot>
        </table>
      </div>

      {open && (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-slate-900/40 p-4">
          <div className="card w-full max-w-md p-5">
            <div className="mb-4 text-sm font-semibold text-slate-800">
              {form.id ? "Edit expense" : "Add expense"}
            </div>
            <div className="flex flex-col gap-3">
              <div className="grid grid-cols-2 gap-3">
                <label className="text-xs font-medium text-slate-600">
                  Date
                  <input className="input mt-1" type="date" value={form.date} onChange={(ev) => setForm({ ...form, date: ev.target.value })} />
                </label>
                <label className="text-xs font-medium text-slate-600">
                  Quantity (pcs)
                  <input className="input mt-1" type="number" min="0" value={form.quantity} onChange={(ev) => setForm({ ...form, quantity: ev.target.value })} />
                </label>
              </div>
              <label className="text-xs font-medium text-slate-600">
                Item
                <input className="input mt-1" value={form.item} onChange={(ev) => setForm({ ...form, item: ev.target.value })} />
              </label>
              <label className="text-xs font-medium text-slate-600">
                Amount ({settings.currency})
                <input className="input mt-1" value={form.amount} onChange={(ev) => setForm({ ...form, amount: ev.target.value })} />
              </label>
              <div className="grid grid-cols-2 gap-3">
                <label className="text-xs font-medium text-slate-600">
                  Purchased from
                  <input className="input mt-1" value={form.purchasedFrom} list="shop-suggestions" onChange={(ev) => setForm({ ...form, purchasedFrom: ev.target.value })} />
                  <datalist id="shop-suggestions">
                    {shops.map((s) => (
                      <option key={s} value={s} />
                    ))}
                  </datalist>
                </label>
                <label className="text-xs font-medium text-slate-600">
                  Category
                  <select className="input mt-1" value={form.category} onChange={(ev) => setForm({ ...form, category: ev.target.value })}>
                    {CATEGORIES.map((c) => (
                      <option key={c}>{c}</option>
                    ))}
                  </select>
                </label>
              </div>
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
