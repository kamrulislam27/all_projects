import type { MonthState } from "./types";

const API_BASE = (import.meta.env.VITE_API_URL as string | undefined) ?? "";
const ACCESS_TOKEN = (import.meta.env.VITE_ACCESS_TOKEN as string | undefined) ?? "";

export class ApiError extends Error {
  status?: number;
  constructor(message: string, status?: number) {
    super(message);
    this.status = status;
  }
}

const REQUEST_TIMEOUT_MS = 20000;

async function request(path: string, init?: RequestInit): Promise<unknown> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);
  const headers = new Headers(init?.headers);
  if (init?.body !== undefined && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }
  if (ACCESS_TOKEN) headers.set("authorization", `Bearer ${ACCESS_TOKEN}`);
  try {
    const res = await fetch(`${API_BASE}${path}`, { ...init, headers, signal: controller.signal });
    const text = await res.text();
    let envelope: { ok: boolean; data?: unknown; error?: string };
    try {
      envelope = JSON.parse(text) as { ok: boolean; data?: unknown; error?: string };
    } catch {
      if (res.status === 401) {
        throw new ApiError("Not authorized. Sign in with the household password, or set VITE_ACCESS_TOKEN / deploy behind Cloudflare Access.", 401);
      }
      throw new ApiError(`API returned a non-JSON response (HTTP ${res.status}).`);
    }
    if (!envelope.ok) throw new ApiError(envelope.error ?? `API responded with HTTP ${res.status}.`, res.status);
    return envelope.data;
  } catch (err) {
    if (err instanceof ApiError) throw err;
    if (err instanceof DOMException && err.name === "AbortError") {
      throw new ApiError("Request timed out. Check your network connection and the API URL.");
    }
    throw new ApiError("Network error: could not reach the Worker API.");
  } finally {
    clearTimeout(timer);
  }
}

const GET_ACTIONS: Record<string, (params: Record<string, string>) => string> = {
  month: (p) => `/api/month?month=${encodeURIComponent(p.month ?? "")}`,
  history: (p) => `/api/analytics/history?year=${encodeURIComponent(p.year ?? "")}`,
  config: () => "/api/household",
};

export async function apiGet(action: string, params: Record<string, string> = {}): Promise<unknown> {
  const path = GET_ACTIONS[action];
  if (!path) throw new ApiError(`Unknown API action "${action}".`);
  return request(path(params));
}

type PostAction = {
  method: "POST" | "PUT" | "PATCH" | "DELETE";
  path: (payload: Record<string, unknown>) => string;
  body?: (payload: Record<string, unknown>) => Record<string, unknown>;
};

const POST_ACTIONS: Record<string, PostAction> = {
  addExpense: { method: "POST", path: () => "/api/expenses" },
  updateExpense: { method: "PUT", path: (p) => `/api/expenses/${String(p.id)}` },
  deleteExpense: { method: "DELETE", path: (p) => `/api/expenses/${String(p.id)}`, body: () => ({}) },
  addPayment: { method: "POST", path: () => "/api/payments" },
  updatePayment: { method: "PUT", path: (p) => `/api/payments/${String(p.id)}` },
  deletePayment: { method: "DELETE", path: (p) => `/api/payments/${String(p.id)}`, body: () => ({}) },
  createSettlement: { method: "POST", path: () => "/api/settlements" },
  updateSettlement: { method: "PATCH", path: (p) => `/api/settlements/${String(p.id)}` },
  deleteSettlement: { method: "DELETE", path: (p) => `/api/settlements/${String(p.id)}`, body: () => ({}) },
  updateSettings: { method: "PUT", path: () => "/api/settings" },
  updateMember: { method: "PUT", path: (p) => `/api/members/${String(p.id)}` },
};

export async function apiPost(action: string, payload: Record<string, unknown>): Promise<unknown> {
  const route = POST_ACTIONS[action];
  if (!route) throw new ApiError(`Unknown API action "${action}".`);
  const body = route.body ? route.body(payload) : payload;
  const init: RequestInit = { method: route.method };
  if (route.method !== "DELETE") init.body = JSON.stringify(body);
  return request(route.path(payload), init);
}

export async function fetchMonth(month: string): Promise<MonthState> {
  const data = await apiGet("month", { month });
  return data as MonthState;
}

export async function fetchHistory(year?: string): Promise<MonthState> {
  const params: Record<string, string> = {};
  if (year) params.year = year;
  const data = await apiGet("history", params);
  return data as MonthState;
}

export async function fetchConfig(): Promise<MonthState> {
  const data = await apiGet("config");
  return data as MonthState;
}

export interface AuthStatus {
  authenticated: boolean;
  kind: "access" | "token" | "admin" | "client" | null;
  admin: boolean;
}

export async function fetchAuthStatus(): Promise<AuthStatus> {
  const data = (await request("/api/auth/status")) as AuthStatus;
  return data;
}

export async function login(password: string): Promise<void> {
  await request("/api/auth/login", { method: "POST", body: JSON.stringify({ password }) });
}

export async function loginAdmin(username: string, password: string): Promise<void> {
  await request("/api/auth/admin/login", { method: "POST", body: JSON.stringify({ username, password }) });
}

export async function logout(): Promise<void> {
  await request("/api/auth/logout", { method: "POST", body: JSON.stringify({ }) });
}
