export type Result<T> = { ok: true; value: T } | { ok: false; error: string };

const MONTH_RE = /^\d{4}-\d{2}$/;
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

export function isValidMonth(s: unknown): s is string {
  if (typeof s !== "string" || !MONTH_RE.test(s)) return false;
  const m = Number(s.slice(5, 7));
  return m >= 1 && m <= 12;
}

export function isValidDate(s: unknown): s is string {
  if (typeof s !== "string" || !DATE_RE.test(s)) return false;
  const dt = new Date(`${s}T00:00:00.000Z`);
  return !Number.isNaN(dt.getTime()) && dt.toISOString().slice(0, 10) === s;
}

export function deriveMonth(date: string): string {
  return date.slice(0, 7);
}

export function monthRange(month: string): { start: string; end: string } {
  return { start: `${month}-01`, end: `${month}-32` };
}

export function yearRange(year: string): { start: string; end: string } {
  return { start: `${year}-01-01`, end: `${year}-12-32` };
}

export function isValidYear(s: unknown): s is string {
  return typeof s === "string" && /^\d{4}$/.test(s);
}

export async function readJson(request: Request): Promise<Result<unknown>> {
  try {
    return { ok: true, value: await request.json() };
  } catch {
    return { ok: false, error: "Request body must be valid JSON." };
  }
}

function isObject(raw: unknown): raw is Record<string, unknown> {
  return typeof raw === "object" && raw !== null && !Array.isArray(raw);
}

function requiredString(raw: unknown, label: string, max: number): Result<string> {
  if (typeof raw !== "string" || raw.trim() === "") return { ok: false, error: `${label} is required.` };
  const v = raw.trim();
  if (v.length > max) return { ok: false, error: `${label} must be at most ${max} characters.` };
  return { ok: true, value: v };
}

function optionalString(raw: unknown, label: string, max: number): Result<string | null> {
  if (raw === undefined || raw === null || raw === "") return { ok: true, value: null };
  if (typeof raw !== "string") return { ok: false, error: `${label} must be a string.` };
  const v = raw.trim();
  if (v.length > max) return { ok: false, error: `${label} must be at most ${max} characters.` };
  return { ok: true, value: v };
}

function integerCents(raw: unknown, label: string, min: number): Result<number> {
  if (typeof raw !== "number" || !Number.isInteger(raw)) return { ok: false, error: `${label} must be an integer number of cents.` };
  if (raw < min) return { ok: false, error: `${label} must be at least ${min} cents.` };
  if (raw > 1_000_000_000) return { ok: false, error: `${label} is too large.` };
  return { ok: true, value: raw };
}

function positiveQuantity(raw: unknown): Result<number> {
  if (typeof raw !== "number" || !Number.isFinite(raw) || raw <= 0) {
    return { ok: false, error: "Quantity must be a positive number." };
  }
  if (raw > 1_000_000) return { ok: false, error: "Quantity is too large." };
  return { ok: true, value: raw };
}

export interface ExpenseInput {
  date: string;
  item: string;
  quantity: number;
  amountCents: number;
  purchasedFrom: string;
  category: string | null;
  notes: string | null;
}

export function parseExpenseBody(raw: unknown): Result<ExpenseInput> {
  if (!isObject(raw)) return { ok: false, error: "Expense payload must be an object." };
  if (!isValidDate(raw.date)) return { ok: false, error: "date must be a valid YYYY-MM-DD calendar date." };
  const item = requiredString(raw.item, "Item name", 200);
  if (!item.ok) return item;
  const quantity = positiveQuantity(raw.quantity);
  if (!quantity.ok) return quantity;
  const amount = integerCents(raw.amountCents, "amountCents", 0);
  if (!amount.ok) return amount;
  const shop = requiredString(raw.purchasedFrom, "purchasedFrom", 120);
  if (!shop.ok) return shop;
  const category = optionalString(raw.category, "category", 60);
  if (!category.ok) return category;
  const notes = optionalString(raw.notes, "notes", 1000);
  if (!notes.ok) return notes;
  return {
    ok: true,
    value: {
      date: raw.date,
      item: item.value,
      quantity: quantity.value,
      amountCents: amount.value,
      purchasedFrom: shop.value,
      category: category.value,
      notes: notes.value,
    },
  };
}

