import React from 'react';
import { motion } from 'framer-motion';
import { RefreshCw, Clock, Shield, Activity, Zap, ToggleLeft, ToggleRight, ChevronRight, Settings, CheckCircle2 } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

interface SyncSettings {
  enabled: boolean;
  autoSync: boolean;
  syncInterval: number;
  bidirectional: boolean;
  onlyWiFi: boolean;
  priorityFiles: string[];
  excludedFolders: string[];
  maxBandwidth: number;
}

export function SyncPage() {
  const [syncSettings, setSyncSettings] = React.useState<SyncSettings>({
    enabled: true,
    autoSync: true,
    syncInterval: 5, // minutes
    bidirectional: true,
    onlyWiFi: false,
    priorityFiles: ['important/*', 'work/*'],
    excludedFolders: ['.git', 'node_modules', '.cache'],
    maxBandwidth: 1024 // MB/hour
  });

  const recentSyncs = [
    { id: '1', name: 'Google Drive Sync', status: 'completed', items: 156, duration: '2m 34s', timeAgo: '15 min ago' },
    { id: '2', name: 'OneDrive Sync', status: 'completed', items: 89, duration: '1m 12s', timeAgo: '45 min ago' },
    { id: '3', name: 'Dropbox Sync', status: 'active', items: 34, duration: 'ongoing', timeAgo: 'currently' },
    { id: '4', name: 'AWS S3 Sync', status: 'pending', items: 0, duration: '-', timeAgo: 'scheduled for 1:00 PM' }
  ];

  const toggleSetting = (key: keyof SyncSettings) => {
    setSyncSettings(prev => ({ ...prev, [key]: !prev[key] }));
  };

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Synchronization" 
        description="Configure real-time file synchronization across devices"
        action={
          <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                           text-white rounded-lg transition-colors font-medium">
            <RefreshCw className="h-4 w-4" /> Sync Now
          </button>
        }
      />

      {/* Active Sync Status */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[
          { label: 'Sync Status', value: syncSettings.enabled ? 'Active' : 'Paused', icon: Activity, color: '#10B981' },
          { label: 'Files Synced Today', value: '2,847', icon: Zap, color: '#FCD34D' },
          { label: 'Sync Speed', value: '2.4 MB/s', icon: Clock, color: '#635BFF' }
        ].map((stat, index) => (
          <div key={index} className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
            <div className="flex items-center gap-3 mb-2">
              <div className="h-8 w-8 rounded-lg flex items-center justify-center" style={{ backgroundColor: `${stat.color}20` }}>
                <stat.icon className="h-4 w-4" style={{ color: stat.color }} />
              </div>
              <span className="text-sm text-[var(--text-secondary)]">{stat.label}</span>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stat.value}</p>
          </div>
        ))}
      </div>

      {/* Sync Settings */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
          <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
            <Settings className="h-5 w-5" /> Sync Settings
          </h2>
          
          <div className="space-y-4">
            {[
              { label: 'Enable Automatic Synchronization', key: 'enabled', icon: ToggleRight },
              { label: 'Auto-sync on device start', key: 'autoSync', icon: Clock },
              { label: 'Two-way sync (bidirectional)', key: 'bidirectional', icon: RefreshCw },
              { label: 'Only sync over Wi-Fi', key: 'onlyWiFi', icon: Shield }
            ].map((setting, index) => (
              <div key={index} className="flex items-center justify-between pb-4 border-b border-[var(--border)] last:border-0">
                <div className="flex items-center gap-3">
                  <setting.icon className="h-5 w-5 text-[var(--text-muted)]" />
                  <span className="text-sm font-medium text-[var(--text-primary)]">{setting.label}</span>
                </div>
                <button
                  onClick={() => toggleSetting(setting.key)}
                  className={`relative w-12 h-6 rounded-full transition-colors ${syncSettings[setting.key as keyof typeof syncSettings] ? 'bg-[var(--success)]' : 'bg-[var(--text-muted)]'}`}
                >
                  <div className={`absolute top-0.5 left-0.5 w-5 h-5 bg-white rounded-full transition-transform ${syncSettings[setting.key as keyof typeof syncSettings] ? 'translate-x-6' : 'translate-x-0'}`} />
                </button>
              </div>
            ))}

            <div className="pt-4">
              <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">Sync Interval (minutes)</label>
              <input 
                type="range" 
                min="1" 
                max="60" 
                value={syncSettings.syncInterval}
                onChange={(e) => setSyncSettings(prev => ({ ...prev, syncInterval: parseInt(e.target.value) }))}
                className="w-full h-2 bg-[var(--surface-elevated)] rounded-full appearance-none cursor-pointer accent-[var(--primary)]"
              />
              <div className="flex justify-between text-xs text-[var(--text-muted)] mt-1">
                <span>1 min</span>
                <span className="font-semibold text-[var(--primary)]">{syncSettings.syncInterval} min</span>
                <span>60 min</span>
              </div>
            </div>

            <div className="pt-4">
              <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">Max Bandwidth (MB/hour)</label>
              <input 
                type="range" 
                min="100" 
                max="5000" 
                step="100"
                value={syncSettings.maxBandwidth}
                onChange={(e) => setSyncSettings(prev => ({ ...prev, maxBandwidth: parseInt(e.target.value) }))}
                className="w-full h-2 bg-[var(--surface-elevated)] rounded-full appearance-none cursor-pointer accent-[var(--primary)]"
              />
              <div className="flex justify-between text-xs text-[var(--text-muted)] mt-1">
                <span>100 MB</span>
                <span className="font-semibold text-[var(--primary)]">{syncSettings.maxBandwidth} MB</span>
                <span>5 GB</span>
              </div>
            </div>
          </div>
        </div>

        <div className="space-y-6">
          {/* Priority Files */}
          <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
            <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
              <Zap className="h-5 w-5" /> Priority Files
            </h2>
            <p className="text-sm text-[var(--text-muted)] mb-3">
              These files are synced first, even during low bandwidth
            </p>
            <div className="space-y-2">
              {syncSettings.priorityFiles.map((pattern, index) => (
                <div key={index} className="flex items-center justify-between p-2 bg-[var(--surface-elevated)] rounded-lg">
                  <span className="text-sm text-[var(--text-primary)]">{pattern}</span>
                  <button className="p-1 text-[var(--text-muted)] hover:text-[var(--danger)] transition-colors">
                    <Settings className="h-4 w-4" />
                  </button>
                </div>
              ))}
            </div>
            <button className="w-full mt-3 py-2 text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] font-medium border border-dashed border-[var(--border)] rounded-lg hover:border-[var(--primary)] transition-colors">
              + Add Priority File
            </button>
          </div>

          {/* Excluded Folders */}
          <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
            <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
              <Shield className="h-5 w-5" /> Excluded Folders
            </h2>
            <p className="text-sm text-[var(--text-muted)] mb-3">
              These folders are never synced to save bandwidth
            </p>
            <div className="space-y-2">
              {syncSettings.excludedFolders.map((folder, index) => (
                <div key={index} className="flex items-center justify-between p-2 bg-[var(--surface-elevated)] rounded-lg">
                  <span className="text-sm text-[var(--text-primary)]">{folder}</span>
                  <button className="p-1 text-[var(--text-muted)] hover:text-[var(--danger)] transition-colors">
                    <Settings className="h-4 w-4" />
                  </button>
                </div>
              ))}
            </div>
            <button className="w-full mt-3 py-2 text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] font-medium border border-dashed border-[var(--border)] rounded-lg hover:border-[var(--primary)] transition-colors">
              + Add Exclusion
            </button>
          </div>
        </div>
      </div>

      {/* Recent Sync Activity */}
      <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Recent Sync Activity</h2>
        <div className="space-y-3">
          {recentSyncs.map((sync) => (
            <div key={sync.id} className="flex items-center justify-between p-3 bg-[var(--surface-elevated)] rounded-lg">
              <div className="flex items-center gap-3 flex-1">
                {sync.status === 'active' ? (
                  <RefreshCw className="h-5 w-5 text-[var(--primary)] animate-spin" />
                ) : sync.status === 'completed' ? (
                  <CheckCircle2 className="h-5 w-5 text-[var(--success)]" />
                ) : (
                  <Clock className="h-5 w-5 text-[var(--text-muted)]" />
                )}
                <div>
                  <p className="font-medium text-[var(--text-primary)]">{sync.name}</p>
                  <p className="text-sm text-[var(--text-muted)]">{sync.items > 0 ? `${sync.items} items` : 'Pending'}</p>
                </div>
              </div>
              <div className="text-right">
                <p className="text-sm font-medium text-[var(--text-primary)]">{sync.duration}</p>
                <p className="text-xs text-[var(--text-muted)]">{sync.timeAgo}</p>
              </div>
            </div>
          ))}
        </div>
      </div>
    </motion.div>
  );
}
