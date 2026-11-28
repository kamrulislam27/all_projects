import { Link, Navigate, Outlet } from "react-router-dom";
import {
  ArrowLeftRight,
  BarChart3,
  ChevronLeft,
  ChevronRight,
  History,
  LayoutDashboard,
  Settings as SettingsIcon,
  ShoppingCart,
  Wallet,
  X,
} from "lucide-react";
import { useApp } from "../context/AppContext";
import { monthLabel, shiftMonth } from "../lib/money";

const NAV = [
  { to: "/", label: "Dashboard", icon: LayoutDashboard },
  { to: "/expenses", label: "Expenses", icon: ShoppingCart },
  { to: "/payments", label: "Payments", icon: Wallet },
  { to: "/settlement", label: "Settlement", icon: ArrowLeftRight },
  { to: "/history", label: "History", icon: History },
  { to: "/analytics", label: "Analytics", icon: BarChart3 },
  { to: "/settings", label: "Settings", icon: SettingsIcon },
];

export function Layout() {
  const { month, setMonth, settings, loading, error, needsAuth, toasts } = useApp();

  if (needsAuth) return <Navigate to="/login" replace />;

  return (
    <div className="flex min-h-screen">
      <aside className="hidden w-60 shrink-0 border-r border-slate-200 bg-white p-4 md:flex md:flex-col">
        <div className="mb-6">
          <div className="text-sm font-bold text-slate-900">Grocery Tracker</div>
          <div className="text-xs text-slate-500">{settings.householdName}</div>
        </div>
        <nav className="flex flex-col gap-1">
          {NAV.map((item) => (
            <Link
              key={item.to}
              to={item.to}
              className="flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 hover:bg-slate-100 hover:text-slate-900"
            >
              <item.icon size={16} />
              {item.label}
            </Link>
          ))}
        </nav>
      </aside>

      <main className="flex-1">
        <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-4 py-3 md:px-6">
          <div className="flex items-center gap-2">
            <button
              className="btn btn-ghost"
              onClick={() => setMonth(shiftMonth(month, -1))}
              aria-label="Previous month"
            >
              <ChevronLeft size={16} />
            </button>
            <span className="text-sm font-semibold text-slate-800">{monthLabel(month)}</span>
            <button
              className="btn btn-ghost"
              onClick={() => setMonth(shiftMonth(month, 1))}
              aria-label="Next month"
            >
              <ChevronRight size={16} />
            </button>
          </div>
          <div className="flex items-center gap-2 md:hidden">
            {NAV.map((item) => (
              <Link key={item.to} to={item.to} className="text-slate-500 hover:text-slate-900" aria-label={item.label}>
                <item.icon size={18} />
              </Link>
            ))}
          </div>
        </header>

        {error && (
          <div className="mx-4 mt-4 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700 md:mx-6">
            {error}
          </div>
        )}
        {loading && !error && (
          <div className="mx-4 mt-4 rounded-lg border border-slate-200 bg-slate-50 px-4 py-3 text-sm text-slate-600 md:mx-6">
            Loading…
          </div>
        )}

        <div className="p-4 md:p-6">
          <Outlet />
        </div>

        <div className="pointer-events-none fixed bottom-4 right-4 flex flex-col gap-2">
          {toasts.map((t) => (
            <div
              key={t.id}
              className={`pointer-events-auto flex items-center gap-2 rounded-lg px-4 py-2 text-sm font-medium text-white shadow-lg ${
                t.kind === "error" ? "bg-red-600" : "bg-emerald-600"
              }`}
            >
              {t.message}
              <X size={14} className="ml-2 opacity-70" />
            </div>
          ))}
        </div>
      </main>
    </div>
  );
}
