import { Hono } from "hono";
import type { D1PreparedStatement, ExecutionContext, ExportedHandler } from "@cloudflare/workers-types";
import type { Env } from "./env";
import { fail, ok } from "./errors";
import { adminLoginHandler, authMiddleware, authStatusHandler, loginHandler, logoutHandler } from "./auth";
import {
  countPendingSettlements,
  exec,
  getHousehold,
  invalidatePendingSettlements,
  loadAllExpenses,
  loadAllPayments,
  loadAllSettlements,
  loadMembers,
  loadMonthExpenses,
  loadMonthPayments,
  loadMonthSettlements,
  loadSettings,
  loadYearExpenses,
  loadYearPayments,
  loadYearSettlements,
  mapExpense,
  mapMember,
  mapPayment,
  mapSettlement,
  memberExists,
  nowIso,
  selectFirst,
  shopStats,
  type ExpenseRow,
  type PaymentRow,
  type SettlementRow,
} from "./db";
import { computeBalances, computeSettlements, fairShares, remainingToContribute } from "./financial";
import {
  deriveMonth,
  isValidMonth,
  isValidYear,
  parseExpenseBody,
  parseImportBody,
  parseMemberUpdate,
  parsePaymentBody,
  parseSettingsUpdate,
  parseSettlementBody,
  readJson,
} from "./validation";

type App = Hono<{ Bindings: Env; Variables: { householdId: string } }>;

const app: App = new Hono<{ Bindings: Env; Variables: { householdId: string } }>();

app.use("*", async (c, next) => {
  const origin = c.req.raw.headers.get("origin");
  const allowed = c.env.CORS_ORIGIN ? c.env.CORS_ORIGIN.split(",").map((s) => s.trim()) : [];
  if (origin && allowed.includes(origin)) {
    if (c.req.method === "OPTIONS") {
      return new Response(null, {
        status: 204,
        headers: {
          "access-control-allow-origin": origin,
          "access-control-allow-methods": "GET, POST, PUT, PATCH, DELETE, OPTIONS",
          "access-control-allow-headers": "authorization, content-type",
          "access-control-max-age": "600",
          vary: "origin",
        },
      });
    }
    await next();
    c.res.headers.set("access-control-allow-origin", origin);
    c.res.headers.append("vary", "origin");
    return;
  }
  await next();
});

app.get("/api/health", (c) => ok(c, { status: "ok" }));
app.post("/api/auth/login", loginHandler);
app.post("/api/auth/admin/login", adminLoginHandler);
app.post("/api/auth/logout", logoutHandler);
app.get("/api/auth/status", authStatusHandler);

app.use("/api/*", authMiddleware());

app.use("/api/*", async (c, next) => {
  const householdId = c.env.HOUSEHOLD_ID ?? "household-main";
  const household = await getHousehold(c.env.DB, householdId);
  if (!household) {
    return fail(c, `Household "${householdId}" was not found in the D1 database. Apply migrations and check the HOUSEHOLD_ID var.`, 500);
  }
  c.set("householdId", householdId);
  await next();
});

function householdId(c: { get: (k: "householdId") => string }): string {
  return c.get("householdId");
}

app.get("/api/household", async (c) => {
  const household = householdId(c);
  const members = (await loadMembers(c.env.DB, household)).map(mapMember);
  const settings = await loadSettings(c.env.DB, household);
  return ok(c, { household: { id: household, name: settings.householdName, currency: settings.currency }, members, settings });
});

app.get("/api/members", async (c) => {
  const members = (await loadMembers(c.env.DB, householdId(c))).map(mapMember);
  return ok(c, { members });
});

