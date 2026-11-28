import type { D1Database } from "@cloudflare/workers-types";

export type Row = Record<string, unknown>;

export interface HouseholdRow {
  id: string;
  name: string;
  currency: string;
  created_at: string;
}

export interface MemberRow {
  id: string;
  household_id: string;
  name: string;
  is_active: number;
  created_at: string;
  updated_at: string;
}

export interface ExpenseRow {
  id: string;
  household_id: string;
  purchase_date: string;
  item_name: string;
  quantity: number;
  amount_minor: number;
  purchased_from: string;
  category: string | null;
  notes: string | null;
  created_at: string;
  updated_at: string;
}

export interface PaymentRow {
  id: string;
  household_id: string;
  member_id: string;
  payment_date: string;
  amount_minor: number;
  payment_method: string | null;
  notes: string | null;
  created_at: string;
  updated_at: string;
}

export interface SettlementRow {
  id: string;
  household_id: string;
  month: string;
  from_member_id: string;
  to_member_id: string;
  amount_minor: number;
  status: string;
  settlement_date: string | null;
  created_at: string;
  updated_at: string;
}

export interface ApiMember {
  id: string;
  name: string;
  active: boolean;
}

export interface ApiExpense {
  id: string;
  date: string;
  month: string;
  item: string;
  quantity: number;
  amountCents: number;
  purchasedFrom: string;
  category: string;
  notes: string;
  createdAt: string;
}

export interface ApiPayment {
  id: string;
  date: string;
  month: string;
  memberId: string;
  amountCents: number;
  method: string;
  notes: string;
  createdAt: string;
}

export interface ApiSettlement {
  id: string;
  month: string;
  fromMemberId: string;
  toMemberId: string;
  amountCents: number;
  status: "pending" | "completed";
  settlementDate: string;
}

export interface SettingsData {
  currency: string;
  householdName: string;
  accountingPeriod: string;
  appConfig: string;
}

export function nowIso(): string {
  return new Date().toISOString();
}

function toStr(v: unknown, fallback = ""): string {
  return v === null || v === undefined ? fallback : String(v);
}

function toNum(v: unknown): number {
  return typeof v === "number" ? v : Number(v ?? 0);
}

export function mapMember(row: MemberRow): ApiMember {
  return { id: row.id, name: row.name, active: Number(row.is_active) === 1 };
}

export function mapExpense(row: ExpenseRow): ApiExpense {
  return {
    id: row.id,
    date: row.purchase_date,
    month: row.purchase_date.slice(0, 7),
    item: row.item_name,
    quantity: row.quantity,
    amountCents: row.amount_minor,
    purchasedFrom: row.purchased_from,
    category: toStr(row.category),
    notes: toStr(row.notes),
    createdAt: row.created_at,
  };
}

export function mapPayment(row: PaymentRow): ApiPayment {
  return {
    id: row.id,
    date: row.payment_date,
    month: row.payment_date.slice(0, 7),
    memberId: row.member_id,
    amountCents: row.amount_minor,
    method: toStr(row.payment_method),
    notes: toStr(row.notes),
    createdAt: row.created_at,
  };
}

export function mapSettlement(row: SettlementRow): ApiSettlement {
  return {
    id: row.id,
    month: row.month,
    fromMemberId: row.from_member_id,
    toMemberId: row.to_member_id,
    amountCents: row.amount_minor,
    status: row.status === "completed" ? "completed" : "pending",
    settlementDate: toStr(row.settlement_date),
  };
}

export async function selectAll<T>(db: D1Database, sql: string, params: unknown[]): Promise<T[]> {
  const res = await db.prepare(sql).bind(...params).all();
  return (res.results ?? []) as unknown as T[];
}

export async function selectFirst<T>(db: D1Database, sql: string, params: unknown[]): Promise<T | null> {
  const res = await db.prepare(sql).bind(...params).all();
  const first = res.results?.[0];
  return first === undefined ? null : (first as unknown as T);
}

export async function exec(db: D1Database, sql: string, params: unknown[]): Promise<void> {
  await db.prepare(sql).bind(...params).run();
}

export async function getHousehold(db: D1Database, householdId: string): Promise<HouseholdRow | null> {
  return selectFirst<HouseholdRow>(db, "SELECT id, name, currency, created_at FROM households WHERE id = ?", [householdId]);
}

export async function loadMembers(db: D1Database, householdId: string): Promise<MemberRow[]> {
  return selectAll<MemberRow>(
    db,
    "SELECT id, household_id, name, is_active, created_at, updated_at FROM members WHERE household_id = ? ORDER BY created_at ASC, id ASC",
    [householdId]
  );
}

export async function loadSettings(db: D1Database, householdId: string): Promise<SettingsData> {
  const household = await getHousehold(db, householdId);
  const rows = await selectAll<{ setting_key: string; setting_value: string }>(
    db,
    "SELECT setting_key, setting_value FROM settings WHERE household_id = ?",
    [householdId]
  );
  const map = new Map(rows.map((r) => [r.setting_key, r.setting_value]));
  return {
    currency: household?.currency ?? "CNY",
    householdName: household?.name ?? "My Household",
    accountingPeriod: map.get("accountingPeriod") ?? "calendar month",
    appConfig: map.get("appConfig") ?? "{}",
  };
}