export interface PaymentInput {
  date: string;
  memberId: string;
  amountCents: number;
  method: string | null;
  notes: string | null;
}

export function parsePaymentBody(raw: unknown): Result<PaymentInput> {
  if (!isObject(raw)) return { ok: false, error: "Payment payload must be an object." };
  if (!isValidDate(raw.date)) return { ok: false, error: "date must be a valid YYYY-MM-DD calendar date." };
  const memberId = requiredString(raw.memberId, "memberId", 80);
  if (!memberId.ok) return memberId;
  const amount = integerCents(raw.amountCents, "amountCents", 1);
  if (!amount.ok) return amount;
  const method = optionalString(raw.method, "method", 60);
  if (!method.ok) return method;
  const notes = optionalString(raw.notes, "notes", 1000);
  if (!notes.ok) return notes;
  return {
    ok: true,
    value: { date: raw.date, memberId: memberId.value, amountCents: amount.value, method: method.value, notes: notes.value },
  };
}

export function parseStatus(raw: unknown): Result<"pending" | "completed"> {
  if (raw === undefined || raw === null) return { ok: true, value: "pending" };
  if (raw === "pending" || raw === "completed") return { ok: true, value: raw };
  return { ok: false, error: "status must be 'pending' or 'completed'." };
}

export interface SettlementInput {
  month: string;
  fromMemberId: string;
  toMemberId: string;
  amountCents: number;
  status: "pending" | "completed";
  settlementDate: string | null;
}

export function parseSettlementBody(raw: unknown): Result<SettlementInput> {
  if (!isObject(raw)) return { ok: false, error: "Settlement payload must be an object." };
  if (!isValidMonth(raw.month)) return { ok: false, error: "month must be a valid YYYY-MM value." };
  const from = requiredString(raw.fromMemberId, "fromMemberId", 80);
  if (!from.ok) return from;
  const to = requiredString(raw.toMemberId, "toMemberId", 80);
  if (!to.ok) return to;
  if (from.value === to.value) return { ok: false, error: "A settlement cannot transfer money to the same person." };
  const amount = integerCents(raw.amountCents, "amountCents", 1);
  if (!amount.ok) return amount;
  const status = parseStatus(raw.status);
  if (!status.ok) return { ok: false, error: "status must be 'pending' or 'completed'." };
  let settlementDate: string | null = null;
  if (raw.settlementDate !== undefined && raw.settlementDate !== null && raw.settlementDate !== "") {
    if (!isValidDate(raw.settlementDate)) return { ok: false, error: "settlementDate must be a valid YYYY-MM-DD date." };
    settlementDate = raw.settlementDate;
  }
  return {
    ok: true,
    value: { month: raw.month, fromMemberId: from.value, toMemberId: to.value, amountCents: amount.value, status: status.value, settlementDate },
  };
}

export interface MemberUpdate {
  name: string | null;
  active: boolean | null;
}

export function parseMemberUpdate(raw: unknown): Result<MemberUpdate> {
  if (!isObject(raw)) return { ok: false, error: "Member payload must be an object." };
  const name = optionalString(raw.name, "name", 80);
  if (!name.ok) return name;
  let active: boolean | null = null;
  if (raw.active !== undefined && raw.active !== null) {
    if (typeof raw.active !== "boolean") return { ok: false, error: "active must be a boolean." };
    active = raw.active;
  }
  if (name.value === null && active === null) return { ok: false, error: "Provide a name and/or active flag." };
  if (name.value === "" ) return { ok: false, error: "Member name cannot be empty." };
  return { ok: true, value: { name: name.value, active } };
}

