import React from 'react';
import { motion } from 'framer-motion';
import { 
  Palette, 
  Bell, 
  Shield, 
  User, 
  LogOut, 
  Download, 
  Smartphone, 
  Globe, 
  Lock, 
  Eye, 
  EyeOff,
  ChevronRight,
  Save,
  RefreshCw,
  Moon,
  Sun,
  Monitor,
  AlertCircle
} from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

type SettingSectionProps = {
  title: string;
  icon: React.ElementType;
  children: React.ReactNode;
};

function SettingSection({ title, icon: Icon, children }: SettingSectionProps) {
  return (
    <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl overflow-hidden">
      <div className="px-4 py-3 border-b border-[var(--border)] flex items-center gap-2 bg-[var(--surface-elevated)]">
        <Icon className="h-5 w-5 text-[var(--primary)]" />
        <h3 className="font-semibold text-[var(--text-primary)]">{title}</h3>
      </div>
      <div className="p-4">
        {children}
      </div>
    </div>
  );
}

function SettingToggle({ 
  label, 
  description, 
  checked, 
  onChange 
}: { 
  label: string; 
  description?: string; 
  checked: boolean; 
  onChange: (checked: boolean) => void;
}) {
  return (
    <div className="flex items-start justify-between py-3 border-b border-[var(--border)] last:border-0">
      <div>
        <p className="font-medium text-[var(--text-primary)]">{label}</p>
        {description && <p className="text-sm text-[var(--text-muted)] mt-1">{description}</p>}
      </div>
      <button
        onClick={() => onChange(!checked)}
        className={`relative w-12 h-6 rounded-full transition-colors ${checked ? 'bg-[var(--primary)]' : 'bg-[var(--text-muted)]/30'}`}
      >
        <span 
          className={`absolute top-1 left-1 w-4 h-4 bg-white rounded-full transition-transform ${checked ? 'translate-x-6' : 'translate-x-0'}`}
        />
      </button>
    </div>
  );
}

function SettingRadio({
  label,
  description,
  value,
  selected,
  onClick
}: {
  label: string;
  description?: string;
  value: string;
  selected: boolean;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className={`w-full flex items-start gap-3 p-3 rounded-lg border transition-colors ${
        selected 
          ? 'border-[var(--primary)] bg-[var(--primary)]/10' 
          : 'border-[var(--border)] hover:border-[var(--text-muted)]/50'
      }`}
    >
      <div className={`w-4 h-4 rounded-full border-2 flex items-center justify-center ${selected ? 'border-[var(--primary)]' : 'border-[var(--text-muted)]'}`}>
        {selected && <div className="w-2 h-2 bg-[var(--primary)] rounded-full" />}
      </div>
      <div className="flex-1 text-left">
        <p className={`font-medium ${selected ? 'text-[var(--primary)]' : 'text-[var(--text-primary)]'}`}>{label}</p>
        {description && <p className="text-sm text-[var(--text-muted)] mt-0.5">{description}</p>}
      </div>
    </button>
  );
}