app.put("/api/members/:id", async (c) => {
  const household = householdId(c);
  const memberId = c.req.param("id");
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const update = parseMemberUpdate(parsed.value);
  if (!update.ok) return fail(c, update.error);

  const row = await selectFirst<{ id: string; is_active: number; name: string; created_at: string }>(
    c.env.DB,
    "SELECT id, is_active, name, created_at FROM members WHERE id = ? AND household_id = ?",
    [memberId, household]
  );
  if (!row) return fail(c, "Member not found.", 404);

  if (update.value.active === false && Number(row.is_active) === 1) {
    const remaining = await selectFirst<{ n: number }>(
      c.env.DB,
      "SELECT COUNT(*) AS n FROM members WHERE household_id = ? AND is_active = 1 AND id != ?",
      [household, memberId]
    );
    if (!remaining || Number(remaining.n) === 0) {
      return fail(c, "At least one active member is required.");
    }
  }

  if (update.value.name !== null) {
    await exec(c.env.DB, "UPDATE members SET name = ?, updated_at = ? WHERE id = ? AND household_id = ?", [
      update.value.name,
      nowIso(),
      memberId,
      household,
    ]);
  }
  if (update.value.active !== null) {
    await exec(c.env.DB, "UPDATE members SET is_active = ?, updated_at = ? WHERE id = ? AND household_id = ?", [
      update.value.active ? 1 : 0,
      nowIso(),
      memberId,
      household,
    ]);
  }
  const updated = await selectFirst<{ id: string; name: string; is_active: number }>(
    c.env.DB,
    "SELECT id, name, is_active FROM members WHERE id = ? AND household_id = ?",
    [memberId, household]
  );
  return ok(c, { member: mapMember({ id: updated!.id, household_id: household, name: updated!.name, is_active: updated!.is_active, created_at: row.created_at, updated_at: nowIso() }) });
});

app.get("/api/expenses", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (month === undefined) return ok(c, { expenses: (await loadAllExpenses(c.env.DB, household)).map(mapExpense) });
  if (!isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  const expenses = (await loadMonthExpenses(c.env.DB, household, month)).map(mapExpense);
  return ok(c, { month, expenses });
});

app.post("/api/expenses", async (c) => {
  const household = householdId(c);
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parseExpenseBody(parsed.value);
  if (!input.ok) return fail(c, input.error);

  const id = crypto.randomUUID();
  const ts = nowIso();
  const month = deriveMonth(input.value.date);
  await c.env.DB.batch([
    c.env.DB.prepare(
      "INSERT INTO expenses (id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    ).bind(id, household, input.value.date, input.value.item, input.value.quantity, input.value.amountCents, input.value.purchasedFrom, input.value.category, input.value.notes, ts, ts),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, month),
  ]);
  return ok(c, { expense: mapExpense({ id, household_id: household, purchase_date: input.value.date, item_name: input.value.item, quantity: input.value.quantity, amount_minor: input.value.amountCents, purchased_from: input.value.purchasedFrom, category: input.value.category, notes: input.value.notes, created_at: ts, updated_at: ts }) }, 201);
});

app.put("/api/expenses/:id", async (c) => {
  const household = householdId(c);
  const expenseId = c.req.param("id");
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parseExpenseBody(parsed.value);
  if (!input.ok) return fail(c, input.error);

  const existing = await selectFirst<ExpenseRow>(
    c.env.DB,
    "SELECT id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at FROM expenses WHERE id = ? AND household_id = ?",
    [expenseId, household]
  );
  if (!existing) return fail(c, "Expense not found.", 404);

  const newMonth = deriveMonth(input.value.date);
  const oldMonth = existing.purchase_date.slice(0, 7);
  const ts = nowIso();
  const statements = [
    c.env.DB.prepare(
      "UPDATE expenses SET purchase_date = ?, item_name = ?, quantity = ?, amount_minor = ?, purchased_from = ?, category = ?, notes = ?, updated_at = ? WHERE id = ? AND household_id = ?"
    ).bind(input.value.date, input.value.item, input.value.quantity, input.value.amountCents, input.value.purchasedFrom, input.value.category, input.value.notes, ts, expenseId, household),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, oldMonth),
  ];
  if (newMonth !== oldMonth) {
    statements.push(c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, newMonth));
  }
  await c.env.DB.batch(statements);
  const updated = await selectFirst<ExpenseRow>(
    c.env.DB,
    "SELECT id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at FROM expenses WHERE id = ? AND household_id = ?",
    [expenseId, household]
  );
  return ok(c, { expense: mapExpense(updated!) });
});

app.delete("/api/expenses/:id", async (c) => {
  const household = householdId(c);
  const expenseId = c.req.param("id");
  const existing = await selectFirst<{ id: string; purchase_date: string }>(
    c.env.DB,
    "SELECT id, purchase_date FROM expenses WHERE id = ? AND household_id = ?",
    [expenseId, household]
  );
  if (!existing) return fail(c, "Expense not found.", 404);
  await c.env.DB.batch([
    c.env.DB.prepare("DELETE FROM expenses WHERE id = ? AND household_id = ?").bind(expenseId, household),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, existing.purchase_date.slice(0, 7)),
  ]);
  return ok(c, { deleted: expenseId });
});

