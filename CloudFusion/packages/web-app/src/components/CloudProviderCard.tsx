import React from 'react';
import { cn } from '../lib/utils';
import { Cloud, CheckCircle2, Circle } from 'lucide-react';

interface ProviderCardProps {
  provider: string;
  name: string;
  storageUsed: number; // in GB
  status: 'connected' | 'pending' | 'failed';
  color: string;
  onManage?: () => void;
  className?: string;
}

export function CloudProviderCard({ provider, name, storageUsed, status, color, onManage, className }: ProviderCardProps) {
  return (
    <div
      className={cn(
        'rounded-xl border border-[var(--border)] bg-[var(--surface)] p-6',
        'transition-all duration-200 hover:border-[var(--primary)] hover:shadow-lg',
        'hover:scale-[1.02]',
        className
      )}
    >
      <div className="flex items-start justify-between mb-4">
        <div className="flex items-center gap-3">
          <div 
            className="h-12 w-12 rounded-lg flex items-center justify-center text-white font-bold text-lg"
            style={{ backgroundColor: color }}
          >
            {name.charAt(0)}
          </div>
          <div>
            <h3 className="font-semibold text-[var(--text-primary)]">{name}</h3>
            <p className="text-sm text-[var(--text-secondary)] capitalize">{provider}</p>
          </div>
        </div>
        {status === 'connected' ? (
          <CheckCircle2 className="h-5 w-5 text-[var(--success)]" />
        ) : status === 'pending' ? (
          <Circle className="h-5 w-5 text-[var(--warning)]" />
        ) : (
          <div className="h-5 w-5 rounded-full bg-[var(--danger)]/20 flex items-center justify-center">
            <span className="text-xs text-[var(--danger)] font-bold">!</span>
          </div>
        )}
      </div>
      
      <div className="space-y-3">
        <div className="flex items-center justify-between text-sm">
          <span className="text-[var(--text-secondary)]">Storage</span>
          <span className="font-medium text-[var(--text-primary)]">{storageUsed.toFixed(1)} GB</span>
        </div>
        
        <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
          <div 
            className="h-full rounded-full"
            style={{ 
              width: `${Math.min((storageUsed / 100) * 100, 100)}%`,
              backgroundColor: color
            }}
          />
        </div>
      </div>
      
      {onManage && (
        <button
          onClick={onManage}
          className="mt-4 w-full py-2 px-4 rounded-lg bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                     text-white text-sm font-medium transition-colors"
        >
          Manage
        </button>
      )}
    </div>
  );
}
