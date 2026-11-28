import React from 'react';
import { cn } from '../lib/utils';
import { Upload, Cloud, FilePlus, Shield, Zap, Settings } from 'lucide-react';

interface QuickActionProps {
  label: string;
  icon?: React.ReactNode;
  onClick: () => void;
  color?: 'primary' | 'success' | 'warning';
  className?: string;
}

export function QuickActionButton({ label, icon, onClick, color = 'primary', className }: QuickActionProps) {
  const colors = {
    primary: 'from-[var(--primary)] to-[var(--secondary)] hover:from-[#534be8] hover:to-[#2a6fd9]',
    success: 'from-[var(--success)] to-[#059669] hover:from-[#10B981] hover:to-[#059669]',
    warning: 'from-[var(--warning)] to-[#D97706] hover:from-[#F59E0B] hover:to-[#D97706]',
  };

  return (
    <button
      onClick={onClick}
      className={cn(
        'flex flex-col items-center justify-center gap-2 p-4 rounded-xl',
        'bg-gradient-to-br', colors[color],
        'text-white font-medium transition-all duration-200 hover:shadow-lg hover:scale-[1.02]',
        'active:scale-[0.98]',
        className
      )}
    >
      {icon || <Upload className="h-6 w-6" />}
      <span>{label}</span>
    </button>
  );
}

export function QuickActionsRow() {
  return (
    <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
      <QuickActionButton 
        label="Upload Files" 
        icon={<Upload className="h-6 w-6" />}
        onClick={() => console.log('Upload clicked')}
        color="primary"
      />
      <QuickActionButton 
        label="Connect Cloud" 
        icon={<Cloud className="h-6 w-6" />}
        onClick={() => console.log('Connect cloud clicked')}
        color="warning"
      />
      <QuickActionButton 
        label="New Backup" 
        icon={<Shield className="h-6 w-6" />}
        onClick={() => console.log('Backup clicked')}
        color="success"
      />
      <QuickActionButton 
        label="Settings" 
        icon={<Settings className="h-6 w-6" />}
        onClick={() => window.location.href = '/settings'}
        color="primary"
      />
    </div>
  );
}
