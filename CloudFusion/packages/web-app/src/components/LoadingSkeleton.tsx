import React from 'react';


export function LoadingSkeleton() {
  return (
    <div className="p-6 animate-pulse space-y-4">
      <div className="h-8 w-48 bg-[var(--surface-elevated)] rounded" />
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {[1, 2, 3].map(i => (
          <div key={i} className="h-48 bg-[var(--surface-elevated)] rounded-xl" />
        ))}
      </div>
    </div>
  );
}

export function CardSkeleton() {
  return (
    <div className="rounded-xl border border-[var(--border)] bg-[var(--surface)] p-6 animate-pulse">
      <div className="h-5 w-32 bg-[var(--surface-elevated)] rounded mb-4" />
      <div className="space-y-2">
        <div className="h-4 w-full bg-[var(--surface-elevated)] rounded" />
        <div className="h-4 w-3/4 bg-[var(--surface-elevated)] rounded" />
      </div>
    </div>
  );
}

export function TableSkeleton({ rows = 5 }: { rows?: number }) {
  return (
    <div className="space-y-2">
      {[...Array(rows)].map((_, i) => (
        <div key={i} className="flex items-center gap-4 py-3 animate-pulse">
          <div className="h-8 w-8 bg-[var(--surface-elevated)] rounded-full" />
          <div className="flex-1 space-y-2">
            <div className="h-4 w-1/3 bg-[var(--surface-elevated)] rounded" />
            <div className="h-3 w-1/4 bg-[var(--surface-elevated)] rounded" />
          </div>
        </div>
      ))}
    </div>
  );
}

export function StatCardSkeleton() {
  return (
    <div className="rounded-xl border border-[var(--border)] bg-[var(--surface)] p-6 animate-pulse">
      <div className="flex items-center justify-between mb-4">
        <div className="h-4 w-20 bg-[var(--surface-elevated)] rounded" />
        <div className="h-8 w-8 bg-[var(--surface-elevated)] rounded-full" />
      </div>
      <div className="h-8 w-32 bg-[var(--surface-elevated)] rounded mb-2" />
      <div className="h-4 w-24 bg-[var(--surface-elevated)] rounded" />
    </div>
  );
}
