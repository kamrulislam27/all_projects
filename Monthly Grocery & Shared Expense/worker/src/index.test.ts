import { beforeEach, describe, expect, it } from "vitest";
import type { ExecutionContext } from "@cloudflare/workers-types";
import { app } from "./index";
import type { Env } from "./env";
import { asD1, createLocalD1, type D1SqlJsShim } from "./test/sqlite-d1";

const TOKEN = "test-bearer-token";
const HOUSEHOLD_PW = "test-household-password";
const HOUSEHOLD_PW2 = "test-household-password-2";
const ADMIN_USER = "admin";
const ADMIN_PW = "test-admin-password";
const SECRET = "test-session-secret";

let shim: D1SqlJsShim;
let env: Env;

const ctx = {
  waitUntil: () => {},
  passThroughWaitUntil: () => {},
} as unknown as ExecutionContext;

beforeEach(async () => {
  shim = await createLocalD1();
  env = {
    DB: asD1(shim),
    ACCESS_TOKEN: TOKEN,
    SESSION_SECRET: SECRET,
    HOUSEHOLD_PASSWORDS: `${HOUSEHOLD_PW},${HOUSEHOLD_PW2}`,
    ADMIN_USERNAME: ADMIN_USER,
    ADMIN_PASSWORD: ADMIN_PW,
    HOUSEHOLD_ID: "household-main",
  };
});

interface CallInit {
  method?: string;
  body?: unknown;
  bearer?: boolean;
  cookie?: string;
  origin?: string;
  cfAccessEmail?: string;
  ip?: string;
}

async function api(path: string, init: CallInit = {}): Promise<{ status: number; body: any; headers: Headers }> {
  const headers = new Headers();
  if (init.body !== undefined) headers.set("content-type", "application/json");
  if (init.bearer) headers.set("authorization", `Bearer ${TOKEN}`);
  if (init.cookie) headers.set("cookie", init.cookie);
  if (init.origin) headers.set("origin", init.origin);
  if (init.cfAccessEmail) headers.set("cf-access-authenticated-user", init.cfAccessEmail);
  if (init.ip) headers.set("cf-connecting-ip", init.ip);
  const request = new Request(`http://localhost${path}`, {
    method: init.method ?? "GET",
    headers,
    body: init.body !== undefined ? JSON.stringify(init.body) : undefined,
  });
  const res = await app.fetch(request, env, ctx);
  const body = await res.json().catch(() => null);
  return { status: res.status, body, headers: res.headers };
}

async function loginClient(ip = "ip-default"): Promise<string> {
  const res = await api("/api/auth/login", { method: "POST", body: { password: HOUSEHOLD_PW }, ip });
  expect(res.status).toBe(200);
  const setCookie = res.headers.get("set-cookie") ?? "";
  return setCookie.split(";")[0];
}

async function loginAdmin(ip = "ip-admin"): Promise<string> {
  const res = await api("/api/auth/admin/login", { method: "POST", body: { username: ADMIN_USER, password: ADMIN_PW }, ip });
  expect(res.status).toBe(200);
  const setCookie = res.headers.get("set-cookie") ?? "";
  return setCookie.split(";")[0];
}

function expenseBody(overrides: Record<string, unknown> = {}) {
  return {
    date: "2026-11-01",
    item: "Rice",
    quantity: 1,
    amountCents: 8000,
    purchasedFrom: "Walmart",
    category: "Rice",
    notes: "",
    ...overrides,
  };
}

function paymentBody(overrides: Record<string, unknown> = {}) {
  return {
    date: "2026-11-05",
    memberId: "member-1",
    amountCents: 30000,
    method: "Cash",
    notes: "",
    ...overrides,
  };
}

