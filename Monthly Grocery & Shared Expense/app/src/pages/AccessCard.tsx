import { useState } from "react";
import { KeyRound, LogOut } from "lucide-react";
import { logout } from "../lib/api";
import { useApp } from "../context/AppContext";

export function AccessCard() {
  const { role, isAdmin, reload, toast } = useApp();
  const [busy, setBusy] = useState(false);

  const signOut = async () => {
    setBusy(true);
    try {
      await logout();
      await reload();
      toast("Signed out.");
    } catch (err) {
      toast(err instanceof Error ? err.message : "Sign-out failed.", "error");
    } finally {
      setBusy(false);
    }
  };

  const label =
    role === "admin"
      ? "Signed in as administrator — full access."
      : role === "access"
        ? "Signed in via Cloudflare Access — full access."
        : role === "token"
          ? "Signed in via bearer token — full access."
          : role === "client"
            ? "Signed in with the household password — read-only."
            : "Not signed in.";

  return (
    <div className="card p-4">
      <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-slate-800">
        <KeyRound size={14} /> Device access
      </div>
      <div className="flex items-center justify-between gap-3">
        <div className="text-sm text-slate-600">{label}</div>
        {role !== null && (
          <button className="btn btn-ghost" disabled={busy} onClick={signOut}>
            <LogOut size={14} /> {busy ? "Signing out…" : "Sign out"}
          </button>
        )}
      </div>
      <div className="mt-3 text-xs text-slate-500">
        {role === "client" && "Clients cannot add, edit or delete. The administrator signs in at /admin."}
        {isAdmin && "You can add, edit and delete all records."}
        {role === null && "Household members: sign in on the main page. Administrator: sign in at /admin."}
      </div>
    </div>
  );
}
