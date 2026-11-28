import React from 'react';
import { motion } from 'framer-motion';
import { Monitor, HardDrive, Plus, Settings, ExternalLink, RefreshCw, CheckCircle2, AlertCircle } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

export function VirtualDrivePage() {
  const [drives, setDrives] = React.useState([
    { id: '1', name: 'Google Drive (G:)', provider: 'google_drive', path: 'C:\\CloudMount\\GD', status: 'mounted' as const, capacity: '156.3 GB', available: '89.2 GB' },
    { id: '2', name: 'OneDrive (O:)', provider: 'onedrive', path: 'C:\\CloudMount\\OD', status: 'mounted' as const, capacity: '98.7 GB', available: '54.3 GB' },
    { id: '3', name: 'Dropbox (D:)', provider: 'dropbox', path: 'C:\\CloudMount\\DB', status: 'unmounted' as const, capacity: '65.2 GB', available: '-' },
  ]);

  const toggleDrive = (driveId: string) => {
    setDrives(drives.map(d => 
      d.id === driveId ? { ...d, status: d.status === 'mounted' ? 'unmounted' : 'mounted' as const } : d
    ));
  };

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Virtual Drive" 
        description="Mount cloud storage as local drives"
        action={
          <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors font-medium">
            <Plus className="h-4 w-4" /> Mount New Drive
          </button>
        }
      />

      {/* Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[
          { label: 'Total Mounted', value: drives.filter(d => d.status === 'mounted').length, icon: Monitor },
          { label: 'Total Capacity', value: '254.5 GB', icon: HardDrive, color: '#635BFF' },
          { label: 'Available Space', value: '143.5 GB', icon: CheckCircle2, color: '#10B981' },
        ].map((stat, index) => (
          <div key={index} className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
            <div className="flex items-center gap-3 mb-2">
              <div className={`h-8 w-8 rounded-lg flex items-center justify-center ${stat.color ? 'text-[var(--success)]' : ''}`} style={{ backgroundColor: stat.color ? `${stat.color}20` : undefined }}>
                <stat.icon className="h-4 w-4" />
              </div>
              <span className="text-sm text-[var(--text-secondary)]">{stat.label}</span>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stat.value}</p>
          </div>
        ))}
      </div>

      {/* Drive List */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        {drives.map((drive) => (
          <motion.div
            key={drive.id}
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ delay: drive.id.indexOf('1') > -1 ? 0 : drive.id.indexOf('2') > -1 ? 0.1 : 0.2 }}
            className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4"
          >
            <div className="flex items-start justify-between mb-3">
              <div className="flex items-center gap-3">
                <div className="h-12 w-12 rounded-lg bg-gradient-to-br from-[var(--primary)] to-[var(--secondary)] flex items-center justify-center text-white font-bold text-lg">
                  {drive.name.charAt(0)}
                </div>
                <div>
                  <h3 className="font-semibold text-[var(--text-primary])">{drive.name}</h3>
                  <p className="text-sm text-[var(--text-muted)] capitalize">{drive.provider.replace('_', ' ')}</p>
                </div>
              </div>
              {drive.status === 'mounted' ? (
                <span className="flex items-center gap-1 px-2 py-1 bg-[var(--success)]/10 text-[var(--success)] rounded-full text-xs font-medium">
                  <CheckCircle2 className="h-3 w-3" /> Active
                </span>
              ) : (
                <span className="px-2 py-1 bg-[var(--text-muted)]/10 text-[var(--text-muted)] rounded-full text-xs font-medium">Offline</span>
              )}
            </div>

            {drive.status === 'mounted' && (
              <>
                <div className="space-y-2 mb-4">
                  <div className="flex justify-between text-sm">
                    <span className="text-[var(--text-muted)]">Capacity</span>
                    <span className="font-medium text-[var(--text-primary])">{drive.capacity}</span>
                  </div>
                  <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
                    <div 
                      className="h-full rounded-full"
                      style={{ width: `${(parseFloat(drive.available) / parseFloat(drive.capacity)) * 100}%` }}
                    />
                  </div>
                  <p className="text-xs text-[var(--text-muted)]">{drive.available} available</p>
                </div>

                <div className="space-y-2">
                  <p className="text-xs font-medium text-[var(--text-muted)] uppercase tracking-wider">Mount Path</p>
                  <div className="flex items-center justify-between p-2 bg-[var(--surface-elevated)] rounded-lg">
                    <code className="text-sm text-[var(--text-primary])">{drive.path}</code>
                    <button 
                      onClick={() => navigator.clipboard.writeText(drive.path)}
                      className="p-1 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors"
                      title="Copy path"
                    >
                      <ExternalLink className="h-3 w-3" />
                    </button>
                  </div>
                </div>

                <div className="flex items-center gap-2 mt-4">
                  <button 
                    onClick={() => toggleDrive(drive.id)}
                    className="flex-1 px-3 py-2 bg-[var(--danger)]/10 hover:bg-[var(--danger)] text-[var(--danger)] hover:text-white rounded-lg transition-colors text-sm font-medium"
                  >
                    Unmount
                  </button>
                  <button className="p-2 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors">
                    <RefreshCw className="h-4 w-4" />
                  </button>
                  <button className="p-2 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors">
                    <Settings className="h-4 w-4" />
                  </button>
                </div>
              </>
            )}

            {drive.status === 'unmounted' && (
              <div className="flex items-center justify-between pt-2">
                <p className="text-sm text-[var(--text-muted)]">{drive.path}</p>
                <button 
                  onClick={() => toggleDrive(drive.id)}
                  className="px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors text-sm font-medium"
                >
                  Mount
                </button>
              </div>
            )}
          </motion.div>
        ))}

        {/* Add New Drive */}
        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.3 }}
          className="rounded-xl border-2 border-dashed border-[var(--border)] p-6 flex flex-col items-center justify-center min-h-[200px] hover:border-[var(--primary)] hover:bg-[var(--surface-elevated)] transition-all cursor-pointer group"
        >
          <div className="h-12 w-12 rounded-xl bg-[var(--surface-elevated)] flex items-center justify-center mb-3 group-hover:scale-110 transition-transform">
            <Plus className="h-6 w-6 text-[var(--primary)]" />
          </div>
          <p className="text-sm font-semibold text-[var(--text-primary])">Add Drive</p>
        </motion.div>
      </div>

      {/* Info */}
      <div className="bg-[var(--surface-elevated)] border border-[var(--border)] rounded-xl p-4 flex items-start gap-3">
        <AlertCircle className="h-5 w-5 text-[var(--primary)] mt-0.5" />
        <div>
          <p className="font-medium text-sm text-[var(--text-primary])">Virtual Drive requires CloudFusion Desktop App</p>
          <p className="text-xs text-[var(--text-muted)] mt-1">Download the desktop application to mount and use your virtual drives locally.</p>
        </div>
      </div>
    </motion.div>
  );
}