describe("auth", () => {
  it("health is public", async () => {
    const res = await api("/api/health");
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
  });

  it("rejects unauthenticated requests", async () => {
    const res = await api("/api/expenses");
    expect(res.status).toBe(401);
    expect(res.body.ok).toBe(false);
  });

  it("rejects wrong bearer token, accepts correct one (admin rights)", async () => {
    const bad = new Request("http://localhost/api/members", {
      headers: { authorization: "Bearer wrong-token" },
    });
    expect((await app.fetch(bad, env, ctx)).status).toBe(401);
    const res = await api("/api/members", { bearer: true });
    expect(res.status).toBe(200);
    expect(res.body.data.members).toHaveLength(3);
    const write = await api("/api/expenses", { method: "POST", body: expenseBody(), bearer: true });
    expect(write.status).toBe(201);
  });

  it("accepts Cloudflare Access identity and enforces email allowlist", async () => {
    env.CF_ACCESS_ALLOWED_EMAILS = "alice@example.com,bob@example.com";
    const ok = await api("/api/members", { cfAccessEmail: "Alice@Example.com" });
    expect(ok.status).toBe(200);
    const denied = await api("/api/members", { cfAccessEmail: "mallory@example.com" });
    expect(denied.status).toBe(401);
  });

  it("household password login = read-only client session", async () => {
    const bad = await api("/api/auth/login", { method: "POST", body: { password: "nope" }, ip: "ip-badpw" });
    expect(bad.status).toBe(401);
    const cookie = await loginClient("ip-loginok");
    expect(cookie.startsWith("grocery_session=")).toBe(true);
    const list = await api("/api/expenses", { cookie });
    expect(list.status).toBe(200);
    const write = await api("/api/expenses", { method: "POST", body: expenseBody(), cookie, origin: "http://localhost" });
    expect(write.status).toBe(403);
    const edit = await api("/api/members/member-1", { method: "PUT", body: { name: "Alice" }, cookie });
    expect(edit.status).toBe(403);
    const logout = await api("/api/auth/logout", { method: "POST", cookie });
    expect(logout.headers.get("set-cookie")).toContain("Max-Age=0");
  });

  it("second household password also grants client access", async () => {
    const res = await api("/api/auth/login", { method: "POST", body: { password: HOUSEHOLD_PW2 }, ip: "ip-pw2" });
    expect(res.status).toBe(200);
  });

  it("admin username+password login = full access", async () => {
    const bad = await api("/api/auth/admin/login", { method: "POST", body: { username: ADMIN_USER, password: "wrong" }, ip: "ip-badadmin" });
    expect(bad.status).toBe(401);
    const cookie = await loginAdmin("ip-adminok");
    const write = await api("/api/expenses", { method: "POST", body: expenseBody(), cookie, origin: "http://localhost" });
    expect(write.status).toBe(201);
    const del = await api(`/api/expenses/${write.body.data.expense.id}`, { method: "DELETE", cookie });
    expect(del.status).toBe(200);
  });

  it("admin cookie POST from foreign origin is rejected (CSRF)", async () => {
    const cookie = await loginAdmin("ip-csrf");
    await api("/api/expenses", { method: "POST", body: expenseBody(), cookie, origin: "http://localhost" });
    const evil = await api("/api/expenses", { method: "POST", body: expenseBody(), cookie, origin: "http://evil.example" });
    expect(evil.status).toBe(403);
  });

  it("login is rate limited per IP", async () => {
    let allowed = 0;
    let limited = false;
    for (let i = 0; i < 12; i++) {
      const res = await api("/api/auth/login", { method: "POST", body: { password: HOUSEHOLD_PW }, ip: "ip-rate" });
      if (res.status === 429) limited = true;
      else allowed++;
    }
    expect(allowed).toBe(10);
    expect(limited).toBe(true);
  });

  it("auth status reports principal kind and admin flag", async () => {
    const token = await api("/api/auth/status", { bearer: true });
    expect(token.body.data).toEqual({ authenticated: true, kind: "token", admin: true });
    const clientCookie = await loginClient("ip-statusclient");
    const client = await api("/api/auth/status", { cookie: clientCookie });
    expect(client.body.data).toEqual({ authenticated: true, kind: "client", admin: false });
    const adminCookie = await loginAdmin("ip-statusadmin");
    const admin = await api("/api/auth/status", { cookie: adminCookie });
    expect(admin.body.data).toEqual({ authenticated: true, kind: "admin", admin: true });
  });

  it("forged admin-role cookie (wrong signature) is rejected", async () => {
    const clientCookie = await loginClient("ip-tamper");
    const sig = clientCookie.slice(clientCookie.lastIndexOf(".") + 1);
    const payload = btoa(JSON.stringify({ exp: Date.now() + 60_000, role: "admin" }))
      .replace(/\+/g, "-")
      .replace(/\//g, "_")
      .replace(/=+$/, "");
    const write = await api("/api/expenses", { method: "POST", body: expenseBody(), cookie: `${payload}.${sig}` });
    expect(write.status).toBe(401);
  });
});

describe("validation", () => {
  it("rejects invalid expense payloads", async () => {
    const cases = [
      expenseBody({ date: "2026-11-31" }),
      expenseBody({ date: "not-a-date" }),
      expenseBody({ amountCents: 100.5 }),
      expenseBody({ amountCents: -5 }),
      expenseBody({ quantity: 0 }),
      expenseBody({ item: "" }),
      expenseBody({ purchasedFrom: "" }),
    ];
    for (const body of cases) {
      const res = await api("/api/expenses", { method: "POST", body, bearer: true });
      expect(res.status).toBe(400);
      expect(res.body.ok).toBe(false);
    }
  });

  it("rejects invalid payment payloads", async () => {
    expect((await api("/api/payments", { method: "POST", body: paymentBody({ amountCents: 0 }), bearer: true })).status).toBe(400);
    expect((await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "ghost" }), bearer: true })).status).toBe(400);
  });

  it("rejects invalid month/year query params", async () => {
    expect((await api("/api/dashboard?month=2026-13", { bearer: true })).status).toBe(400);
    expect((await api("/api/dashboard", { bearer: true })).status).toBe(400);
    expect((await api("/api/expenses?month=2026-11", { bearer: true })).status).toBe(200);
    expect((await api("/api/analytics/history?year=abc", { bearer: true })).status).toBe(400);
  });

  it("rejects self-settlement and invalid status", async () => {
    const self = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-1", toMemberId: "member-1", amountCents: 1000 },
      bearer: true,
    });
    expect(self.status).toBe(400);
    const created = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 1000 },
      bearer: true,
    });
    expect(created.status).toBe(201);
    const bad = await api(`/api/settlements/${created.body.data.settlement.id}`, {
      method: "PATCH",
      body: { status: "weird" },
      bearer: true,
    });
    expect(bad.status).toBe(400);
  });

  it("rejects malformed JSON bodies", async () => {
    const res = await app.fetch(
      new Request("http://localhost/api/expenses", {
        method: "POST",
        headers: { authorization: `Bearer ${TOKEN}`, "content-type": "application/json" },
        body: "{not json",
      }),
      env,
      ctx
    );
    expect(res.status).toBe(400);
  });
});

