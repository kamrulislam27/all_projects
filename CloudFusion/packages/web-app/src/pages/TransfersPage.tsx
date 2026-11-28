import React from 'react';
import { motion } from 'framer-motion';
import { ArrowUp, ArrowDown, Pause, Play, X, Download, Upload, Filter, CheckCircle2, AlertCircle, PlayCircle, Clock, Search, ChevronRight, PauseCircle } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { cn } from '../lib/utils';

export function TransfersPage() {
  const [filter, setFilter] = React.useState<'all' | 'active' | 'completed' | 'failed'>('all');

  const transfers = [
    { 
      id: '1', 
      name: 'backup_20251125.zip', 
      type: 'upload', 
      source: 'Local Desktop /backups',
      destination: 'Google Drive /backups',
      size: 104857600,
      progress: 78,
      status: 'active',
      speed: '2.3 MB/s',
      timeAgo: '2 min ago',
      eta: '3 min left'
    },
    { 
      id: '2', 
      name: 'Q3_Report.pdf', 
      type: 'download', 
      source: 'OneDrive /Reports',
      destination: 'Local Downloads',
      size: 5242880,
      progress: 100,
      status: 'completed',
      speed: '-',
      timeAgo: '15 min ago',
      eta: '-'
    },
    { 
      id: '3', 
      name: 'presentation.pptx', 
      type: 'upload', 
      source: 'Local Documents',
      destination: 'Dropbox /Work',
      size: 8912384,
      progress: 100,
      status: 'completed',
      speed: '-',
      timeAgo: '32 min ago',
      eta: '-'
    },
    { 
      id: '4', 
      name: 'video_export.mp4', 
      type: 'download', 
      source: 'AWS S3 /videos',
      destination: 'Local Videos',
      size: 157286400,
      progress: 100,
      status: 'completed',
      speed: '-',
      timeAgo: '1 hour ago',
      eta: '-'
    },
    { 
      id: '5', 
      name: 'database_dump.sql.gz', 
      type: 'upload', 
      source: 'Local Data',
      destination: 'Google Drive /backups',
      size: 209715200,
      progress: 45,
      status: 'active',
      speed: '1.8 MB/s',
      timeAgo: '5 min ago',
      eta: '8 min left'
    },
    { 
      id: '6', 
      name: 'project_archive.tar.gz', 
      type: 'upload', 
      source: 'Local Projects',
      destination: 'OneDrive /Archives',
      size: 524288000,
      progress: 100,
      status: 'failed',
      speed: '-',
      timeAgo: '3 hours ago',
      eta: '-'
    }
  ];

  const formatSize = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
  };

  const filteredTransfers = transfers.filter(t => {
    if (filter === 'all') return true;
    return t.status === filter;
  });

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Transfers" 
        description="Monitor and manage file transfers"
        action={
          <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                           text-white rounded-lg transition-colors font-medium">
            <Upload className="h-4 w-4" /> Start Transfer
          </button>
        }
      />

      {/* Stats Overview */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        {[
          { label: 'Active Transfers', value: transfers.filter(t => t.status === 'active').length, icon: PlayCircle, color: '#635BFF' },
          { label: 'Completed Today', value: transfers.filter(t => t.status === 'completed').length, icon: CheckCircle2, color: '#10B981' },
          { label: 'Failed', value: transfers.filter(t => t.status === 'failed').length, icon: AlertCircle, color: '#EF4444' },
          { label: 'Total Transferred', value: '2.4 GB', icon: Clock, color: '#3B82F6' }
        ].map((stat, index) => (
          <div key={index} className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
            <div className="flex items-center gap-3 mb-2">
              <div className="h-8 w-8 rounded-lg flex items-center justify-center" style={{ backgroundColor: `${stat.color}20` }}>
                <stat.icon className="h-4 w-4" style={{ color: stat.color }} />
              </div>
              <span className="text-sm text-[var(--text-secondary)]">{stat.label}</span>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary]">{stat.value}</p>
          </div>
        ))}
      </div>

      {/* Filters */}
      <div className="flex items-center gap-2 p-4 bg-[var(--surface)] border border-[var(--border)] rounded-xl">
        <Search className="h-4 w-4 text-[var(--text-muted)]" />
        <input 
          type="text"
          placeholder="Search transfers..."
          className="flex-1 bg-transparent text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
        />
        <button className="flex items-center gap-2 px-3 py-1.5 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg text-sm text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors">
          <Filter className="h-4 w-4" /> Filter
        </button>
      </div>

      {/* Transfer Filters */}
      <div className="flex items-center gap-2 overflow-x-auto pb-2">
        {(['all', 'active', 'completed', 'failed'] as const).map((status) => (
          <button
            key={status}
            onClick={() => setFilter(status)}
            className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors whitespace-nowrap ${
              filter === status 
                ? 'bg-[var(--primary)] text-white' 
                : 'bg-[var(--surface-elevated)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
            }`}
          >
            {status.charAt(0).toUpperCase() + status.slice(1)}
          </button>
        ))}
      </div>

      {/* Transfer List */}
      <div className="space-y-3">
        {filteredTransfers.length === 0 ? (
          <div className="text-center py-12 bg-[var(--surface)] border border-[var(--border)] rounded-xl">
            <Clock className="h-12 w-12 mx-auto mb-4 text-[var(--text-muted)] opacity-50" />
            <p className="text-[var(--text-secondary)]">No transfers found</p>
          </div>
        ) : (
          filteredTransfers.map((transfer) => (
            <motion.div
              key={transfer.id}
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4"
            >
              <div className="flex items-start justify-between mb-3">
                <div className="flex items-center gap-3 flex-1">
                  {transfer.type === 'upload' ? (
                    <Upload className="h-5 w-5 text-[var(--success)] mt-0.5" />
                  ) : (
                    <Download className="h-5 w-5 text-[var(--primary)] mt-0.5" />
                  )}
                  <div className="flex-1 min-w-0">
                    <p className="font-medium text-[var(--text-primary)] truncate">{transfer.name}</p>
                    <div className="flex items-center gap-2 text-xs text-[var(--text-muted)] mt-1">
                      <span>{transfer.source}</span>
                      <ChevronRight className="h-3 w-3" />
                      <span>{transfer.destination}</span>
                    </div>
                  </div>
                </div>
                <span className={cn(
                  'px-2 py-1 rounded-full text-xs font-medium ml-4',
                  transfer.status === 'active' && 'bg-[var(--primary)]/10 text-[var(--primary)]',
                  transfer.status === 'completed' && 'bg-[var(--success)]/10 text-[var(--success)]',
                  transfer.status === 'failed' && 'bg-[var(--danger)]/10 text-[var(--danger)]'
                )}>
                  {transfer.status.charAt(0).toUpperCase() + transfer.status.slice(1)}
                </span>
              </div>

              <div className="space-y-2">
                {transfer.status === 'active' && (
                  <>
                    <div className="flex items-center justify-between text-sm">
                      <span className="text-[var(--text-secondary)]">{formatSize(transfer.size)} transferred</span>
                      <span className="text-[var(--text-primary)] font-medium">
                        {transfer.progress}% ({transfer.speed})
                      </span>
                    </div>
                    <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
                      <div 
                        className="h-full rounded-full transition-all duration-300"
                        style={{ width: `${transfer.progress}%`, backgroundColor: '#635BFF' }}
                      />
                    </div>
                  </>
                )}

                <div className="flex items-center justify-between text-xs text-[var(--text-muted)] pt-2 border-t border-[var(--border)]">
                  <span>{transfer.timeAgo}</span>
                  {transfer.eta !== '-' && transfer.status === 'active' && (
                    <span>ETA: {transfer.eta}</span>
                  )}
                  <div className="flex items-center gap-2">
                    {transfer.status === 'active' && (
                      <>
                        <button className="p-1 text-[var(--text-secondary)] hover:text-[var(--primary)] transition-colors" title="Pause">
                          <PauseCircle className="h-3 w-3" />
                        </button>
                        <button className="p-1 text-[var(--text-secondary)] hover:text-[var(--danger)] transition-colors" title="Cancel">
                          <AlertCircle className="h-3 w-3" />
                        </button>
                      </>
                    )}
                  </div>
                </div>
              </div>
            </motion.div>
          ))
        )}
      </div>

      {/* Summary */}
      <div className="text-center text-sm text-[var(--text-muted)] pt-4 border-t border-[var(--border)]">
        Showing {filteredTransfers.length} of {transfers.length} transfers
      </div>
    </motion.div>
  );
}
