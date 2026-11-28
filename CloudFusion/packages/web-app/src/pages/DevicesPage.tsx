import React from 'react';
import { motion } from 'framer-motion';
import { HardDrive, Server, CheckCircle2, AlertCircle, Plus, Settings, RefreshCw, Eye, Monitor } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

export function DevicesPage() {
  const devices = [
    { id: '1', name: 'MacBook Pro 2025', type: 'laptop', status: 'connected', lastActive: 'Now', ip: '192.168.1.100', storageUsed: '45.2 GB' },
    { id: '2', name: 'iPhone 16 Pro', type: 'mobile', status: 'connected', lastActive: '5 min ago', ip: 'Local', storageUsed: '12.8 GB' },
    { id: '3', name: 'Dell XPS 15', type: 'desktop', status: 'disconnected', lastActive: '2 days ago', ip: '192.168.1.105', storageUsed: '78.5 GB' },
    { id: '4', name: 'iPad Air', type: 'tablet', status: 'pending', lastActive: '-', ip: '-', storageUsed: '-' },
  ];

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Devices" 
        description="Manage connected devices and virtual drives"
        action={
          <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors font-medium">
            <Plus className="h-4 w-4" /> Add Device
          </button>
        }
      />

      {/* Stats */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        {[
          { label: 'Total Devices', value: devices.length, icon: Monitor },
          { label: 'Connected', value: devices.filter(d => d.status === 'connected').length, icon: CheckCircle2, color: '#10B981' },
          { label: 'Disconnected', value: devices.filter(d => d.status === 'disconnected').length, icon: AlertCircle, color: '#FCD34D' },
          { label: 'Storage Total', value: '136.5 GB', icon: HardDrive, color: '#635BFF' },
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

      {/* Device List */}
      <div className="space-y-4">
        {devices.map((device) => (
          <motion.div
            key={device.id}
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ delay: device.id.indexOf('1') > -1 ? 0 : device.id.indexOf('2') > -1 ? 0.1 : 0.2 }}
          >
            <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
              <div className="flex items-start justify-between mb-3">
                <div className="flex items-center gap-3 flex-1">
                  <div className="h-12 w-12 rounded-lg bg-[var(--primary)]/10 flex items-center justify-center">
                    {device.type === 'laptop' ? (
                      <Monitor className="h-6 w-6 text-[var(--primary)]" />
                    ) : device.type === 'desktop' ? (
                      <Server className="h-6 w-6 text-[var(--primary)]" />
                    ) : (
                      <HardDrive className="h-6 w-6 text-[var(--primary)]" />
                    )}
                  </div>
                  <div>
                    <h3 className="font-semibold text-[var(--text-primary])">{device.name}</h3>
                    <p className="text-sm text-[var(--text-muted)] capitalize">{device.type}</p>
                  </div>
                </div>
                {device.status === 'connected' ? (
                  <span className="flex items-center gap-1 px-2 py-1 bg-[var(--success)]/10 text-[var(--success)] rounded-full text-xs font-medium">
                    <CheckCircle2 className="h-3 w-3" /> Connected
                  </span>
                ) : device.status === 'pending' ? (
                  <span className="px-2 py-1 bg-[var(--warning)]/10 text-[var(--warning)] rounded-full text-xs font-medium">Pending</span>
                ) : (
                  <span className="flex items-center gap-1 px-2 py-1 bg-[var(--text-muted)]/10 text-[var(--text-muted)] rounded-full text-xs font-medium">
                    Offline
                  </span>
                )}
              </div>

              {device.status === 'connected' && (
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4 pt-3 border-t border-[var(--border)]">
                  <div>
                    <p className="text-xs text-[var(--text-muted)] mb-1">IP Address</p>
                    <p className="font-mono text-sm text-[var(--text-primary])">{device.ip}</p>
                  </div>
                  <div>
                    <p className="text-xs text-[var(--text-muted)] mb-1">Storage Used</p>
                    <p className="font-semibold text-[var(--text-primary])">{device.storageUsed}</p>
                  </div>
                  <div>
                    <p className="text-xs text-[var(--text-muted)] mb-1">Last Active</p>
                    <p className="font-medium text-[var(--text-primary])">{device.lastActive}</p>
                  </div>
                  <div className="flex items-center gap-2 pt-4 justify-end">
                    <button className="p-2 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors" title="View Details">
                      <Eye className="h-4 w-4" />
                    </button>
                    <button className="p-2 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors" title="Settings">
                      <Settings className="h-4 w-4" />
                    </button>
                    <button className="p-2 text-[var(--text-muted)] hover:text-[var(--success)] transition-colors" title="Sync Now">
                      <RefreshCw className="h-4 w-4" />
                    </button>
                  </div>
                </div>
              )}

              {device.status !== 'connected' && (
                <div className="flex items-center justify-between pt-3 border-t border-[var(--border)]">
                  <p className="text-sm text-[var(--text-muted)]">Last active: {device.lastActive === '-' ? 'Never' : device.lastActive}</p>
                  <button className="px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors text-sm font-medium">
                    Connect
                  </button>
                </div>
              )}
            </div>
          </motion.div>
        ))}
      </div>
    </motion.div>
  );
}
