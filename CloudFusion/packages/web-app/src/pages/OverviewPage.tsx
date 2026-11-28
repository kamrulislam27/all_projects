import React from 'react';
import { motion } from 'framer-motion';
import { 
  HardDrive, FileText, Download, Upload, Cloud, Users, Clock, 
  TrendingUp, Plus, ExternalLink, ChevronRight 
} from 'lucide-react';
import { StatCard } from '../components/StatCard';
import { StorageProgress, StorageBreakdown } from '../components/StorageProgress';
import { CloudProviderCard } from '../components/CloudProviderCard';
import { RecentFilesTable, TransferActivityList } from '../components/RecentFilesTable';
import { QuickActionsRow, QuickActionButton } from '../components/QuickActions';

export function OverviewPage() {
  const storage = {
    total: 1000, // GB
    used: 347.5, // GB
    available: 652.5 // GB
  };

  const accountStats = {
    connected: 3,
    pending: 1,
    total: 5
  };

  const transferStats = {
    active: 2,
    completedToday: 24,
    failed: 1
  };

  const storageCategories = [
    { label: 'Documents', size: 125.3, color: '#635BFF' },
    { label: 'Images', size: 89.2, color: '#F472B6' },
    { label: 'Videos', size: 76.8, color: '#A78BFA' },
    { label: 'Audio', size: 32.4, color: '#FBBF24' },
    { label: 'Other', size: 23.8, color: '#6EE7B7' }
  ];

  const providers = [
    { id: 1, provider: 'google_drive', name: 'Google Drive', storageUsed: 156.3, status: 'connected' as const, color: '#4285F4' },
    { id: 2, provider: 'onedrive', name: 'OneDrive', storageUsed: 98.7, status: 'connected' as const, color: '#0078D4' },
    { id: 3, provider: 'dropbox', name: 'Dropbox', storageUsed: 65.2, status: 'connected' as const, color: '#1E88E5' },
    { id: 4, provider: 'aws_s3', name: 'AWS S3', storageUsed: 27.3, status: 'pending' as const, color: '#FF9900' }
  ];

  const recentFiles = [
    { id: '1', name: 'Q4_Financial_Report.xlsx', type: 'file' as const, size: 2458624, modified: new Date(Date.now() - 3600000) },
    { id: '2', name: 'Project_Phoenix_Docs', type: 'folder' as const, size: 15728640, modified: new Date(Date.now() - 7200000) },
    { id: '3', name: 'presentation_final.pptx', type: 'file' as const, size: 8912384, modified: new Date(Date.now() - 14400000) },
    { id: '4', name: 'Vacation_Photos_2025', type: 'folder' as const, size: 524288000, modified: new Date(Date.now() - 86400000) },
    { id: '5', name: 'budget_2026.xlsx', type: 'file' as const, size: 1048576, modified: new Date(Date.now() - 172800000) }
  ];

  const recentTransfers = [
    { id: '1', name: 'backup_20251125.zip', type: 'upload' as const, size: 104857600, progress: 78, status: 'active' as const, timeAgo: '2 min ago' },
    { id: '2', name: 'Q3_Report.pdf', type: 'download' as const, size: 5242880, progress: 100, status: 'completed' as const, timeAgo: '15 min ago' },
    { id: '3', name: 'presentation.pptx', type: 'upload' as const, size: 8912384, progress: 100, status: 'completed' as const, timeAgo: '32 min ago' },
    { id: '4', name: 'video_export.mp4', type: 'download' as const, size: 157286400, progress: 100, status: 'completed' as const, timeAgo: '1 hour ago' }
  ];

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
      className="space-y-6"
    >
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-[var(--text-primary)]">Overview</h1>
          <p className="text-[var(--text-secondary)] mt-1">Welcome back! Here's your CloudFusion dashboard.</p>
        </div>
        <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                         text-white rounded-lg transition-colors font-medium">
          <Plus className="h-4 w-4" />
          Quick Actions
        </button>
      </div>

      {/* Quick Actions */}
      <QuickActionsRow />

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard
          label="Total Storage"
          value={`${storage.total.toLocaleString()} GB`}
          icon={<HardDrive className="h-6 w-6" />}
          trend={{ value: 12.5, isPositive: true }}
        />
        <StatCard
          label="Used Storage"
          value={`${storage.used.toFixed(1)} GB`}
          icon={<FileText className="h-6 w-6" />}
          trend={{ value: 8.3, isPositive: true }}
        />
        <StatCard
          label="Connected Accounts"
          value={accountStats.connected}
          icon={<Cloud className="h-6 w-6" />}
          trend={{ value: 2, isPositive: true }}
        />
        <StatCard
          label="Active Transfers"
          value={transferStats.active}
          icon={<TrendingUp className="h-6 w-6" />}
        />
      </div>

      {/* Storage Section */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <motion.div 
          initial={{ opacity: 0, x: -20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ delay: 0.1 }}
          className="lg:col-span-2 rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6"
        >
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-lg font-semibold text-[var(--text-primary)]">Storage Usage</h2>
            <button className="text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] font-medium flex items-center gap-1">
              View Details <ChevronRight className="h-4 w-4" />
            </button>
          </div>
          <StorageProgress used={storage.used} total={storage.total} />
          <div className="mt-8 pt-6 border-t border-[var(--border)]">
            <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-4">Breakdown by Category</h3>
            <StorageBreakdown categories={storageCategories} />
          </div>
        </motion.div>

        <motion.div 
          initial={{ opacity: 0, x: 20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ delay: 0.2 }}
          className="rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6"
        >
          <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Connected Accounts</h2>
          <div className="space-y-3">
            {providers.slice(0, 3).map((provider) => (
              <CloudProviderCard
                key={provider.id}
                provider={provider.provider}
                name={provider.name}
                storageUsed={provider.storageUsed}
                status={provider.status}
                color={provider.color}
                onManage={() => console.log(`Manage ${provider.name}`)}
              />
            ))}
          </div>
          <button className="w-full mt-4 py-2 text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] 
                           font-medium border border-dashed border-[var(--border)] rounded-lg hover:border-[var(--primary)]
                           transition-colors flex items-center justify-center gap-2">
            <Plus className="h-4 w-4" /> Add New Account
          </button>
        </motion.div>
      </div>

      {/* Files & Transfers */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <motion.div 
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.3 }}
          className="rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6"
        >
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-[var(--text-primary)]">Recent Files</h2>
            <button className="text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] font-medium flex items-center gap-1">
              View All <ExternalLink className="h-4 w-4" />
            </button>
          </div>
          <RecentFilesTable files={recentFiles} />
        </motion.div>

        <motion.div 
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.4 }}
          className="rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6"
        >
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-[var(--text-primary)]">Recent Transfers</h2>
            <button className="text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] font-medium flex items-center gap-1">
              View All <ExternalLink className="h-4 w-4" />
            </button>
          </div>
          <TransferActivityList transfers={recentTransfers} />
        </motion.div>
      </div>

      {/* Quick Actions Row - Bottom */}
      <motion.div 
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.5 }}
        className="rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6"
      >
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Quick Actions</h2>
        <div className="grid grid-cols-1 md:grid-cols-3 lg:grid-cols-6 gap-3">
          <QuickActionButton 
            label="Upload Files" 
            icon={<Upload className="h-5 w-5" />}
            onClick={() => console.log('Upload files')}
            color="primary"
          />
          <QuickActionButton 
            label="Connect Cloud" 
            icon={<Cloud className="h-5 w-5" />}
            onClick={() => console.log('Connect cloud')}
            color="warning"
          />
          <QuickActionButton 
            label="New Backup" 
            icon={<Clock className="h-5 w-5" />}
            onClick={() => console.log('New backup')}
            color="success"
          />
          <QuickActionButton 
            label="Start Sync" 
            icon={<TrendingUp className="h-5 w-5" />}
            onClick={() => console.log('Start sync')}
            color="primary"
          />
          <QuickActionButton 
            label="Devices" 
            icon={<Users className="h-5 w-5" />}
            onClick={() => window.location.href = '/devices'}
            color="primary"
          />
          <QuickActionButton 
            label="Analytics" 
            icon={<TrendingUp className="h-5 w-5" />}
            onClick={() => window.location.href = '/analytics'}
            color="primary"
          />
        </div>
      </motion.div>
    </motion.div>
  );
}