function SettingInput({
  label,
  type = 'text',
  value,
  onChange,
  placeholder,
  icon: Icon
}: {
  label: string;
  type?: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  icon?: React.ElementType;
}) {
  const [showPassword, setShowPassword] = React.useState(false);
  
  return (
    <div className="py-3 border-b border-[var(--border)] last:border-0">
      <label className="block text-sm font-medium text-[var(--text-primary)] mb-2">{label}</label>
      <div className="relative">
        {Icon && (
          <Icon className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-[var(--text-muted)]" />
        )}
        <input
          type={showPassword ? 'text' : type}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={placeholder}
          className={`w-full bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg py-2.5 ${Icon ? 'pl-10' : 'pl-3'} pr-10 text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none focus:border-[var(--primary)] transition-colors`}
        />
        {type === 'password' && (
          <button
            type="button"
            onClick={() => setShowPassword(!showPassword)}
            className="absolute right-3 top-1/2 -translate-y-1/2 text-[var(--text-muted)] hover:text-[var(--text-primary)] transition-colors"
          >
            {showPassword ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
          </button>
        )}
      </div>
    </div>
  );
}

export function SettingsPage() {
  const [activeSection, setActiveSection] = React.useState('appearance');
  
  // Appearance state
  const [theme, setTheme] = React.useState('dark');
  const [density, setDensity] = React.useState('comfortable');
  
  // Notification state
  const [notificationsEnabled, setNotificationsEnabled] = React.useState(true);
  const [emailNotifications, setEmailNotifications] = React.useState(true);
  const [pushNotifications, setPushNotifications] = React.useState(false);
  const [transferUpdates, setTransferUpdates] = React.useState(true);
  const [securityAlerts, setSecurityAlerts] = React.useState(true);
  
  // Privacy state
  const [dataSharing, setDataSharing] = React.useState(false);
  const [analyticsTracking, setAnalyticsTracking] = React.useState(false);
  const [locationAccess, setLocationAccess] = React.useState(false);
  const [activityHistory, setActivityHistory] = React.useState(true);
  
  // Account state
  const [currentPassword, setCurrentPassword] = React.useState('');
  const [newPassword, setNewPassword] = React.useState('');
  const [confirmPassword, setConfirmPassword] = React.useState('');

  const renderSection = () => {
    switch (activeSection) {
      case 'appearance':
        return (
          <SettingSection title="Appearance" icon={Palette}>
            <div className="space-y-4">
              <div>
                <p className="text-sm font-medium text-[var(--text-primary)] mb-3">Theme</p>
                <div className="grid grid-cols-3 gap-3">
                  <SettingRadio
                    label="Dark"
                    description="Default dark theme"
                    value="dark"
                    selected={theme === 'dark'}
                    onClick={() => setTheme('dark')}
                  />
                  <SettingRadio
                    label="Light"
                    description="Bright light theme"
                    value="light"
                    selected={theme === 'light'}
                    onClick={() => setTheme('light')}
                  />
                  <SettingRadio
                    label="System"
                    description="Match system preference"
                    value="system"
                    selected={theme === 'system'}
                    onClick={() => setTheme('system')}
                  />
                </div>
              </div>

              <div>
                <p className="text-sm font-medium text-[var(--text-primary)] mb-3">Interface Density</p>
                <div className="grid grid-cols-2 gap-3">
                  <SettingRadio
                    label="Compact"
                    description="More content per screen"
                    value="compact"
                    selected={density === 'compact'}
                    onClick={() => setDensity('compact')}
                  />
                  <SettingRadio
                    label="Comfortable"
                    description="Default spacing"
                    value="comfortable"
                    selected={density === 'comfortable'}
                    onClick={() => setDensity('comfortable')}
                  />
                </div>
              </div>

              <div className="pt-4 border-t border-[var(--border)]">
                <SettingToggle
                  label="Show file size in details"
                  description="Display file sizes in list and grid views"
                  checked={true}
                  onChange={() => {}}
                />
                <SettingToggle
                  label="Enable animations"
                  description="Smooth transitions and effects"
                  checked={true}
                  onChange={() => {}}
                />
              </div>
            </div>
          </SettingSection>
        );

      case 'notifications':
        return (
          <SettingSection title="Notifications" icon={Bell}>
            <div className="space-y-2">
              <SettingToggle
                label="Enable notifications"
                description="Turn on all notification types"
                checked={notificationsEnabled}
                onChange={setNotificationsEnabled}
              />

              {notificationsEnabled && (
                <>
                  <SettingToggle
                    label="Email notifications"
                    description="Receive updates via email"
                    checked={emailNotifications}
                    onChange={setEmailNotifications}
                  />
                  <SettingToggle
                    label="Push notifications"
                    description="Browser and desktop push alerts"
                    checked={pushNotifications}
                    onChange={setPushNotifications}
                  />
                  <div className="pl-4 border-l-2 border-[var(--border)] mt-2">
                    <SettingToggle
                      label="Transfer status updates"
                      description="Get notified when transfers complete or fail"
                      checked={transferUpdates}
                      onChange={setTransferUpdates}
                    />
                    <SettingToggle
                      label="Security alerts"
                      description="Notifications for account security events"
                      checked={securityAlerts}
                      onChange={setSecurityAlerts}
                    />
                  </div>
                </>
              )}

              {!notificationsEnabled && (
                <div className="text-center py-4 text-[var(--text-muted)]">
                  Notifications are disabled. Enable them above to configure options.
                </div>
              )}
            </div>
          </SettingSection>
        );

      case 'privacy':
        return (
          <SettingSection title="Privacy & Security" icon={Shield}>
            <div className="space-y-2">
              <SettingToggle
                label="Share anonymous usage data"
                description="Help improve CloudFusion with anonymous analytics"
                checked={dataSharing}
                onChange={setDataSharing}
              />
              <SettingToggle
                label="Usage analytics tracking"
                description="Track feature usage for product improvements"
                checked={analyticsTracking}
                onChange={setAnalyticsTracking}
              />
              <SettingToggle
                label="Location access"
                description="Allow location-based features"
                checked={locationAccess}
                onChange={setLocationAccess}
              />
              <SettingToggle
                label="Keep activity history"
                description="Maintain complete audit log of actions"
                checked={activityHistory}
                onChange={setActivityHistory}
              />

              <div className="pt-4 border-t border-[var(--border)]">
                <button className="w-full py-2.5 px-4 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg text-[var(--text-primary)] hover:border-[var(--warning)] transition-colors flex items-center justify-center gap-2">
                  <Download className="h-4 w-4" />
                  Export my data
                </button>
                <button className="w-full py-2.5 px-4 mt-2 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg text-red-400 hover:border-red-400/50 transition-colors flex items-center justify-center gap-2">
                  <LogOut className="h-4 w-4" />
                  Delete my account
                </button>
              </div>
            </div>
          </SettingSection>
        );

      case 'account':
        return (
          <SettingSection title="Account & Security" icon={User}>
            <div className="space-y-2">
              <div className="flex items-center gap-4 mb-6 pb-4 border-b border-[var(--border)]">
                <div className="h-16 w-16 rounded-full bg-gradient-to-br from-[var(--primary)] to-[var(--secondary)] flex items-center justify-center text-white text-xl font-semibold">
                  JD
                </div>
                <div>
                  <p className="font-semibold text-[var(--text-primary)]">John Doe</p>
                  <p className="text-sm text-[var(--text-muted)]">john.doe@example.com</p>
                  <span className="inline-block mt-1 px-2 py-0.5 bg-[var(--primary)]/10 text-[var(--primary)] rounded-full text-xs font-medium">
                    Pro Plan
                  </span>
                </div>
              </div>

              <SettingInput
                label="Current password"
                type="password"
                value={currentPassword}
                onChange={setCurrentPassword}
                placeholder="Enter current password"
                icon={Lock}
              />
              <SettingInput
                label="New password"
                type="password"
                value={newPassword}
                onChange={setNewPassword}
                placeholder="Enter new password (min 8 characters)"
                icon={Lock}
              />
              <SettingInput
                label="Confirm new password"
                type="password"
                value={confirmPassword}
                onChange={setConfirmPassword}
                placeholder="Re-enter new password"
                icon={Lock}
              />

              {newPassword && newPassword.length > 0 && (
                <div className={`py-3 text-sm flex items-center gap-2 ${
                  newPassword.length >= 8 ? 'text-[var(--success)]' : 'text-[var(--warning)]'
                }`}>
                  {newPassword.length >= 8 ? <EyeOff className="h-4 w-4" /> : <AlertCircle className="h-4 w-4" />}
                  Password must be at least 8 characters long
                </div>
              )}

              <button className="w-full py-2.5 px-4 mt-4 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg font-medium transition-colors flex items-center justify-center gap-2">
                <Save className="h-4 w-4" />
                Update password
              </button>

              <div className="pt-4 mt-4 border-t border-[var(--border)]">
                <p className="text-sm font-medium text-[var(--text-primary)] mb-3">Connected devices</p>
                <div className="flex items-center justify-between p-3 bg-[var(--surface-elevated)] rounded-lg">
                  <div className="flex items-center gap-3">
                    <Smartphone className="h-4 w-4 text-[var(--text-muted)]" />
                    <div>
                      <p className="text-sm font-medium text-[var(--text-primary)]">iPhone 15 Pro</p>
                      <p className="text-xs text-[var(--text-muted)]">Last active: 2 hours ago</p>
                    </div>
                  </div>
                  <button className="text-xs text-[var(--primary)] hover:text-[var(--primary-hover)] transition-colors">
                    Revoke
                  </button>
                </div>
                <div className="flex items-center justify-between p-3 bg-[var(--surface-elevated)] rounded-lg mt-2">
                  <div className="flex items-center gap-3">
                    <Globe className="h-4 w-4 text-[var(--text-muted)]" />
                    <div>
                      <p className="text-sm font-medium text-[var(--text-primary)]">Chrome on Windows</p>
                      <p className="text-xs text-[var(--text-muted)]">This device</p>
                    </div>
                  </div>
                  <span className="px-2 py-0.5 bg-[var(--success)]/10 text-[var(--success)] rounded-full text-xs font-medium">
                    Active now
                  </span>
                </div>
              </div>
            </div>
          </SettingSection>
        );

      default:
        return null;
    }
  };

  const sections = [
    { id: 'appearance', label: 'Appearance', icon: Palette },
    { id: 'notifications', label: 'Notifications', icon: Bell },
    { id: 'privacy', label: 'Privacy & Security', icon: Shield },
    { id: 'account', label: 'Account & Security', icon: User },
  ];

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Settings" 
        description="Customize your CloudFusion experience"
      />

      <div className="grid grid-cols-1 lg:grid-cols-4 gap-6">
        {/* Sidebar navigation */}
        <div className="lg:col-span-1">
          <nav className="space-y-1">
            {sections.map((section) => (
              <button
                key={section.id}
                onClick={() => setActiveSection(section.id)}
                className={`w-full flex items-center gap-3 px-4 py-3 rounded-lg transition-colors ${
                  activeSection === section.id
                    ? 'bg-[var(--primary)] text-white'
                    : 'bg-[var(--surface-elevated)] text-[var(--text-secondary)] hover:bg-[var(--surface)] hover:text-[var(--text-primary)]'
                }`}
              >
                <section.icon className="h-5 w-5" />
                <span className="font-medium">{section.label}</span>
                {activeSection === section.id && (
                  <ChevronRight className="h-4 w-4 ml-auto opacity-70" />
                )}
              </button>
            ))}
          </nav>
        </div>

        {/* Content area */}
        <div className="lg:col-span-3">
          {renderSection()}
        </div>
      </div>
    </motion.div>
  );
}