export async function memberExists(db: D1Database, householdId: string, memberId: string): Promise<boolean> {
  const row = await selectFirst<{ id: string }>(
    db,
    "SELECT id FROM members WHERE id = ? AND household_id = ?",
    [memberId, householdId]
  );
  return row !== null;
}

export async function loadMonthExpenses(db: D1Database, householdId: string, month: string): Promise<ExpenseRow[]> {
  return selectAll<ExpenseRow>(
    db,
    "SELECT id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at FROM expenses WHERE household_id = ? AND purchase_date BETWEEN ? AND ? ORDER BY purchase_date DESC, created_at DESC",
    [householdId, `${month}-01`, `${month}-32`]
  );
}

export async function loadAllExpenses(db: D1Database, householdId: string): Promise<ExpenseRow[]> {
  return selectAll<ExpenseRow>(
    db,
    "SELECT id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at FROM expenses WHERE household_id = ? ORDER BY purchase_date DESC, created_at DESC",
    [householdId]
  );
}

export async function loadYearExpenses(db: D1Database, householdId: string, year: string): Promise<ExpenseRow[]> {
  return selectAll<ExpenseRow>(
    db,
    "SELECT id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at FROM expenses WHERE household_id = ? AND purchase_date BETWEEN ? AND ? ORDER BY purchase_date DESC, created_at DESC",
    [householdId, `${year}-01-01`, `${year}-12-32`]
  );
}

export async function loadMonthPayments(db: D1Database, householdId: string, month: string): Promise<PaymentRow[]> {
  return selectAll<PaymentRow>(
    db,
    "SELECT id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at FROM payments WHERE household_id = ? AND payment_date BETWEEN ? AND ? ORDER BY payment_date DESC, created_at DESC",
    [householdId, `${month}-01`, `${month}-32`]
  );
}

export async function loadAllPayments(db: D1Database, householdId: string): Promise<PaymentRow[]> {
  return selectAll<PaymentRow>(
    db,
    "SELECT id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at FROM payments WHERE household_id = ? ORDER BY payment_date DESC, created_at DESC",
    [householdId]
  );
}

export async function loadYearPayments(db: D1Database, householdId: string, year: string): Promise<PaymentRow[]> {
  return selectAll<PaymentRow>(
    db,
    "SELECT id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at FROM payments WHERE household_id = ? AND payment_date BETWEEN ? AND ? ORDER BY payment_date DESC, created_at DESC",
    [householdId, `${year}-01-01`, `${year}-12-32`]
  );
}

export async function loadMonthSettlements(db: D1Database, householdId: string, month: string): Promise<SettlementRow[]> {
  return selectAll<SettlementRow>(
    db,
    "SELECT id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at FROM settlements WHERE household_id = ? AND month = ? ORDER BY created_at DESC",
    [householdId, month]
  );
}

export async function loadAllSettlements(db: D1Database, householdId: string): Promise<SettlementRow[]> {
  return selectAll<SettlementRow>(
    db,
    "SELECT id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at FROM settlements WHERE household_id = ? ORDER BY month DESC, created_at DESC",
    [householdId]
  );
}

export async function loadYearSettlements(db: D1Database, householdId: string, year: string): Promise<SettlementRow[]> {
  return selectAll<SettlementRow>(
    db,
    "SELECT id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at FROM settlements WHERE household_id = ? AND month BETWEEN ? AND ? ORDER BY created_at DESC",
    [householdId, `${year}-01`, `${year}-12`]
  );
}

export async function invalidatePendingSettlements(db: D1Database, householdId: string, month: string): Promise<void> {
  await exec(db, "DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'", [householdId, month]);
}

export async function countPendingSettlements(db: D1Database, householdId: string, month: string): Promise<number> {
  const row = await selectFirst<{ n: number }>(
    db,
    "SELECT COUNT(*) AS n FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'",
    [householdId, month]
  );
  return row ? toNum(row.n) : 0;
}

export interface ShopStat {
  name: string;
  count: number;
  amountCents: number;
}

export async function shopStats(db: D1Database, householdId: string, month: string | null): Promise<ShopStat[]> {
  const rows = await selectAll<{ purchased_from: string; n: number; total: number }>(
    db,
    month
      ? "SELECT purchased_from, COUNT(*) AS n, SUM(amount_minor) AS total FROM expenses WHERE household_id = ? AND purchase_date BETWEEN ? AND ? GROUP BY purchased_from ORDER BY total DESC, n DESC, purchased_from ASC"
      : "SELECT purchased_from, COUNT(*) AS n, SUM(amount_minor) AS total FROM expenses WHERE household_id = ? GROUP BY purchased_from ORDER BY total DESC, n DESC, purchased_from ASC",
    month ? [householdId, `${month}-01`, `${month}-32`] : [householdId]
  );
  return rows.map((r) => ({ name: r.purchased_from, count: toNum(r.n), amountCents: toNum(r.total) }));
}
