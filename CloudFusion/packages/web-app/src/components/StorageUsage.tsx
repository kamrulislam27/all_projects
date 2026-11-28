
import { cn } from '../lib/utils';

interface StorageUsageProps {
  used: number;
  total: number;
  showLabel?: boolean;
  showPercentage?: boolean;
  size?: 'sm' | 'md' | 'lg';
  className?: string;
}

const sizes = {
  sm: { barHeight: 'h-1.5', textSize: 'text-xs', labelSize: 'text-[0.65rem]' },
  md: { barHeight: 'h-2', textSize: 'text-sm', labelSize: 'text-sm' },
  lg: { barHeight: 'h-3', textSize: 'text-base', labelSize: 'text-lg' },
};

export function StorageUsage({ used, total, showLabel = true, showPercentage = true, size = 'md', className }: StorageUsageProps) {
  const percentage = Math.round((used / total) * 100);
  const remaining = total - used;
  const config = sizes[size];

  let colorClass = 'bg-[var(--success)]';
  if (percentage > 90) colorClass = 'bg-[var(--danger)]';
  else if (percentage > 75) colorClass = 'bg-[var(--warning)]';
  else if (percentage > 50) colorClass = 'bg-[var(--info)]';

  return (
    <div className={cn('space-y-2', className)}>
      {showPercentage && (
        <div className="flex items-center justify-between">
          <span className={cn('font-semibold text-[var(--text-primary)]', config.textSize)}>
            {formatBytes(used)} / {formatBytes(total)}
          </span>
          <span className={cn('text-[var(--text-secondary)] font-medium', config.labelSize)}>
            {percentage}% used
          </span>
        </div>
      )}

      <div className={cn("rounded-full bg-[var(--surface-elevated)] overflow-hidden", config.barHeight)}>
        <div
          className={cn(
            'h-full rounded-full transition-all duration-500 ease-out',
            colorClass,
            size === 'lg' ? 'shadow-lg shadow-[var(--primary)]/20' : ''
          )}
          style={{ width: `${percentage}%` }}
        />
      </div>

      {showLabel && (
        <p className={cn('text-center text-[var(--text-muted)]', config.labelSize)}>
          {formatBytes(remaining)} remaining
        </p>
      )}
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 Bytes';
  
  const k = 1024;
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
}
