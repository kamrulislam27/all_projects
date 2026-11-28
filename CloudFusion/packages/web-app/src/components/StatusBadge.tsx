
import { CheckCircle2, XCircle, AlertCircle, Loader2 } from 'lucide-react';
import { cn } from '../lib/utils';

interface StatusBadgeProps {
  status: 'active' | 'inactive' | 'pending' | 'failed' | 'syncing' | 'connecting';
  label?: string;
  size?: 'sm' | 'md';
  className?: string;
}

const statusConfig = {
  active: { icon: CheckCircle2, color: 'status-success', label: 'Active' },
  inactive: { icon: XCircle, color: 'status-danger', label: 'Inactive' },
  pending: { icon: AlertCircle, color: 'status-warning', label: 'Pending' },
  failed: { icon: XCircle, color: 'status-danger', label: 'Failed' },
  syncing: { icon: Loader2, color: 'status-info', label: 'Syncing...' },
  connecting: { icon: AlertCircle, color: 'status-warning', label: 'Connecting' },
};

export function StatusBadge({ status, label, size = 'md', className }: StatusBadgeProps) {
  const config = statusConfig[status];
  const Icon = config.icon;
  
  return (
    <span className={cn(
      'inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-medium',
      config.color,
      size === 'sm' ? 'text-[0.65rem]' : '',
      className
    )}>
      {status === 'syncing' ? (
        <Icon className="h-3 w-3 animate-spin" />
      ) : (
        <Icon className="h-3 w-3" />
      )}
      <span>{label || config.label}</span>
    </span>
  );
}
