import { useEffect, useState } from "react";
import { Save } from "lucide-react";
import { useApp } from "../context/AppContext";
import { apiPost } from "../lib/api";
import { AccessCard } from "./AccessCard";

export default function Settings() {
  const { settings, members, reload, toast, isAdmin } = useApp();
  const [currency, setCurrency] = useState(settings.currency);
  const [householdName, setHouseholdName] = useState(settings.householdName);
  const [accountingPeriod, setAccountingPeriod] = useState(settings.accountingPeriod);
  const [memberDrafts, setMemberDrafts] = useState(members);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setCurrency(settings.currency);
    setHouseholdName(settings.householdName);
    setAccountingPeriod(settings.accountingPeriod);
    setMemberDrafts(members);
  }, [settings, members]);

  const saveSettings = async () => {
    setBusy(true);
    try {
      await apiPost("updateSettings", {
        currency,
        householdName,
        accountingPeriod,
      });
      toast("Settings saved.");
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to save settings.", "error");
    } finally {
      setBusy(false);
    }
  };

  const saveMember = async (memberId: string, name: string, active: boolean) => {
    if (!name.trim()) {
      toast("Member name cannot be empty.", "error");
      return;
    }
    try {
      await apiPost("updateMember", { id: memberId, name: name.trim(), active });
      toast("Member updated.");
      await reload();
    } catch (err) {
      toast(err instanceof Error ? err.message : "Failed to update member.", "error");
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <h1 className="text-lg font-bold text-slate-900">Settings</h1>

      <div className="card p-4">
        <div className="mb-3 text-sm font-semibold text-slate-800">Household settings</div>
        <div className="grid gap-3 md:grid-cols-3">
          <div>
            <label className="mb-1 block text-xs text-slate-500">Currency symbol</label>
            <input className="input" value={currency} disabled={!isAdmin} onChange={(ev) => setCurrency(ev.target.value)} />
          </div>
          <div>
            <label className="mb-1 block text-xs text-slate-500">Household name</label>
            <input className="input" value={householdName} disabled={!isAdmin} onChange={(ev) => setHouseholdName(ev.target.value)} />
          </div>
          <div>
            <label className="mb-1 block text-xs text-slate-500">Accounting period</label>
            <input className="input" value={accountingPeriod} disabled={!isAdmin} onChange={(ev) => setAccountingPeriod(ev.target.value)} />
          </div>
        </div>
        {isAdmin && (
          <div className="mt-4">
            <button className="btn btn-primary" disabled={busy} onClick={saveSettings}>
              <Save size={14} /> {busy ? "Saving…" : "Save settings"}
            </button>
          </div>
        )}
      </div>

      <div className="card p-4">
        <div className="mb-3 text-sm font-semibold text-slate-800">Members</div>
        {memberDrafts.length === 0 ? (
          <div className="text-sm text-slate-500">No members configured yet.</div>
        ) : (
          <div className="flex flex-col gap-2">
            {memberDrafts.map((m) => (
              <div key={m.id} className="flex items-center gap-3">
                <input
                  className="input flex-1"
                  value={m.name}
                  disabled={!isAdmin}
                  onChange={(ev) =>
                    setMemberDrafts((prev) =>
                      prev.map((x) => (x.id === m.id ? { ...x, name: ev.target.value } : x))
                    )
                  }
                />
                <label className="flex items-center gap-2 text-sm text-slate-600">
                  <input
                    type="checkbox"
                    checked={m.active}
                    disabled={!isAdmin}
                    onChange={(ev) =>
                      setMemberDrafts((prev) =>
                        prev.map((x) => (x.id === m.id ? { ...x, active: ev.target.checked } : x))
                      )
                    }
                  />
                  Active
                </label>
                {isAdmin && (
                  <button className="btn btn-ghost" onClick={() => saveMember(m.id, m.name, m.active)}>
                    Save
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
        <div className="mt-3 text-xs text-slate-500">
          Renaming only changes the display name. Payments/expenses/settlements link by member ID, so names are safe to edit and history is preserved.
        </div>
      </div>

      <AccessCard />
    </div>
  );
}
