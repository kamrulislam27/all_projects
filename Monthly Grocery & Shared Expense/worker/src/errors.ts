import type { Context } from "hono";
import type { ContentfulStatusCode } from "hono/utils/http-status";
import type { AppEnv } from "./env";

export function ok(c: Context<AppEnv>, data: unknown, status: ContentfulStatusCode = 200): Response {
  return c.json({ ok: true, data }, status);
}

export function fail(c: Context<AppEnv>, error: string, status: ContentfulStatusCode = 400): Response {
  return c.json({ ok: false, error }, status);
}
