import type { Ctx } from "./env";
import { fail } from "./errors";

export type Principal =
  | { kind: "access"; email: string }
  | { kind: "token" }
  | { kind: "admin" }
  | { kind: "client" };

export type SessionRole = "admin" | "client";

export const SESSION_COOKIE = "grocery_session";
export const SESSION_MAX_AGE_SECONDS = 7 * 24 * 3600;

export function isAdminPrincipal(p: Principal | null): boolean {
  return p !== null && (p.kind === "access" || p.kind === "token" || p.kind === "admin");
}

const encoder = new TextEncoder();

function toBuffer(text: string): ArrayBuffer {
  const bytes = encoder.encode(text);
  return bytes.buffer as ArrayBuffer;
}

function bytesToBase64Url(bytes: ArrayBuffer): string {
  const arr = new Uint8Array(bytes);
  let binary = "";
  for (const b of arr) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

async function hmacSha256(secret: string, message: string): Promise<string> {
  const key = await crypto.subtle.importKey("raw", toBuffer(secret), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const sig = await crypto.subtle.sign("HMAC", key, toBuffer(message));
  return bytesToBase64Url(sig);
}

export function timingSafeEquals(a: string, b: string): boolean {
  const ba = encoder.encode(a);
  const bb = encoder.encode(b);
  const n = Math.max(ba.length, bb.length);
  let diff = ba.length !== bb.length ? 1 : 0;
  for (let i = 0; i < n; i++) diff |= (ba[i] ?? 0) ^ (bb[i] ?? 0);
  return diff === 0;
}

export async function createSessionCookie(env: { SESSION_SECRET?: string }, role: SessionRole): Promise<string | null> {
  if (!env.SESSION_SECRET) return null;
  const payload = bytesToBase64Url(toBuffer(JSON.stringify({ exp: Date.now() + SESSION_MAX_AGE_SECONDS * 1000, role })));
  const sig = await hmacSha256(env.SESSION_SECRET, payload);
  return `${payload}.${sig}`;
}

export async function verifySessionCookie(value: string, secret: string): Promise<SessionRole | null> {
  const dot = value.lastIndexOf(".");
  if (dot <= 0) return null;
  const payload = value.slice(0, dot);
  const sig = value.slice(dot + 1);
  const expected = await hmacSha256(secret, payload);
  if (!timingSafeEquals(sig, expected)) return null;
  try {
    const json = JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/"))) as { exp?: unknown; role?: unknown };
    if (typeof json.exp !== "number" || json.exp <= Date.now()) return null;
    return json.role === "admin" || json.role === "client" ? json.role : null;
  } catch {
    return null;
  }
}

function parseCookies(header: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const part of header.split(";")) {
    const [k, ...rest] = part.trim().split("=");
    if (k && rest.length > 0) out[k] = rest.join("=");
  }
  return out;
}

export async function resolvePrincipal(request: Request, env: { ACCESS_TOKEN?: string; SESSION_SECRET?: string; CF_ACCESS_ALLOWED_EMAILS?: string }): Promise<Principal | null> {
  const cfEmail = request.headers.get("cf-access-authenticated-user");
  if (cfEmail) {
    if (env.CF_ACCESS_ALLOWED_EMAILS) {
      const allowed = env.CF_ACCESS_ALLOWED_EMAILS.split(",").map((e) => e.trim().toLowerCase());
      if (!allowed.includes(cfEmail.toLowerCase())) return null;
    }
    return { kind: "access", email: cfEmail };
  }

  const authHeader = request.headers.get("authorization");
  if (authHeader?.toLowerCase().startsWith("bearer ") && env.ACCESS_TOKEN) {
    if (timingSafeEquals(authHeader.slice(7), env.ACCESS_TOKEN)) return { kind: "token" };
  }

  const cookie = parseCookies(request.headers.get("cookie") ?? "")[SESSION_COOKIE];
  if (cookie && env.SESSION_SECRET) {
    const role = await verifySessionCookie(cookie, env.SESSION_SECRET);
    if (role) return { kind: role };
  }
  return null;
}

const loginAttempts = new Map<string, { count: number; windowStart: number }>();
const LOGIN_WINDOW_MS = 60_000;
const LOGIN_MAX_PER_WINDOW = 10;

function loginRateLimited(ip: string): boolean {
  const now = Date.now();
  const entry = loginAttempts.get(ip);
  if (!entry || now - entry.windowStart > LOGIN_WINDOW_MS) {
    loginAttempts.set(ip, { count: 1, windowStart: now });
    return false;
  }
  entry.count += 1;
  return entry.count > LOGIN_MAX_PER_WINDOW;
}

export function authMiddleware() {
  return async (c: Ctx, next: () => Promise<void>): Promise<Response | void> => {
    const path = c.req.path;
    if (path === "/api/health" || path.startsWith("/api/auth/")) {
      await next();
      return;
    }
    const principal = await resolvePrincipal(c.req.raw, c.env);
    if (!principal) {
      return fail(c, "Unauthorized: sign in with the household password, or provide a valid bearer token / Cloudflare Access identity.", 401);
    }
    if (!isAdminPrincipal(principal) && !["GET", "HEAD", "OPTIONS"].includes(c.req.method)) {
      return fail(c, "Read-only access: sign in at /admin to add or change records.", 403);
    }
    if ((principal.kind === "admin" || principal.kind === "client") && !["GET", "HEAD", "OPTIONS"].includes(c.req.method)) {
      const origin = c.req.raw.headers.get("origin");
      if (origin && origin !== new URL(c.req.raw.url).origin) {
        return fail(c, "Cross-origin request with a session cookie is not allowed.", 403);
      }
    }
    await next();
  };
}

function cookieAttrs(c: Ctx): string {
  const secure = new URL(c.req.raw.url).protocol === "https:" ? "; Secure" : "";
  return `HttpOnly; SameSite=Lax; Path=/${secure}`;
}

export async function loginHandler(c: Ctx): Promise<Response> {
  const body = await c.req.json().catch(() => null);
  const password = typeof body === "object" && body !== null ? (body as { password?: unknown }).password : undefined;
  if (typeof password !== "string" || password === "") {
    return fail(c, "password is required.", 400);
  }
  const list = c.env.HOUSEHOLD_PASSWORDS;
  if (!list) return fail(c, "Login is not configured: set HOUSEHOLD_PASSWORDS.", 501);
  const ip = c.req.raw.headers.get("cf-connecting-ip") ?? "local";
  if (loginRateLimited(ip)) {
    return fail(c, "Too many login attempts. Try again in a minute.", 429);
  }
  const accepted = list.split(",").map((p) => p.trim()).filter((p) => p !== "");
  if (!accepted.some((p) => timingSafeEquals(password, p))) {
    return fail(c, "Invalid household password.", 401);
  }
  const cookie = await createSessionCookie(c.env, "client");
  if (!cookie) return fail(c, "Login is not configured: set SESSION_SECRET.", 501);
  return c.json(
    { ok: true, data: { authenticated: true, role: "client" } },
    200,
    { "Set-Cookie": `${SESSION_COOKIE}=${cookie}; ${cookieAttrs(c)}; Max-Age=${SESSION_MAX_AGE_SECONDS}` }
  );
}

export async function adminLoginHandler(c: Ctx): Promise<Response> {
  const body = await c.req.json().catch(() => null);
  const username = typeof body === "object" && body !== null ? (body as { username?: unknown }).username : undefined;
  const password = typeof body === "object" && body !== null ? (body as { password?: unknown }).password : undefined;
  if (typeof username !== "string" || username === "" || typeof password !== "string" || password === "") {
    return fail(c, "username and password are required.", 400);
  }
  if (!c.env.ADMIN_USERNAME || !c.env.ADMIN_PASSWORD) return fail(c, "Admin login is not configured: set ADMIN_USERNAME and ADMIN_PASSWORD.", 501);
  const ip = c.req.raw.headers.get("cf-connecting-ip") ?? "local";
  if (loginRateLimited(ip)) {
    return fail(c, "Too many login attempts. Try again in a minute.", 429);
  }
  if (!timingSafeEquals(username, c.env.ADMIN_USERNAME) || !timingSafeEquals(password, c.env.ADMIN_PASSWORD)) {
    return fail(c, "Invalid admin credentials.", 401);
  }
  const cookie = await createSessionCookie(c.env, "admin");
  if (!cookie) return fail(c, "Login is not configured: set SESSION_SECRET.", 501);
  return c.json(
    { ok: true, data: { authenticated: true, role: "admin" } },
    200,
    { "Set-Cookie": `${SESSION_COOKIE}=${cookie}; ${cookieAttrs(c)}; Max-Age=${SESSION_MAX_AGE_SECONDS}` }
  );
}

export async function logoutHandler(c: Ctx): Promise<Response> {
  return c.json(
    { ok: true, data: { authenticated: false } },
    200,
    { "Set-Cookie": `${SESSION_COOKIE}=; ${cookieAttrs(c)}; Max-Age=0` }
  );
}

export async function authStatusHandler(c: Ctx): Promise<Response> {
  const principal = await resolvePrincipal(c.req.raw, c.env);
  return c.json({ ok: true, data: { authenticated: principal !== null, kind: principal?.kind ?? null, admin: isAdminPrincipal(principal) } });
}