describe("expenses CRUD", () => {
  it("creates, lists per month, updates, deletes", async () => {
    const created = await api("/api/expenses", { method: "POST", body: expenseBody(), bearer: true });
    expect(created.status).toBe(201);
    expect(created.body.data.expense.month).toBe("2026-11");
    const id = created.body.data.expense.id;

    const nov = await api("/api/expenses?month=2026-11", { bearer: true });
    expect(nov.body.data.expenses).toHaveLength(1);
    const oct = await api("/api/expenses?month=2026-10", { bearer: true });
    expect(oct.body.data.expenses).toHaveLength(0);

    const updated = await api(`/api/expenses/${id}`, { method: "PUT", body: expenseBody({ amountCents: 9000 }), bearer: true });
    expect(updated.body.data.expense.amountCents).toBe(9000);

    const moved = await api(`/api/expenses/${id}`, { method: "PUT", body: expenseBody({ date: "2026-12-01" }), bearer: true });
    expect(moved.body.data.expense.month).toBe("2026-12");
    expect((await api("/api/expenses?month=2026-11", { bearer: true })).body.data.expenses).toHaveLength(0);

    expect((await api(`/api/expenses/${id}`, { method: "DELETE", bearer: true })).status).toBe(200);
    expect((await api(`/api/expenses/${id}`, { method: "DELETE", bearer: true })).status).toBe(404);
  });

  it("expense update of unknown id returns 404", async () => {
    expect((await api("/api/expenses/ghost", { method: "PUT", body: expenseBody(), bearer: true })).status).toBe(404);
  });
});

describe("payments CRUD", () => {
  it("creates for each member, edits, deletes", async () => {
    const p1 = await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-1", amountCents: 30000 }), bearer: true });
    const p2 = await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-2", amountCents: 20000, date: "2026-11-08" }), bearer: true });
    const p3 = await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-3", amountCents: 10000, date: "2026-11-10" }), bearer: true });
    expect([p1.status, p2.status, p3.status]).toEqual([201, 201, 201]);
    const list = await api("/api/payments?month=2026-11", { bearer: true });
    expect(list.body.data.payments).toHaveLength(3);
    const edited = await api(`/api/payments/${p2.body.data.payment.id}`, { method: "PUT", body: paymentBody({ memberId: "member-2", amountCents: 25000 }), bearer: true });
    expect(edited.body.data.payment.amountCents).toBe(25000);
    expect((await api(`/api/payments/${p3.body.data.payment.id}`, { method: "DELETE", bearer: true })).status).toBe(200);
    expect((await api("/api/payments?month=2026-11", { bearer: true })).body.data.payments).toHaveLength(2);
  });
});

