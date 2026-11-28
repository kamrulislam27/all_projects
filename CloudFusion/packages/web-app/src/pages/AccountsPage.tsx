import React, { useState } from "react";
import { motion } from "framer-motion";
import { Plus, Trash2, RefreshCw, Search, HardDrive } from "lucide-react";
import axios from "../lib/api";
import { Card, CardContent } from "../components/Card";
import { Button } from "../components/Button";

const providers = [
  { id: "google_drive", name: "Google Drive" },
  { id: "onedrive", name: "OneDrive" },
  { id: "dropbox", name: "Dropbox" },
];

export function AccountsPage() {
  const [accounts, setAccounts] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [showConnectModal, setShowConnectModal] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");

  React.useEffect(() => {
    loadAccounts();
  }, []);

  async function loadAccounts() {
    try {
      const response = await axios.get("/accounts");
      setAccounts(response.data || []);
    } catch (error) {
      console.error("Failed to load accounts:", error);
    } finally {
      setLoading(false);
    }
  }

  async function handleDisconnect(id: string) {
    try {
      await axios.delete(`/accounts/${id}`);
      setAccounts(accounts.filter(a => a.id !== id));
    } catch (error) {
      console.error("Failed to disconnect account:", error);
    }
  }

  async function handleRefresh(id: string) {
    try {
      await axios.post(`/accounts/${id}/refresh`);
      loadAccounts();
    } catch (error) {
      console.error("Failed to refresh account:", error);
    }
  }

  const filteredAccounts = accounts.filter(account =>
    account.provider.includes(searchQuery.toLowerCase()) ||
    account.name?.toLowerCase().includes(searchQuery.toLowerCase())
  );

  return (
    <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} className="p-6 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold text-[var(--text-primary)]">Cloud Accounts</h1>
          <p className="text-[var(--text-secondary)] mt-1">Manage your connected cloud storage providers</p>
        </div>
        <Button onClick={() => setShowConnectModal(true)}>
          <Plus className="h-4 w-4" />
          Connect Account
        </Button>
      </div>

      <div className="relative max-w-md">
        <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-[var(--text-muted)]" />
        <input
          type="text"
          placeholder="Search accounts..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="w-full pl-10 pr-4 py-2 rounded-lg bg-[var(--surface-elevated)] border border-transparent focus:border-[var(--border)] focus:ring-2 focus:ring-[var(--primary)] outline-none text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
        />
      </div>

      {loading ? (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {[1, 2, 3].map(i => (
            <Card key={i}>
              <CardContent className="animate-pulse space-y-4">
                <div className="flex items-center gap-4">
                  <div className="h-12 w-12 bg-[var(--surface-elevated)] rounded-lg" />
                  <div className="flex-1 space-y-2">
                    <div className="h-4 w-32 bg-[var(--surface-elevated)] rounded" />
                    <div className="h-3 w-24 bg-[var(--surface-elevated)] rounded" />
                  </div>
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      ) : filteredAccounts.length === 0 ? (
        <Card className="border-dashed border-2">
          <CardContent>
            <div className="flex flex-col items-center justify-center py-12 text-center">
              <HardDrive className="h-16 w-16 mb-4 text-[var(--text-muted)]" />
              <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-2">No Cloud Accounts Connected</h3>
              <p className="text-sm text-[var(--text-secondary)] max-w-md mb-6">Connect your first cloud account to start managing your files across platforms.</p>
              <Button onClick={() => setShowConnectModal(true)}>Connect Account</Button>
            </div>
          </CardContent>
        </Card>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {filteredAccounts.map((account, i) => (
            <motion.div key={account.id} initial={{ opacity: 0, scale: 0.95 }} animate={{ opacity: 1, scale: 1 }} transition={{ delay: i * 0.05 }}>
              <Card className="transition-all hover:border-[var(--primary)]">
                <CardContent>
                  <div className="flex items-start justify-between mb-4">
                    <div className="flex items-center gap-3">
                      <div className="h-10 w-10 rounded-lg bg-gradient-to-br from-[var(--primary)] to-[var(--secondary)] flex items-center justify-center">
                        <span className="text-white text-sm font-bold">{account.provider.charAt(0).toUpperCase()}</span>
                      </div>
                      <div>
                        <h3 className="font-semibold text-[var(--text-primary)]">{account.provider}</h3>
                        <p className="text-sm text-[var(--text-secondary)]">{account.name}</p>
                      </div>
                    </div>
                  </div>
                  <div className="flex gap-2">
                    <Button size="sm" variant="ghost" onClick={() => handleRefresh(account.id)} className="flex-1">
                      <RefreshCw className="h-4 w-4 mr-2" />Sync
                    </Button>
                    <Button size="sm" variant="outline" onClick={() => handleDisconnect(account.id)} className="flex-1 text-[var(--danger)] hover:text-[var(--danger)] hover:border-[var(--danger)]">
                      <Trash2 className="h-4 w-4 mr-2" />Remove
                    </Button>
                  </div>
                </CardContent>
              </Card>
            </motion.div>
          ))}
        </div>
      )}

      {showConnectModal && (
        <div className="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
          <Card className="max-w-md w-full">
            <CardContent>
              <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Connect Cloud Account</h3>
              <label className="block mb-4">
                <span className="text-sm font-medium text-[var(--text-secondary)]">Select Provider</span>
                <select
                  className="mt-1 w-full px-4 py-2 rounded-lg bg-[var(--surface-elevated)] border border-transparent focus:border-[var(--border)] focus:ring-2 focus:ring-[var(--primary)] outline-none text-[var(--text-primary)]"
                  defaultValue="google_drive"
                >
                  {providers.map(p => (
                    <option key={p.id} value={p.id}>{p.name}</option>
                  ))}
                </select>
              </label>
              <div className="flex gap-3">
                <Button className="flex-1">Connect Account</Button>
                <Button variant="outline" onClick={() => setShowConnectModal(false)} className="px-4">Cancel</Button>
              </div>
            </CardContent>
          </Card>
        </div>
      )}
    </motion.div>
  );
}