export interface SettingsUpdate {
  currency: string | null;
  householdName: string | null;
  accountingPeriod: string | null;
  appConfig: string | null;
}

export function parseSettingsUpdate(raw: unknown): Result<SettingsUpdate> {
  if (!isObject(raw)) return { ok: false, error: "Settings payload must be an object." };
  const currency = optionalString(raw.currency, "currency", 12);
  if (!currency.ok) return currency;
  const householdName = optionalString(raw.householdName, "householdName", 80);
  if (!householdName.ok) return householdName;
  const accountingPeriod = optionalString(raw.accountingPeriod, "accountingPeriod", 60);
  if (!accountingPeriod.ok) return accountingPeriod;
  const appConfig = optionalString(raw.appConfig, "appConfig", 4000);
  if (!appConfig.ok) return appConfig;
  if (currency.value === null && householdName.value === null && accountingPeriod.value === null && appConfig.value === null) {
    return { ok: false, error: "Provide at least one setting to update." };
  }
  if (currency.value === "") return { ok: false, error: "currency cannot be empty." };
  if (householdName.value === "") return { ok: false, error: "householdName cannot be empty." };
  return { ok: true, value: { currency: currency.value, householdName: householdName.value, accountingPeriod: accountingPeriod.value, appConfig: appConfig.value } };
}

export interface ImportExpenseInput extends ExpenseInput {
  id?: string;
}

export interface ImportPaymentInput {
  date: string;
  memberId?: string;
  memberName?: string;
  amountCents: number;
  method: string | null;
  notes: string | null;
}

export interface ImportSettlementInput {
  month: string;
  fromMemberId?: string;
  fromMemberName?: string;
  toMemberId?: string;
  toMemberName?: string;
  amountCents: number;
  status: "pending" | "completed";
  settlementDate: string | null;
}

export interface ImportMemberInput {
  id?: string;
  name: string;
  active: boolean;
}

export interface ImportInput {
  members: ImportMemberInput[];
  expenses: ImportExpenseInput[];
  payments: ImportPaymentInput[];
  settlements: ImportSettlementInput[];
}