app.get("/api/payments", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (month === undefined) return ok(c, { payments: (await loadAllPayments(c.env.DB, household)).map(mapPayment) });
  if (!isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  return ok(c, { month, payments: (await loadMonthPayments(c.env.DB, household, month)).map(mapPayment) });
});

app.post("/api/payments", async (c) => {
  const household = householdId(c);
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parsePaymentBody(parsed.value);
  if (!input.ok) return fail(c, input.error);
  if (!(await memberExists(c.env.DB, household, input.value.memberId))) {
    return fail(c, "Unknown memberId for this household.");
  }

  const id = crypto.randomUUID();
  const ts = nowIso();
  const month = deriveMonth(input.value.date);
  await c.env.DB.batch([
    c.env.DB.prepare(
      "INSERT INTO payments (id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
    ).bind(id, household, input.value.memberId, input.value.date, input.value.amountCents, input.value.method, input.value.notes, ts, ts),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, month),
  ]);
  return ok(c, { payment: mapPayment({ id, household_id: household, member_id: input.value.memberId, payment_date: input.value.date, amount_minor: input.value.amountCents, payment_method: input.value.method, notes: input.value.notes, created_at: ts, updated_at: ts }) }, 201);
});

app.put("/api/payments/:id", async (c) => {
  const household = householdId(c);
  const paymentId = c.req.param("id");
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parsePaymentBody(parsed.value);
  if (!input.ok) return fail(c, input.error);
  if (!(await memberExists(c.env.DB, household, input.value.memberId))) {
    return fail(c, "Unknown memberId for this household.");
  }

  const existing = await selectFirst<PaymentRow>(
    c.env.DB,
    "SELECT id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at FROM payments WHERE id = ? AND household_id = ?",
    [paymentId, household]
  );
  if (!existing) return fail(c, "Payment not found.", 404);

  const newMonth = deriveMonth(input.value.date);
  const oldMonth = existing.payment_date.slice(0, 7);
  const ts = nowIso();
  const statements = [
    c.env.DB.prepare(
      "UPDATE payments SET member_id = ?, payment_date = ?, amount_minor = ?, payment_method = ?, notes = ?, updated_at = ? WHERE id = ? AND household_id = ?"
    ).bind(input.value.memberId, input.value.date, input.value.amountCents, input.value.method, input.value.notes, ts, paymentId, household),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, oldMonth),
  ];
  if (newMonth !== oldMonth) {
    statements.push(c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, newMonth));
  }
  await c.env.DB.batch(statements);
  const updated = await selectFirst<PaymentRow>(
    c.env.DB,
    "SELECT id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at FROM payments WHERE id = ? AND household_id = ?",
    [paymentId, household]
  );
  return ok(c, { payment: mapPayment(updated!) });
});

app.delete("/api/payments/:id", async (c) => {
  const household = householdId(c);
  const paymentId = c.req.param("id");
  const existing = await selectFirst<{ id: string; payment_date: string }>(
    c.env.DB,
    "SELECT id, payment_date FROM payments WHERE id = ? AND household_id = ?",
    [paymentId, household]
  );
  if (!existing) return fail(c, "Payment not found.", 404);
  await c.env.DB.batch([
    c.env.DB.prepare("DELETE FROM payments WHERE id = ? AND household_id = ?").bind(paymentId, household),
    c.env.DB.prepare("DELETE FROM settlements WHERE household_id = ? AND month = ? AND status = 'pending'").bind(household, existing.payment_date.slice(0, 7)),
  ]);
  return ok(c, { deleted: paymentId });
});

app.get("/api/dashboard", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (!isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");

  const active = (await loadMembers(c.env.DB, household)).filter((m) => Number(m.is_active) === 1).map((m) => ({ id: m.id, name: m.name }));
  const expenses = await loadMonthExpenses(c.env.DB, household, month);
  const payments = await loadMonthPayments(c.env.DB, household, month);

  const totalExpensesCents = expenses.reduce((a, e) => a + e.amount_minor, 0);
  const totalPaymentsCents = payments.reduce((a, p) => a + p.amount_minor, 0);
  const shares = fairShares(totalExpensesCents, active.length);
  const balances = computeBalances(
    active,
    expenses.map((e) => ({ amountCents: e.amount_minor })),
    payments.map((p) => ({ memberId: p.member_id, amountCents: p.amount_minor }))
  );
  const completed = (await loadMonthSettlements(c.env.DB, household, month)).filter((s) => s.status === "completed");
  const effectiveBalances = balances.map((b) => {
    let balance = b.balanceCents;
    for (const s of completed) {
      if (s.from_member_id === b.memberId) balance += s.amount_minor;
      if (s.to_member_id === b.memberId) balance -= s.amount_minor;
    }
    return { ...b, balanceCents: balance };
  });
  const transfers = computeSettlements(effectiveBalances);
  const balanced = totalPaymentsCents >= totalExpensesCents && effectiveBalances.every((b) => b.balanceCents === 0);
  return ok(c, {
    month,
    totalExpensesCents,
    fairSharesCents: shares,
    totalPaymentsCents,
    remainingCents: remainingToContribute(totalExpensesCents, totalPaymentsCents),
    balances,
    transfers,
    balanced,
    pendingSettlements: await countPendingSettlements(c.env.DB, household, month),
  });
});

