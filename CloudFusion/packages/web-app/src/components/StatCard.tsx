import React from 'react';
import { cn } from '../lib/utils';

interface StatCardProps {
  label: string;
  value: string | number;
  icon?: React.ReactNode;
  trend?: {
    value: number;
    isPositive: boolean;
  };
  className?: string;
}

export function StatCard({ label, value, icon, trend, className }: StatCardProps) {
  return (
    <div
      className={cn(
        'rounded-xl bg-[var(--surface)] border border-[var(--border)] p-6',
        'transition-all duration-200 hover:border-[var(--primary)] hover:shadow-lg',
        className
      )}
    >
      <div className="flex items-start justify-between mb-4">
        <div className="space-y-1">
          <p className="text-sm text-[var(--text-secondary)] font-medium">{label}</p>
          <p className="text-3xl font-bold text-[var(--text-primary)]">{value}</p>
        </div>
        {icon && <div className="text-[var(--primary)]">{icon}</div>}
      </div>
      {trend && (
        <div className={cn(
          'flex items-center gap-1 text-sm font-medium',
          trend.isPositive ? 'text-[var(--success)]' : 'text-[var(--danger)]'
        )}>
          {trend.isPositive ? '↑' : '↓'}
          <span>{Math.abs(trend.value)}% from last month</span>
        </div>
      )}
    </div>
  );
}
