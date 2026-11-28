import { useState } from "react";
import { Navigate, useNavigate } from "react-router-dom";
import { ShieldCheck, LogIn } from "lucide-react";
import { ApiError, loginAdmin } from "../lib/api";
import { useApp } from "../context/AppContext";

export default function AdminLogin() {
  const { isAdmin, loading, reload } = useApp();
  const navigate = useNavigate();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const signIn = async () => {
    if (!username || !password) {
      setError("Username and password are required.");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await loginAdmin(username, password);
      await reload();
      navigate("/");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Sign-in failed.");
    } finally {
      setBusy(false);
    }
  };

  if (loading && !isAdmin) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-slate-50">
        <div className="text-sm text-slate-500">Checking access…</div>
      </div>
    );
  }
  if (isAdmin) return <Navigate to="/" replace />;

  return (
    <div className="flex min-h-screen items-center justify-center bg-slate-50 p-4">
      <div className="card w-full max-w-sm p-6">
        <div className="mb-1 flex items-center gap-2 text-sm font-bold text-slate-900">
          <ShieldCheck size={16} /> Administrator sign-in
        </div>
        <div className="mb-5 text-xs text-slate-500">
          Only the administrator can add, edit or delete records.
        </div>
        <div className="flex flex-col gap-3">
          <label className="text-xs font-medium text-slate-600">
            Username
            <input
              className="input mt-1"
              autoFocus
              value={username}
              onChange={(ev) => setUsername(ev.target.value)}
              onKeyDown={(ev) => {
                if (ev.key === "Enter") void signIn();
              }}
            />
          </label>
          <label className="text-xs font-medium text-slate-600">
            Password
            <input
              className="input mt-1"
              type="password"
              value={password}
              onChange={(ev) => setPassword(ev.target.value)}
              onKeyDown={(ev) => {
                if (ev.key === "Enter") void signIn();
              }}
            />
          </label>
        </div>
        {error && (
          <div className="mt-3 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">
            {error}
          </div>
        )}
        <div className="mt-5">
          <button className="btn btn-primary w-full justify-center" disabled={busy} onClick={signIn}>
            <LogIn size={14} /> {busy ? "Signing in…" : "Sign in as admin"}
          </button>
        </div>
      </div>
    </div>
  );
}