describe("dashboard financial calculations", () => {
  it("fair-share rounding: ¥1000 splits 334/333/333 cents-exactly", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 100000 }), bearer: true });
    const res = await api("/api/dashboard?month=2026-11", { bearer: true });
    const d = res.body.data;
    expect(d.totalExpensesCents).toBe(100000);
    expect(d.fairSharesCents).toEqual([33334, 33333, 33333]);
    expect(d.fairSharesCents.reduce((a: number, b: number) => a + b, 0)).toBe(100000);
    expect(d.remainingCents).toBe(100000);
    expect(d.balanced).toBe(false);
  });

  it("balances + transfers with classic ¥600 example", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 60000 }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-1", amountCents: 30000 }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-2", amountCents: 20000, date: "2026-11-08" }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-3", amountCents: 10000, date: "2026-11-10" }), bearer: true });
    const d = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(d.totalPaymentsCents).toBe(60000);
    expect(d.remainingCents).toBe(0);
    expect(d.balances.map((b: any) => b.balanceCents)).toEqual([10000, 0, -10000]);
    const sum = d.balances.reduce((a: number, b: any) => a + b.balanceCents, 0);
    expect(sum).toBe(d.totalPaymentsCents - d.totalExpensesCents);
    expect(d.transfers).toEqual([{ fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000 }]);
    expect(d.balanced).toBe(false);

    const settled = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000, status: "completed" },
      bearer: true,
    });
    expect(settled.status).toBe(201);
    const after = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(after.balanced).toBe(true);
    expect(after.transfers).toEqual([]);
    expect(after.balances.map((b: any) => b.balanceCents)).toEqual([10000, 0, -10000]);
    expect(after.totalExpensesCents).toBe(60000);
    expect(after.totalPaymentsCents).toBe(60000);

    await api(`/api/settlements/${settled.body.data.settlement.id}`, { method: "PATCH", body: { status: "pending" }, bearer: true });
    const undone = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(undone.balanced).toBe(false);
    expect(undone.transfers).toEqual([{ fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000 }]);
  });

  it("equal payments with shortfall are NOT balanced", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 60000 }), bearer: true });
    for (const m of ["member-1", "member-2", "member-3"]) {
      await api("/api/payments", { method: "POST", body: paymentBody({ memberId: m, amountCents: 10000 }), bearer: true });
    }
    const d = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(d.remainingCents).toBe(30000);
    expect(d.balanced).toBe(false);
    expect(d.transfers).toEqual([]);
  });

  it("excess contributions never show negative remaining", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 20000 }), bearer: true });
    for (const m of ["member-1", "member-2", "member-3"]) {
      await api("/api/payments", { method: "POST", body: paymentBody({ memberId: m, amountCents: 10000 }), bearer: true });
    }
    const d = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(d.remainingCents).toBe(0);
    expect(d.totalPaymentsCents - d.totalExpensesCents).toBe(10000);
  });

  it("minimizes transfers with two creditors and one debtor", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 120000 }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-1", amountCents: 50000 }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-2", amountCents: 20000, date: "2026-11-08" }), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-3", amountCents: 50000, date: "2026-11-10" }), bearer: true });
    const d = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(d.transfers.length).toBe(2);
    expect(d.transfers.reduce((a: number, t: any) => a + t.amountCents, 0)).toBe(20000);
  });
});

