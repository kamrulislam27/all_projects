import React from 'react';
import { cn } from '../lib/utils';

interface StorageProgressProps {
  used: number; // in GB
  total: number; // in GB
  className?: string;
}

export function StorageProgress({ used, total, className }: StorageProgressProps) {
  const percentage = Math.round((used / total) * 100);
  
  return (
    <div className={cn('space-y-3', className)}>
      <div className="flex items-center justify-between">
        <span className="text-sm text-[var(--text-secondary)]">Storage Usage</span>
        <span className="text-sm font-semibold text-[var(--text-primary)]">
          {used.toFixed(1)} GB of {total} GB ({percentage}%)
        </span>
      </div>
      <div className="h-3 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
        <div 
          className="h-full bg-gradient-to-r from-[var(--primary)] to-[var(--secondary)] rounded-full transition-all duration-500"
          style={{ width: `${percentage}%` }}
        />
      </div>
      <div className="flex justify-between text-xs text-[var(--text-muted)]">
        <span>Used</span>
        <span>{(total - used).toFixed(1)} GB free</span>
      </div>
    </div>
  );
}

interface StorageBreakdownProps {
  categories: Array<{ label: string; size: number; color: string }>;
}

export function StorageBreakdown({ categories }: StorageBreakdownProps) {
  const total = categories.reduce((sum, cat) => sum + cat.size, 0);
  
  return (
    <div className="space-y-4">
      {categories.map((category, index) => (
        <div key={index} className="space-y-2">
          <div className="flex items-center justify-between text-sm">
            <span className="text-[var(--text-secondary)]">{category.label}</span>
            <span className="text-[var(--text-primary)] font-medium">
              {category.size.toFixed(1)} GB
            </span>
          </div>
          <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
            <div 
              className="h-full rounded-full transition-all duration-500"
              style={{ 
                width: `${(category.size / total) * 100}%`,
                backgroundColor: category.color
              }}
            />
          </div>
        </div>
      ))}
    </div>
  );
}
