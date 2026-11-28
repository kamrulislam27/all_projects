import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { ApiError, fetchAuthStatus, fetchMonth } from "../lib/api";
import { currentMonthKey } from "../lib/money";
import type { Expense, Member, Payment, Settings, Settlement } from "../lib/types";

export interface Toast {
  id: number;
  message: string;
  kind: "success" | "error";
}

interface AppContextValue {
  month: string;
  setMonth: (month: string) => void;
  members: Member[];
  settings: Settings;
  expenses: Expense[];
  payments: Payment[];
  settlements: Settlement[];
  loading: boolean;
  error: string | null;
  needsAuth: boolean;
  role: "access" | "token" | "admin" | "client" | null;
  isAdmin: boolean;
  reload: () => Promise<void>;
  toast: (message: string, kind?: Toast["kind"]) => void;
  toasts: Toast[];
}

const DEFAULT_SETTINGS: Settings = {
  currency: "¥",
  householdName: "My Household",
  accountingPeriod: "calendar month",
  appConfig: "{}",
};

const Ctx = createContext<AppContextValue | null>(null);

export function AppProvider({ children }: { children: ReactNode }) {
  const [month, setMonthState] = useState<string>(currentMonthKey());
  const [members, setMembers] = useState<Member[]>([]);
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  const [expenses, setExpenses] = useState<Expense[]>([]);
  const [payments, setPayments] = useState<Payment[]>([]);
  const [settlements, setSettlements] = useState<Settlement[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [needsAuth, setNeedsAuth] = useState(false);
  const [role, setRole] = useState<"access" | "token" | "admin" | "client" | null>(null);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const toastId = useRef(0);
  const requestSeq = useRef(0);

  const toast = useCallback((message: string, kind: Toast["kind"] = "success") => {
    const id = ++toastId.current;
    setToasts((t) => [...t, { id, message, kind }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4000);
  }, []);

  const reload = useCallback(async () => {
    const seq = ++requestSeq.current;
    setLoading(true);
    setError(null);
    try {
      const state = await fetchMonth(month);
      if (seq !== requestSeq.current) return;
      const status = await fetchAuthStatus().catch(() => null);
      if (seq !== requestSeq.current) return;
      setNeedsAuth(false);
      setRole(status?.kind ?? null);
      setMembers(state.members);
      setSettings({ ...DEFAULT_SETTINGS, ...state.settings });
      setExpenses(state.expenses);
      setPayments(state.payments);
      setSettlements(state.settlements);
    } catch (err) {
      if (seq !== requestSeq.current) return;
      setNeedsAuth(err instanceof ApiError && err.status === 401);
      setRole(null);
      setError(err instanceof ApiError ? err.message : "Failed to load data.");
    } finally {
      if (seq === requestSeq.current) setLoading(false);
    }
  }, [month]);

  useEffect(() => {
    void reload();
  }, [reload]);

  const setMonth = useCallback((m: string) => setMonthState(m), []);

  const isAdmin = role === "admin" || role === "access" || role === "token";

  const value = useMemo<AppContextValue>(
    () => ({ month, setMonth, members, settings, expenses, payments, settlements, loading, error, needsAuth, role, isAdmin, reload, toast, toasts }),
    [month, setMonth, members, settings, expenses, payments, settlements, loading, error, needsAuth, role, isAdmin, reload, toast, toasts]
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useApp(): AppContextValue {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useApp must be used inside AppProvider");
  return ctx;
}