describe("settlements", () => {
  it("create pending, complete, undo, delete", async () => {
    const created = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000 },
      bearer: true,
    });
    const id = created.body.data.settlement.id;
    expect(created.body.data.settlement.status).toBe("pending");

    const completed = await api(`/api/settlements/${id}`, { method: "PATCH", body: { status: "completed", settlementDate: "2026-11-15" }, bearer: true });
    expect(completed.body.data.settlement.status).toBe("completed");
    expect(completed.body.data.settlement.settlementDate).toBe("2026-11-15");

    const undone = await api(`/api/settlements/${id}`, { method: "PATCH", body: { status: "pending" }, bearer: true });
    expect(undone.body.data.settlement.status).toBe("pending");
    expect(undone.body.data.settlement.settlementDate).toBe("");

    expect((await api(`/api/settlements/${id}`, { method: "DELETE", bearer: true })).status).toBe(200);
    expect((await api(`/api/settlements/${id}`, { method: "PATCH", body: { status: "completed" }, bearer: true })).status).toBe(404);
  });

  it("expense changes invalidate pending settlements but preserve completed ones", async () => {
    const pending = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000 },
      bearer: true,
    });
    const completed = await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-2", toMemberId: "member-1", amountCents: 5000, status: "completed" },
      bearer: true,
    });
    await api("/api/expenses", { method: "POST", body: expenseBody(), bearer: true });
    const list = await api("/api/settlements?month=2026-11", { bearer: true });
    expect(list.body.data.settlements).toHaveLength(1);
    expect(list.body.data.settlements[0].id).toBe(completed.body.data.settlement.id);
    const dash = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(dash.pendingSettlements).toBe(0);
    void pending;
  });

  it("payments changes invalidate pending settlements", async () => {
    await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000 },
      bearer: true,
    });
    await api("/api/payments", { method: "POST", body: paymentBody(), bearer: true });
    expect((await api("/api/settlements?month=2026-11", { bearer: true })).body.data.settlements).toHaveLength(0);
  });

  it("settlements never inflate expense or payment totals", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ amountCents: 60000 }), bearer: true });
    const before = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    await api("/api/settlements", {
      method: "POST",
      body: { month: "2026-11", fromMemberId: "member-3", toMemberId: "member-1", amountCents: 10000, status: "completed" },
      bearer: true,
    });
    const after = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(after.totalExpensesCents).toBe(before.totalExpensesCents);
    expect(after.totalPaymentsCents).toBe(before.totalPaymentsCents);
    expect(after.remainingCents).toBe(before.remainingCents);
  });
});

describe("analytics", () => {
  it("shop stats per month with counts and top shop", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ item: "Rice", amountCents: 8000, purchasedFrom: "Walmart" }), bearer: true });
    await api("/api/expenses", { method: "POST", body: expenseBody({ item: "Eggs", amountCents: 2500, purchasedFrom: "Walmart", date: "2026-11-02" }), bearer: true });
    await api("/api/expenses", { method: "POST", body: expenseBody({ item: "Veg", amountCents: 3500, purchasedFrom: "Local Market", date: "2026-11-03" }), bearer: true });
    await api("/api/expenses", { method: "POST", body: expenseBody({ item: "Old", amountCents: 50000, purchasedFrom: "OldShop", date: "2026-10-01" }), bearer: true });
    const nov = (await api("/api/analytics/shops?month=2026-11", { bearer: true })).body.data;
    expect(nov.shops).toEqual([
      { name: "Walmart", count: 2, amountCents: 10500 },
      { name: "Local Market", count: 1, amountCents: 3500 },
    ]);
    expect(nov.topShop).toBe("Walmart");
    const all = (await api("/api/analytics/shops", { bearer: true })).body.data;
    expect(all.shops).toHaveLength(3);
    expect(all.topShop).toBe("OldShop");
  });

  it("history filters by year", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody({ date: "2025-12-31", amountCents: 1000 }), bearer: true });
    await api("/api/expenses", { method: "POST", body: expenseBody({ date: "2026-01-01", amountCents: 2000 }), bearer: true });
    const y2026 = (await api("/api/analytics/history?year=2026", { bearer: true })).body.data;
    expect(y2026.expenses).toHaveLength(1);
    expect(y2026.expenses[0].month).toBe("2026-01");
    const y2025 = (await api("/api/analytics/history?year=2025", { bearer: true })).body.data;
    expect(y2025.expenses).toHaveLength(1);
    expect(y2025.expenses[0].month).toBe("2025-12");
  });

  it("GET /api/month returns MonthState shape", async () => {
    const res = await api("/api/month?month=2026-11", { bearer: true });
    expect(res.status).toBe(200);
    expect(Object.keys(res.body.data).sort()).toEqual(["expenses", "members", "month", "payments", "settings", "settlements"]);
  });
});

