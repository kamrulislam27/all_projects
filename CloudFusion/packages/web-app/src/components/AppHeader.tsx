
import { Search, Bell, HelpCircle, Sun, Moon } from 'lucide-react';
import { cn } from '../lib/utils';
import { useTheme } from '../lib/theme-provider';

interface AppHeaderProps {
  className?: string;
}

export function AppHeader({ className }: AppHeaderProps) {
  const { theme, toggleTheme } = useTheme();

  return (
    <header className={cn(
      'sticky top-0 z-50 border-b border-[var(--border)] bg-[var(--surface)]/80 backdrop-blur-xl',
      className
    )}>
      <div className="flex items-center justify-between h-16 px-6">
        {/* Search */}
        <div className="relative w-full max-w-md">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-[var(--text-muted)]" />
          <input
            type="text"
            placeholder="Search files, transfers, settings... (Ctrl + K)"
            className="w-full pl-10 pr-4 py-2 rounded-lg bg-[var(--surface-elevated)] border border-transparent focus:border-[var(--border)] focus:ring-2 focus:ring-[var(--primary)] outline-none transition-all text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
          />
        </div>

        {/* Right Actions */}
        <div className="flex items-center gap-3">
          {/* Theme Toggle */}
          <button
            onClick={toggleTheme}
            className="p-2 rounded-lg hover:bg-[var(--surface-hover)] transition-colors"
            title={`Switch to ${theme === 'dark' ? 'light' : 'dark'} mode`}
          >
            {theme === 'dark' ? (
              <Sun className="h-5 w-5 text-[var(--text-secondary)]" />
            ) : (
              <Moon className="h-5 w-5 text-[var(--text-secondary)]" />
            )}
          </button>

          {/* Notifications */}
          <button className="relative p-2 rounded-lg hover:bg-[var(--surface-hover)] transition-colors">
            <Bell className="h-5 w-5 text-[var(--text-secondary)]" />
            <span className="absolute top-1.5 right-1.5 h-2 w-2 rounded-full bg-[var(--danger)] animate-pulse" />
          </button>

          {/* Help */}
          <button className="p-2 rounded-lg hover:bg-[var(--surface-hover)] transition-colors">
            <HelpCircle className="h-5 w-5 text-[var(--text-secondary)]" />
          </button>

          {/* Divider */}
          <div className="w-px h-6 bg-[var(--border)] mx-1" />

          {/* User Profile */}
          <button className="flex items-center gap-3 pl-2 pr-1 py-1 rounded-lg hover:bg-[var(--surface-hover)] transition-colors">
            <div className="h-8 w-8 rounded-full bg-gradient-to-br from-[var(--primary)] to-[var(--secondary)] flex items-center justify-center">
              <span className="text-sm font-semibold text-white">JD</span>
            </div>
            <div className="hidden lg:block text-left">
              <p className="text-sm font-medium text-[var(--text-primary)]">John Doe</p>
              <p className="text-xs text-[var(--text-muted)]">Pro Plan</p>
            </div>
          </button>
        </div>
      </div>
    </header>
  );
}
