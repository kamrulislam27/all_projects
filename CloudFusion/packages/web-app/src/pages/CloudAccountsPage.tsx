import React from 'react';
import { motion } from 'framer-motion';
import { Cloud, Plus, ExternalLink, ChevronRight, CheckCircle2, AlertCircle, RefreshCw } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { CloudProviderCard } from '../components/CloudProviderCard';

export function CloudAccountsPage() {
  const [showConnectModal, setShowConnectModal] = React.useState(false);

  const providers = [
    { 
      id: 'google_drive', 
      name: 'Google Drive', 
      storageUsed: 156.3, 
      status: 'connected' as const, 
      color: '#4285F4',
      displayName: 'Google Drive (john@example.com)'
    },
    { 
      id: 'onedrive', 
      name: 'OneDrive', 
      storageUsed: 98.7, 
      status: 'connected' as const, 
      color: '#0078D4',
      displayName: 'Microsoft OneDrive (john@example.com)'
    },
    { 
      id: 'dropbox', 
      name: 'Dropbox', 
      storageUsed: 65.2, 
      status: 'connected' as const, 
      color: '#1E88E5',
      displayName: 'Dropbox (john@example.com)'
    },
    { 
      id: 'aws_s3', 
      name: 'AWS S3', 
      storageUsed: 27.3, 
      status: 'pending' as const, 
      color: '#FF9900',
      displayName: 'Amazon S3 (Pending setup)'
    },
  ];

  const handleConnect = (providerId: string) => {
    console.log(`Connecting to ${providerId}`);
    setShowConnectModal(false);
  };

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Cloud Accounts" 
        description="Connect and manage your cloud storage providers"
        action={
          <button 
            onClick={() => setShowConnectModal(true)}
            className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                     text-white rounded-lg transition-colors font-medium"
          >
            <Plus className="h-4 w-4" /> Connect Account
          </button>
        }
      />

      {/* Connected Accounts */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {providers.filter(p => p.status === 'connected').map((provider) => (
          <motion.div
            key={provider.id}
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ delay: provider.id.indexOf('google') > -1 ? 0 : provider.id.indexOf('one') > -1 ? 0.1 : 0.2 }}
          >
            <CloudProviderCard
              provider={provider.id}
              name={provider.displayName}
              storageUsed={provider.storageUsed}
              status={provider.status}
              color={provider.color}
              onManage={() => console.log(`Manage ${provider.name}`)}
            />
            
            {/* Account Actions */}
            <div className="mt-3 flex items-center justify-between px-4">
              <button 
                onClick={() => console.log(`View details for ${provider.id}`)}
                className="flex items-center gap-1 text-sm text-[var(--primary)] hover:text-[var(--primary-hover)] transition-colors"
              >
                View Details <ChevronRight className="h-3 w-3" />
              </button>
              <div className="flex items-center gap-2">
                <button 
                  onClick={() => console.log(`Sync ${provider.name}`)}
                  className="p-1.5 text-[var(--text-secondary)] hover:text-[var(--primary)] rounded-lg hover:bg-[var(--surface-elevated)] transition-colors"
                  title="Sync now"
                >
                  <RefreshCw className="h-4 w-4" />
                </button>
                <button 
                  onClick={() => console.log(`Disconnect ${provider.name}`)}
                  className="p-1.5 text-[var(--text-muted)] hover:text-[var(--danger)] rounded-lg hover:bg-[var(--surface-elevated)] transition-colors"
                  title="Disconnect account"
                >
                  <ExternalLink className="h-4 w-4" />
                </button>
              </div>
            </div>
          </motion.div>
        ))}

        {/* Add New Account Card */}
        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.3 }}
          className="rounded-xl border-2 border-dashed border-[var(--border)] p-6 flex flex-col items-center justify-center 
                   min-h-[200px] hover:border-[var(--primary)] hover:bg-[var(--surface-elevated)] transition-all cursor-pointer group"
          onClick={() => setShowConnectModal(true)}
        >
          <div className="h-16 w-16 rounded-xl bg-[var(--surface-elevated)] flex items-center justify-center mb-4 
                         group-hover:scale-110 transition-transform">
            <Cloud className="h-8 w-8 text-[var(--primary)]" />
          </div>
          <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-2">Connect Cloud Account</h3>
          <p className="text-sm text-[var(--text-muted)] text-center max-w-xs">
            Add support for Google Drive, OneDrive, Dropbox, AWS S3, and more
          </p>
        </motion.div>
      </div>

      {/* Pending Connections */}
      {providers.filter(p => p.status === 'pending').length > 0 && (
        <div className="mt-8">
          <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Pending Connections</h2>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            {providers.filter(p => p.status === 'pending').map((provider) => (
              <motion.div
                key={provider.id}
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                className="rounded-xl border border-[var(--border)] bg-[var(--surface)] p-6"
              >
                <div className="flex items-start justify-between mb-4">
                  <div className="flex items-center gap-3">
                    <div 
                      className="h-12 w-12 rounded-lg flex items-center justify-center text-white font-bold text-lg"
                      style={{ backgroundColor: provider.color }}
                    >
                      {provider.name.charAt(0)}
                    </div>
                    <div>
                      <p className="font-semibold text-[var(--text-primary)]">{provider.displayName}</p>
                      <p className="text-sm text-[var(--text-secondary)] capitalize">{provider.id.replace('_', ' ')}</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-1 px-2 py-1 bg-[var(--warning)]/10 text-[var(--warning)] rounded-full text-xs font-medium">
                    <AlertCircle className="h-3 w-3 mr-1" />
                    Pending
                  </div>
                </div>
                
                <p className="text-sm text-[var(--text-muted)] mb-4">
                  Set up {provider.name} to sync your cloud storage
                </p>
                
                <div className="space-y-2">
                  <button 
                    onClick={() => handleConnect(provider.id)}
                    className="w-full py-2 px-4 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                             text-white rounded-lg font-medium transition-colors"
                  >
                    Complete Setup
                  </button>
                  <button 
                    onClick={() => console.log(`Cancel ${provider.name} setup`)}
                    className="w-full py-2 px-4 bg-transparent border border-[var(--border)] hover:bg-[var(--surface-elevated)] 
                             text-[var(--text-secondary)] rounded-lg font-medium transition-colors"
                  >
                    Cancel
                  </button>
                </div>
              </motion.div>
            ))}
          </div>
        </div>
      )}

      {/* Storage Summary */}
      <div className="mt-8">
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Cloud Storage Usage</h2>
        <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            {providers.filter(p => p.status === 'connected').map((provider) => (
              <div key={provider.id} className="space-y-2">
                <div className="flex items-center justify-between">
                  <span className="text-sm font-medium text-[var(--text-secondary)]">{provider.name}</span>
                  <span className="text-sm font-semibold text-[var(--text-primary)]">{provider.storageUsed.toFixed(1)} GB</span>
                </div>
                <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
                  <div 
                    className="h-full rounded-full transition-all duration-500"
                    style={{ 
                      width: `${Math.min((provider.storageUsed / 100) * 100, 100)}%`,
                      backgroundColor: provider.color
                    }}
                  />
                </div>
              </div>
            ))}
          </div>
          
          <div className="mt-6 pt-6 border-t border-[var(--border)] flex items-center justify-between">
            <div>
              <p className="text-sm text-[var(--text-secondary)]">Total Cloud Storage</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {providers.filter(p => p.status === 'connected').reduce((sum, p) => sum + p.storageUsed, 0).toFixed(1)} GB / 498.5 GB
              </p>
            </div>
            <button className="flex items-center gap-2 px-4 py-2 bg-[var(--surface-elevated)] border border-[var(--border)] 
                             rounded-lg text-sm text-[var(--text-primary)] hover:bg-[var(--surface-hover)] transition-colors">
              <ExternalLink className="h-4 w-4" /> View All Storage
            </button>
          </div>
        </div>
      </div>
    </motion.div>
  );
}