export function parseImportBody(raw: unknown): Result<ImportInput> {
  if (!isObject(raw)) return { ok: false, error: "Import payload must be an object." };
  const members: ImportMemberInput[] = [];
  if (raw.members !== undefined) {
    if (!Array.isArray(raw.members)) return { ok: false, error: "members must be an array." };
    for (const [i, m] of raw.members.entries()) {
      if (!isObject(m)) return { ok: false, error: `members[${i}] must be an object.` };
      const name = requiredString(m.name, `members[${i}].name`, 80);
      if (!name.ok) return name;
      const active = m.active === undefined ? true : m.active;
      if (typeof active !== "boolean") return { ok: false, error: `members[${i}].active must be a boolean.` };
      const id = m.id === undefined || m.id === null ? undefined : requiredString(m.id, `members[${i}].id`, 80);
      if (id && !id.ok) return id;
      members.push({ id: id ? id.value : undefined, name: name.value, active });
    }
  }
  const expenses: ImportExpenseInput[] = [];
  if (raw.expenses !== undefined) {
    if (!Array.isArray(raw.expenses)) return { ok: false, error: "expenses must be an array." };
    for (const [i, e] of raw.expenses.entries()) {
      const parsed = parseExpenseBody(e);
      if (!parsed.ok) return { ok: false, error: `expenses[${i}]: ${parsed.error}` };
      const id = isObject(e) && typeof e.id === "string" ? e.id : undefined;
      expenses.push({ ...parsed.value, id });
    }
  }
  const payments: ImportPaymentInput[] = [];
  if (raw.payments !== undefined) {
    if (!Array.isArray(raw.payments)) return { ok: false, error: "payments must be an array." };
    for (const [i, p] of raw.payments.entries()) {
      if (!isObject(p)) return { ok: false, error: `payments[${i}] must be an object.` };
      if (!isValidDate(p.date)) return { ok: false, error: `payments[${i}].date must be a valid YYYY-MM-DD date.` };
      const amount = integerCents(p.amountCents, `payments[${i}].amountCents`, 1);
      if (!amount.ok) return amount;
      const method = optionalString(p.method, `payments[${i}].method`, 60);
      if (!method.ok) return method;
      const notes = optionalString(p.notes, `payments[${i}].notes`, 1000);
      if (!notes.ok) return notes;
      const memberId = p.memberId === undefined || p.memberId === null ? undefined : requiredString(p.memberId, `payments[${i}].memberId`, 80);
      if (memberId && !memberId.ok) return memberId;
      const memberName = p.memberName === undefined || p.memberName === null ? undefined : requiredString(p.memberName, `payments[${i}].memberName`, 80);
      if (memberName && !memberName.ok) return memberName;
      if (!memberId && !memberName) return { ok: false, error: `payments[${i}] needs memberId or memberName.` };
      payments.push({
        date: p.date,
        memberId: memberId ? memberId.value : undefined,
        memberName: memberName ? memberName.value : undefined,
        amountCents: amount.value,
        method: method.value,
        notes: notes.value,
      });
    }
  }
  const settlements: ImportSettlementInput[] = [];
  if (raw.settlements !== undefined) {
    if (!Array.isArray(raw.settlements)) return { ok: false, error: "settlements must be an array." };
    for (const [i, s] of raw.settlements.entries()) {
      if (!isObject(s)) return { ok: false, error: `settlements[${i}] must be an object.` };
      if (!isValidMonth(s.month)) return { ok: false, error: `settlements[${i}].month must be a valid YYYY-MM value.` };
      const amount = integerCents(s.amountCents, `settlements[${i}].amountCents`, 1);
      if (!amount.ok) return amount;
      const fromId = s.fromMemberId === undefined || s.fromMemberId === null ? undefined : requiredString(s.fromMemberId, `settlements[${i}].fromMemberId`, 80);
      if (fromId && !fromId.ok) return fromId;
      const fromName = s.fromMemberName === undefined || s.fromMemberName === null ? undefined : requiredString(s.fromMemberName, `settlements[${i}].fromMemberName`, 80);
      if (fromName && !fromName.ok) return fromName;
      const toId = s.toMemberId === undefined || s.toMemberId === null ? undefined : requiredString(s.toMemberId, `settlements[${i}].toMemberId`, 80);
      if (toId && !toId.ok) return toId;
      const toName = s.toMemberName === undefined || s.toMemberName === null ? undefined : requiredString(s.toMemberName, `settlements[${i}].toMemberName`, 80);
      if (toName && !toName.ok) return toName;
      if (!fromId && !fromName) return { ok: false, error: `settlements[${i}] needs fromMemberId or fromMemberName.` };
      if (!toId && !toName) return { ok: false, error: `settlements[${i}] needs toMemberId or toMemberName.` };
      const status = parseStatus(s.status);
      if (!status.ok) return { ok: false, error: `settlements[${i}]: ${status.error}` };
      let settlementDate: string | null = null;
      if (s.settlementDate !== undefined && s.settlementDate !== null && s.settlementDate !== "") {
        if (!isValidDate(s.settlementDate)) return { ok: false, error: `settlements[${i}].settlementDate must be a valid YYYY-MM-DD date.` };
        settlementDate = s.settlementDate;
      }
      settlements.push({
        month: s.month,
        fromMemberId: fromId ? fromId.value : undefined,
        fromMemberName: fromName ? fromName.value : undefined,
        toMemberId: toId ? toId.value : undefined,
        toMemberName: toName ? toName.value : undefined,
        amountCents: amount.value,
        status: status.value,
        settlementDate,
      });
    }
  }
  if (members.length === 0 && expenses.length === 0 && payments.length === 0 && settlements.length === 0) {
    return { ok: false, error: "Import payload contains no records." };
  }
  return { ok: true, value: { members, expenses, payments, settlements } };
}
