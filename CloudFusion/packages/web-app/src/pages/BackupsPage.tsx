import React from 'react';
import { motion } from 'framer-motion';
import { Shield, Clock, Download, Plus, FileText, CheckCircle2, AlertCircle } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

export function BackupsPage() {
  const [showBackupModal, setShowBackupModal] = React.useState(false);

  const backups = [
    { id: '1', name: 'Full System Backup - Nov 25, 2025', type: 'full', size: 4567891234, status: 'completed' as const, date: 'Nov 25, 2025', time: '02:00 AM' },
    { id: '2', name: 'Quick Backup - Documents', type: 'quick', size: 234567890, status: 'completed' as const, date: 'Nov 24, 2025', time: '10:00 PM' },
    { id: '3', name: 'Database Backup', type: 'database', size: 1234567890, status: 'failed' as const, date: 'Nov 24, 2025', time: '06:00 PM' },
    { id: '4', name: 'Cloud Storage Backup', type: 'cloud', size: 567890123, status: 'completed' as const, date: 'Nov 23, 2025', time: '12:00 AM' },
  ];

  const backupSchedule = [
    { day: 'Daily Full', time: '02:00 AM', enabled: true },
    { day: 'Weekly Incremental', time: 'Sunday, 03:00 AM', enabled: true },
    { day: 'Database Backup', time: 'Every 6 hours', enabled: true },
  ];

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Backups" 
        description="Create and manage automated backups"
        action={
          <button 
            onClick={() => setShowBackupModal(true)}
            className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors font-medium"
          >
            <Plus className="h-4 w-4" /> Create Backup
          </button>
        }
      />

      {/* Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[
          { label: 'Total Backups', value: backups.filter(b => b.status === 'completed').length, icon: Shield, color: '#635BFF' },
          { label: 'Last Backup', value: '2 hours ago', icon: Clock, color: '#10B981' },
          { label: 'Storage Used', value: '4.7 GB', icon: FileText, color: '#FCD34D' },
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

      {/* Backup History */}
      <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Backup History</h2>
        {backups.map((backup) => (
          <div key={backup.id} className="flex items-center justify-between p-3 bg-[var(--surface-elevated)] rounded-lg mb-2 last:mb-0 hover:bg-[var(--surface-hover)] transition-colors">
            <div className="flex items-center gap-3">
              {backup.status === 'completed' ? (
                <CheckCircle2 className="h-5 w-5 text-[var(--success)]" />
              ) : (
                <AlertCircle className="h-5 w-5 text-[var(--danger)]" />
              )}
              <div>
                <p className="font-medium text-[var(--text-primary)]">{backup.name}</p>
                <p className="text-sm text-[var(--text-muted)]">
                  {backup.type.charAt(0).toUpperCase() + backup.type.slice(1)} • {new Intl.NumberFormat('en-US', { maximumFractionDigits: 0 }).format(backup.size)} bytes
                </p>
              </div>
            </div>
            <button className="flex items-center gap-2 px-3 py-1.5 bg-[var(--primary)]/10 text-[var(--primary)] rounded-lg hover:bg-[var(--primary)] hover:text-white transition-colors">
              <Download className="h-4 w-4" /> Restore
            </button>
          </div>
        ))}
      </div>

      {/* Schedule */}
      <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Backup Schedule</h2>
        {backupSchedule.map((schedule, index) => (
          <div key={index} className="flex items-center justify-between py-3 border-b border-[var(--border)] last:border-0">
            <span className="font-medium text-[var(--text-primary])">{schedule.day}</span>
            <span className="text-sm text-[var(--text-secondary]">{schedule.time}</span>
            <label className="relative inline-flex items-center cursor-pointer">
              <input type="checkbox" defaultChecked={schedule.enabled} className="sr-only peer" />
              <div className="w-11 h-6 bg-[var(--surface-elevated)] peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-0.5 after:left-0.5 after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-[var(--success)]">
              </div>
            </label>
          </div>
        ))}
      </div>
    </motion.div>
  );
}
