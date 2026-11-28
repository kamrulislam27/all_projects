import React from 'react'

import type { LucideIcon } from 'lucide-react';
import type { ComponentType } from 'react';
import { cn } from '../lib/utils';
import { Card, CardContent, CardHeader } from './Card';

interface ProviderInfo {
  name: string;
  icon: ComponentType<{ className?: string }>;
  color: string;
}

const providerConfig: Record<string, ProviderInfo> = {
  google_drive: {
    name: 'Google Drive',
    icon: ({ className }: { className?: string }) => (
      <svg className={className} viewBox="0 0 24 24" fill="currentColor">
        <path d="M12.5 3L6.5 24l5.5-3 5.5 3L18.5 7h-6z"/>
      </svg>
    ),
    color: 'from-[#0EA5E9] to-[#22D3EE]',
  },
  onedrive: {
    name: 'OneDrive',
    icon: ({ className }: { className?: string }) => (
      <svg className={className} viewBox="0 0 24 24" fill="currentColor">
        <path d="M3 12l9-9 9 9H3z"/>
      </svg>
    ),
    color: 'from-[#3B82F6] to-[#60A5FA]',
  },
  dropbox: {
    name: 'Dropbox',
    icon: ({ className }: { className?: string }) => (
      <svg className={className} viewBox="0 0 24 24" fill="currentColor">
        <rect x="3" y="7" width="18" height="10" rx="2"/>
        <path d="M6 7V5a2 2 0 012-2h8a2 2 0 012 2v2"/>
      </svg>
    ),
    color: 'from-[#0EA5E9] to-[#3B82F6]',
  },
};

interface ProviderCardProps {
  provider: string;
  name?: string;
  size?: 'sm' | 'md';
  showStatus?: boolean;
  status?: 'active' | 'pending' | 'failed';
  className?: string;
}

export function ProviderCard({ provider, name, size = 'md', showStatus = false, status, className }: ProviderCardProps) {
  const config = providerConfig[provider] || { name: provider, icon: ({ className }: { className?: string }) => <div className={className} /> };
  const Icon = config.icon;

  return (
    <Card 
      className={cn(
        'transition-all duration-200 hover:border-[var(--primary)] hover:shadow-lg',
        size === 'sm' ? 'p-4' : 'p-6',
        className
      )}
    >
      <CardHeader className="space-y-3">
        <div className="flex items-center gap-3">
          <div className={cn(
            'h-10 w-10 rounded-lg flex items-center justify-center gradient-primary text-white',
            size === 'sm' ? 'h-8 w-8' : ''
          )}>
            <Icon className="h-5 w-5" />
          </div>
          
          <div>
            <h3 className={cn('font-semibold text-[var(--text-primary)]', size === 'sm' ? 'text-sm' : 'text-base')}>
              {config.name}
            </h3>
            {name && (
              <p className={cn('text-[var(--text-muted)]', size === 'sm' ? 'text-xs' : 'text-sm')}>
                {name}
              </p>
            )}
          </div>
        </div>

        {showStatus && status && (
          <div className="mt-2">
            {status === 'active' && (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-[var(--success)]/10 text-[var(--success)]">
                Connected
              </span>
            )}
            {status === 'pending' && (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-[var(--warning)]/10 text-[var(--warning)]">
                Pending
              </span>
            )}
            {status === 'failed' && (
              <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-[var(--danger)]/10 text-[var(--danger)]">
                Failed
              </span>
            )}
          </div>
        )}
      </CardHeader>
    </Card>
  );
}
