import type { BalanceRow, Expense, Member, Payment, Settlement } from "./types";
import { formatCents } from "./money";

function esc(value: string | number): string {
  const s = String(value);
  return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

function toCsv(rows: (string | number)[][]): string {
  return rows.map((r) => r.map(esc).join(",")).join("\r\n");
}

function download(filename: string, content: string): void {
  const blob = new Blob([content], { type: "text/csv;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

export function exportExpensesCsv(month: string, expenses: Expense[], currency: string): void {
  const rows: (string | number)[][] = [
    ["Date", "Item", "Pcs", `Amount (${currency})`, "Purchased From", "Category", "Notes"],
    ...expenses.map((e) => [
      e.date,
      e.item,
      e.quantity,
      formatCents(e.amountCents, currency),
      e.purchasedFrom,
      e.category,
      e.notes,
    ]),
  ];
  download(`expenses-${month}.csv`, toCsv(rows));
}

export function exportPaymentsCsv(month: string, payments: Payment[], members: Member[], currency: string): void {
  const nameOf = (id: string) => members.find((m) => m.id === id)?.name ?? id;
  const rows: (string | number)[][] = [
    ["Date", "Person", `Amount Paid (${currency})`, "Method", "Notes"],
    ...payments.map((p) => [p.date, nameOf(p.memberId), formatCents(p.amountCents, currency), p.method, p.notes]),
  ];
  download(`payments-${month}.csv`, toCsv(rows));
}

export function exportSummaryCsv(
  month: string,
  balances: BalanceRow[],
  settlements: Settlement[],
  members: Member[],
  currency: string
): void {
  const nameOf = (id: string) => members.find((m) => m.id === id)?.name ?? id;
  const rows: (string | number)[][] = [
    ["Month", month],
    [],
    ["Person", "Total Paid", "Should Pay", "Balance"],
    ...balances.map((b) => [
      b.name,
      formatCents(b.paidCents, currency),
      formatCents(b.shareCents, currency),
      formatCents(b.balanceCents, currency),
    ]),
    [],
    ["Settlements", "From", "To", "Amount", "Status"],
    ...settlements.map((s) => [
      s.month,
      nameOf(s.fromMemberId),
      nameOf(s.toMemberId),
      formatCents(s.amountCents, currency),
      s.status,
    ]),
  ];
  download(`summary-${month}.csv`, toCsv(rows));
}

export function formatDate(iso: string): string {
  const [y, m, d] = iso.split("-");
  const names = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun",
    "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
  ];
  return `${d} ${names[Number(m) - 1]} ${y}`;
}