app.get("/api/settlements", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (month === undefined) return ok(c, { settlements: (await loadAllSettlements(c.env.DB, household)).map(mapSettlement) });
  if (!isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  return ok(c, { month, settlements: (await loadMonthSettlements(c.env.DB, household, month)).map(mapSettlement) });
});

app.post("/api/settlements", async (c) => {
  const household = householdId(c);
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parseSettlementBody(parsed.value);
  if (!input.ok) return fail(c, input.error);
  if (!(await memberExists(c.env.DB, household, input.value.fromMemberId))) return fail(c, "Unknown fromMemberId for this household.");
  if (!(await memberExists(c.env.DB, household, input.value.toMemberId))) return fail(c, "Unknown toMemberId for this household.");

  const id = crypto.randomUUID();
  const ts = nowIso();
  const settlementDate = input.value.status === "completed" ? (input.value.settlementDate ?? ts.slice(0, 10)) : input.value.settlementDate;
  await exec(
    c.env.DB,
    "INSERT INTO settlements (id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    [id, household, input.value.month, input.value.fromMemberId, input.value.toMemberId, input.value.amountCents, input.value.status, settlementDate, ts, ts]
  );
  return ok(c, { settlement: mapSettlement({ id, household_id: household, month: input.value.month, from_member_id: input.value.fromMemberId, to_member_id: input.value.toMemberId, amount_minor: input.value.amountCents, status: input.value.status, settlement_date: settlementDate, created_at: ts, updated_at: ts }) }, 201);
});

app.patch("/api/settlements/:id", async (c) => {
  const household = householdId(c);
  const settlementId = c.req.param("id");
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const body = parsed.value as { status?: unknown; settlementDate?: unknown };
  if (body.status !== "completed" && body.status !== "pending") {
    return fail(c, "status must be 'completed' or 'pending'.");
  }
  const existing = await selectFirst<SettlementRow>(
    c.env.DB,
    "SELECT id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at FROM settlements WHERE id = ? AND household_id = ?",
    [settlementId, household]
  );
  if (!existing) return fail(c, "Settlement not found.", 404);

  let settlementDate: string | null = null;
  if (body.status === "completed") {
    settlementDate = typeof body.settlementDate === "string" && body.settlementDate !== "" ? body.settlementDate : nowIso().slice(0, 10);
  }
  await exec(
    c.env.DB,
    "UPDATE settlements SET status = ?, settlement_date = ?, updated_at = ? WHERE id = ? AND household_id = ?",
    [body.status, settlementDate, nowIso(), settlementId, household]
  );
  const updated = await selectFirst<SettlementRow>(
    c.env.DB,
    "SELECT id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at FROM settlements WHERE id = ? AND household_id = ?",
    [settlementId, household]
  );
  return ok(c, { settlement: mapSettlement(updated!) });
});

app.delete("/api/settlements/:id", async (c) => {
  const household = householdId(c);
  const settlementId = c.req.param("id");
  const existing = await selectFirst<{ id: string }>(
    c.env.DB,
    "SELECT id FROM settlements WHERE id = ? AND household_id = ?",
    [settlementId, household]
  );
  if (!existing) return fail(c, "Settlement not found.", 404);
  await exec(c.env.DB, "DELETE FROM settlements WHERE id = ? AND household_id = ?", [settlementId, household]);
  return ok(c, { deleted: settlementId });
});

app.get("/api/analytics/shops", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (month !== undefined && !isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  const shops = await shopStats(c.env.DB, household, month ?? null);
  return ok(c, { month: month ?? null, shops, topShop: shops[0]?.name ?? null });
});

