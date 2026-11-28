import { useState } from "react";
import { Navigate, useNavigate } from "react-router-dom";
import { KeyRound, LogIn } from "lucide-react";
import { ApiError, login } from "../lib/api";
import { useApp } from "../context/AppContext";

export default function Login() {
  const { needsAuth, loading, reload } = useApp();
  const navigate = useNavigate();
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const signIn = async () => {
    if (!password) {
      setError("Enter the household password.");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await login(password);
      await reload();
      navigate("/");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Sign-in failed.");
    } finally {
      setBusy(false);
    }
  };

  if (loading && !needsAuth) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-slate-50">
        <div className="text-sm text-slate-500">Checking access…</div>
      </div>
    );
  }
  if (!needsAuth) return <Navigate to="/" replace />;

  return (
    <div className="flex min-h-screen items-center justify-center bg-slate-50 p-4">
      <div className="card w-full max-w-sm p-6">
        <div className="mb-1 flex items-center gap-2 text-sm font-bold text-slate-900">
          <KeyRound size={16} /> Grocery Tracker
        </div>
        <div className="mb-5 text-xs text-slate-500">
          Sign in with the household password shared among the three members.
        </div>
        <label className="text-xs font-medium text-slate-600">
          Household password
          <input
            className="input mt-1"
            type="password"
            autoFocus
            value={password}
            onChange={(ev) => setPassword(ev.target.value)}
            onKeyDown={(ev) => {
              if (ev.key === "Enter") void signIn();
            }}
          />
        </label>
        {error && (
          <div className="mt-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">
            {error}
          </div>
        )}
        <div className="mt-5">
          <button className="btn btn-primary w-full justify-center" disabled={busy} onClick={signIn}>
            <LogIn size={14} /> {busy ? "Signing in…" : "Sign in"}
          </button>
        </div>
      </div>
    </div>
  );
}
