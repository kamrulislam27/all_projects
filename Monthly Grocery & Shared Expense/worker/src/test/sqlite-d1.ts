import fs from "node:fs";
import path from "node:path";
import initSqlJs from "sql.js";
import type { D1Database } from "@cloudflare/workers-types";

type SqlJsStatement = {
  bind(params?: unknown[]): boolean;
  step(): boolean;
  getAsObject(): Record<string, unknown>;
  free(): void;
};

type SqlJsDatabase = {
  prepare(sql: string): SqlJsStatement;
  exec(sql: string): unknown;
  run(sql: string, params?: unknown[]): unknown;
};

class D1Statement {
  constructor(
    private db: SqlJsDatabase,
    private sql: string,
    private params: unknown[] = []
  ) {}

  bind(...params: unknown[]): D1Statement {
    return new D1Statement(this.db, this.sql, params);
  }

  async all<T = unknown>(): Promise<{ results: T[] }> {
    const stmt = this.db.prepare(this.sql);
    if (this.params.length > 0) stmt.bind(this.params);
    const results: T[] = [];
    while (stmt.step()) results.push(stmt.getAsObject() as T);
    stmt.free();
    return { results };
  }

  async first<T = unknown>(): Promise<T | null> {
    const { results } = await this.all<T>();
    return results[0] ?? null;
  }

  async run(): Promise<{ meta: Record<string, unknown> }> {
    const stmt = this.db.prepare(this.sql);
    if (this.params.length > 0) stmt.bind(this.params);
    stmt.step();
    stmt.free();
    return { meta: {} };
  }
}

export class D1SqlJsShim {
  constructor(public db: SqlJsDatabase) {}

  prepare(sql: string): D1Statement {
    return new D1Statement(this.db, sql);
  }

  async batch(statements: D1Statement[]): Promise<void> {
    for (const s of statements) await s.run();
  }
}

export async function createLocalD1(): Promise<D1SqlJsShim> {
  const SQL = await initSqlJs({
    locateFile: () => path.resolve(process.cwd(), "node_modules/sql.js/dist/sql-wasm.wasm"),
  });
  const db = new SQL.Database() as SqlJsDatabase;
  db.run("PRAGMA foreign_keys = ON;");
  const dir = path.resolve(process.cwd(), "migrations");
  for (const file of fs.readdirSync(dir).filter((f) => f.endsWith(".sql")).sort()) {
    db.exec(fs.readFileSync(path.join(dir, file), "utf8"));
  }
  return new D1SqlJsShim(db);
}

export function asD1(shim: D1SqlJsShim): D1Database {
  return shim as unknown as D1Database;
}