describe("members & settings", () => {
  it("renaming a member preserves historical records", async () => {
    await api("/api/payments", { method: "POST", body: paymentBody({ memberId: "member-1", amountCents: 30000 }), bearer: true });
    const renamed = await api("/api/members/member-1", { method: "PUT", body: { name: "Alice" }, bearer: true });
    expect(renamed.body.data.member.name).toBe("Alice");
    const month = (await api("/api/month?month=2026-11", { bearer: true })).body.data;
    expect(month.payments[0].memberId).toBe("member-1");
    const dash = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(dash.balances[0].name).toBe("Alice");
  });

  it("cannot deactivate the last active member", async () => {
    expect((await api("/api/members/member-3", { method: "PUT", body: { active: false }, bearer: true })).status).toBe(200);
    expect((await api("/api/members/member-2", { method: "PUT", body: { active: false }, bearer: true })).status).toBe(200);
    expect((await api("/api/members/member-1", { method: "PUT", body: { active: false }, bearer: true })).status).toBe(400);
  });

  it("settings update household name and currency", async () => {
    const res = await api("/api/settings", { method: "PUT", body: { householdName: "Tan Family", currency: "$" }, bearer: true });
    expect(res.body.data.settings.householdName).toBe("Tan Family");
    expect(res.body.data.settings.currency).toBe("$");
    const empty = await api("/api/settings", { method: "PUT", body: {}, bearer: true });
    expect(empty.status).toBe(400);
  });
});

describe("household isolation", () => {
  it("queries never leak data from other households", async () => {
    shim.db.run(
      "INSERT INTO households (id, name, currency, created_at) VALUES ('household-other', 'Other', '€', '2026-01-01T00:00:00.000Z')"
    );
    shim.db.run(
      "INSERT INTO members (id, household_id, name, is_active, created_at, updated_at) VALUES ('member-x', 'household-other', 'X', 1, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')"
    );
    shim.db.run(
      "INSERT INTO expenses (id, household_id, purchase_date, item_name, quantity, amount_minor, purchased_from, category, notes, created_at, updated_at) VALUES ('exp-x', 'household-other', '2026-11-01', 'Secret', 1, 99999, 'ShopX', NULL, NULL, '2026-11-01T00:00:00.000Z', '2026-11-01T00:00:00.000Z')"
    );
    const expenses = (await api("/api/expenses?month=2026-11", { bearer: true })).body.data.expenses;
    expect(expenses).toHaveLength(0);
    const members = (await api("/api/members", { bearer: true })).body.data.members;
    expect(members).toHaveLength(3);
    const dash = (await api("/api/dashboard?month=2026-11", { bearer: true })).body.data;
    expect(dash.totalExpensesCents).toBe(0);
  });

  it("unknown household id fails with 500, not leak", async () => {
    env.HOUSEHOLD_ID = "household-missing";
    const res = await api("/api/expenses", { bearer: true });
    expect(res.status).toBe(500);
  });
});

describe("export & import", () => {
  it("export returns all household records", async () => {
    await api("/api/expenses", { method: "POST", body: expenseBody(), bearer: true });
    await api("/api/payments", { method: "POST", body: paymentBody(), bearer: true });
    const res = await api("/api/export", { bearer: true });
    expect(res.body.data.expenses).toHaveLength(1);
    expect(res.body.data.payments).toHaveLength(1);
    expect(res.body.data.members).toHaveLength(3);
  });

  it("import resolves members by name and stores records", async () => {
    const res = await api("/api/import", {
      method: "POST",
      body: {
        expenses: [expenseBody({ amountCents: 5000 })],
        payments: [{ date: "2026-11-06", memberName: "person 2", amountCents: 15000 }],
        settlements: [
          { month: "2026-11", fromMemberName: "Person 3", toMemberName: "Person 1", amountCents: 5000, status: "completed", settlementDate: "2026-11-20" },
        ],
      },
      bearer: true,
    });
    expect(res.status).toBe(201);
    expect(res.body.data.imported).toEqual({ members: 0, expenses: 1, payments: 1, settlements: 1 });
    const month = (await api("/api/month?month=2026-11", { bearer: true })).body.data;
    expect(month.payments[0].memberId).toBe("member-2");
    expect(month.settlements[0].status).toBe("completed");
  });

  it("import rejects unknown member references and empty payloads", async () => {
    const bad = await api("/api/import", {
      method: "POST",
      body: { payments: [{ date: "2026-11-06", memberName: "Nobody", amountCents: 15000 }] },
      bearer: true,
    });
    expect(bad.status).toBe(400);
    expect((await api("/api/import", { method: "POST", body: {}, bearer: true })).status).toBe(400);
  });
});