app.get("/api/analytics/history", async (c) => {
  const household = householdId(c);
  const year = c.req.query("year");
  if (!isValidYear(year)) return fail(c, "year must be a 4-digit year.");
  const members = (await loadMembers(c.env.DB, household)).map(mapMember);
  const settings = await loadSettings(c.env.DB, household);
  const expenses = (await loadYearExpenses(c.env.DB, household, year)).map(mapExpense);
  const payments = (await loadYearPayments(c.env.DB, household, year)).map(mapPayment);
  const settlements = (await loadYearSettlements(c.env.DB, household, year)).map(mapSettlement);
  return ok(c, { year, members, settings, expenses, payments, settlements });
});

app.get("/api/month", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (!isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  const members = (await loadMembers(c.env.DB, household)).map(mapMember);
  const settings = await loadSettings(c.env.DB, household);
  const expenses = (await loadMonthExpenses(c.env.DB, household, month)).map(mapExpense);
  const payments = (await loadMonthPayments(c.env.DB, household, month)).map(mapPayment);
  const settlements = (await loadMonthSettlements(c.env.DB, household, month)).map(mapSettlement);
  return ok(c, { month, members, settings, expenses, payments, settlements });
});

app.get("/api/settings", async (c) => {
  const settings = await loadSettings(c.env.DB, householdId(c));
  return ok(c, { settings });
});

app.put("/api/settings", async (c) => {
  const household = householdId(c);
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const update = parseSettingsUpdate(parsed.value);
  if (!update.ok) return fail(c, update.error);

  if (update.value.householdName !== null || update.value.currency !== null) {
    const current = await getHousehold(c.env.DB, household);
    await exec(
      c.env.DB,
      "UPDATE households SET name = ?, currency = ? WHERE id = ?",
      [update.value.householdName ?? current!.name, update.value.currency ?? current!.currency, household]
    );
  }
  if (update.value.accountingPeriod !== null) {
    await exec(
      c.env.DB,
      "INSERT INTO settings (id, household_id, setting_key, setting_value, updated_at) VALUES (?, ?, 'accountingPeriod', ?, ?) ON CONFLICT (household_id, setting_key) DO UPDATE SET setting_value = excluded.setting_value, updated_at = excluded.updated_at",
      [crypto.randomUUID(), household, update.value.accountingPeriod, nowIso()]
    );
  }
  if (update.value.appConfig !== null) {
    await exec(
      c.env.DB,
      "INSERT INTO settings (id, household_id, setting_key, setting_value, updated_at) VALUES (?, ?, 'appConfig', ?, ?) ON CONFLICT (household_id, setting_key) DO UPDATE SET setting_value = excluded.setting_value, updated_at = excluded.updated_at",
      [crypto.randomUUID(), household, update.value.appConfig, nowIso()]
    );
  }
  return ok(c, { settings: await loadSettings(c.env.DB, household) });
});

app.get("/api/export", async (c) => {
  const household = householdId(c);
  const month = c.req.query("month");
  if (month !== undefined && !isValidMonth(month)) return fail(c, "month must be a valid YYYY-MM value.");
  const members = (await loadMembers(c.env.DB, household)).map(mapMember);
  const settings = await loadSettings(c.env.DB, household);
  const expenses = (month ? await loadMonthExpenses(c.env.DB, household, month) : await loadAllExpenses(c.env.DB, household)).map(mapExpense);
  const payments = (month ? await loadMonthPayments(c.env.DB, household, month) : await loadAllPayments(c.env.DB, household)).map(mapPayment);
  const settlements = (month ? await loadMonthSettlements(c.env.DB, household, month) : await loadAllSettlements(c.env.DB, household)).map(mapSettlement);
  return ok(c, { month: month ?? null, members, settings, expenses, payments, settlements });
});

