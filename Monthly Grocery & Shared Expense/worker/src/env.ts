import type { D1Database, Fetcher } from "@cloudflare/workers-types";
import type { Context } from "hono";

export interface Env {
  DB: D1Database;
  ASSETS?: Fetcher;
  HOUSEHOLD_ID?: string;
  ACCESS_TOKEN?: string;
  SESSION_SECRET?: string;
  HOUSEHOLD_PASSWORDS?: string;
  ADMIN_USERNAME?: string;
  ADMIN_PASSWORD?: string;
  CF_ACCESS_ALLOWED_EMAILS?: string;
  CORS_ORIGIN?: string;
}

export interface AppEnv {
  Bindings: Env;
  Variables: { householdId: string };
}

export type Ctx = Context<AppEnv>;