app.post("/api/import", async (c) => {
  const household = householdId(c);
  const parsed = await readJson(c.req.raw);
  if (!parsed.ok) return fail(c, parsed.error);
  const input = parseImportBody(parsed.value);
  if (!input.ok) return fail(c, input.error);

  const members = await loadMembers(c.env.DB, household);
  const byId = new Map(members.map((m) => [m.id, m]));
  const byName = new Map(members.map((m) => [m.name.toLowerCase(), m]));

  const statements: Parameters<Env["DB"]["batch"]>[0] = [];
  let memberCount = 0;

  for (const m of input.value.members) {
    if (m.id) {
      if (!byId.has(m.id)) return fail(c, `members: unknown id ${m.id}.`);
      statements.push(
        c.env.DB.prepare("UPDATE members SET name = ?, is_active = ?, updated_at = ? WHERE id = ? AND household_id = ?")
          .bind(m.name, m.active ? 1 : 0, nowIso(), m.id, household)
      );
      byId.set(m.id, { ...byId.get(m.id)!, name: m.name, is_active: m.active ? 1 : 0 });
      byName.set(m.name.toLowerCase(), byId.get(m.id)!);
      memberCount++;
    } else if (byName.has(m.name.toLowerCase())) {
      const existing = byName.get(m.name.toLowerCase())!;
      statements.push(
        c.env.DB.prepare("UPDATE members SET name = ?, is_active = ?, updated_at = ? WHERE id = ? AND household_id = ?")
          .bind(m.name, m.active ? 1 : 0, nowIso(), existing.id, household)
      );
      memberCount++;
    } else {
      const id = crypto.randomUUID();
      const ts = nowIso();
      statements.push(
        c.env.DB.prepare("INSERT INTO members (id, household_id, name, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)")
          .bind(id, household, m.name, m.active ? 1 : 0, ts, ts)
      );
      byId.set(id, { id, household_id: household, name: m.name, is_active: m.active ? 1 : 0, created_at: ts, updated_at: ts });
      byName.set(m.name.toLowerCase(), byId.get(id)!);
      memberCount++;
    }
  }

  const resolveMember = (id: string | undefined, name: string | undefined, label: string): string | null => {
    if (id) return byId.has(id) ? id : null;
    if (name) {
      const m = byName.get(name.toLowerCase());
      return m ? m.id : null;
    }
    return null;
  };

  let expenseCount = 0;
  for (const e of input.value.expenses) {
    const id = e.id ?? crypto.randomUUID();
    const ts = nowIso();
    statements.push(
      c.env.DB.prepare(
        "INSERT INTO expenses (id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
      ).bind(id, household, e.date, e.item, e.quantity, e.amountCents, e.purchasedFrom, e.category, e.notes, ts, ts)
    );
    expenseCount++;
  }

  let paymentCount = 0;
  for (const p of input.value.payments) {
    const memberId = resolveMember(p.memberId, p.memberName, "payment");
    if (!memberId) return fail(c, `payments: unknown member reference (use memberId or memberName matching an existing member).`);
    const id = crypto.randomUUID();
    const ts = nowIso();
    statements.push(
      c.env.DB.prepare(
        "INSERT INTO payments (id, household_id, member_id, payment_date, amount_minor, payment_method, notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
      ).bind(id, household, memberId, p.date, p.amountCents, p.method, p.notes, ts, ts)
    );
    paymentCount++;
  }

  let settlementCount = 0;
  for (const s of input.value.settlements) {
    const fromId = resolveMember(s.fromMemberId, s.fromMemberName, "settlement");
    const toId = resolveMember(s.toMemberId, s.toMemberName, "settlement");
    if (!fromId || !toId) return fail(c, "settlements: unknown member reference (use memberId or memberName matching an existing member).");
    if (fromId === toId) return fail(c, "settlements: from and to members cannot be the same.");
    const id = crypto.randomUUID();
    const ts = nowIso();
    const settlementDate = s.status === "completed" ? (s.settlementDate ?? ts.slice(0, 10)) : s.settlementDate;
    statements.push(
      c.env.DB.prepare(
        "INSERT INTO settlements (id, household_id, month, from_member_id, to_member_id, amount_minor, status, settlement_date, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
      ).bind(id, household, s.month, fromId, toId, s.amountCents, s.status, settlementDate, ts, ts)
    );
    settlementCount++;
  }

  if (statements.length > 0) await c.env.DB.batch(statements);
  return ok(c, { imported: { members: memberCount, expenses: expenseCount, payments: paymentCount, settlements: settlementCount } }, 201);
});

app.notFound((c) => fail(c, "API endpoint not found.", 404));

app.onError((err, c) => {
  console.error(`API error: ${err.message}`);
  return fail(c, "Database or server error.", 500);
});

const handler = {
  fetch: async (request: Request, env: Env, ctx: ExecutionContext): Promise<Response> => {
    const url = new URL(request.url);
    if (url.pathname.startsWith("/api/") || url.pathname === "/api") {
      return app.fetch(request, env, ctx);
    }
    if (env.ASSETS) return env.ASSETS.fetch(request);
    return new Response(JSON.stringify({ ok: false, error: "Not found." }), {
      status: 404,
      headers: { "content-type": "application/json" },
    });
  },
};

export default handler;

export { app };
