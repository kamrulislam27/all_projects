import React from 'react';
import { motion } from 'framer-motion';
import { TrendingUp, Download, Upload, Clock, Activity, BarChart3, Users, Globe } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { cn } from '../lib/utils';

export function AnalyticsPage() {
  const [selectedPeriod, setSelectedPeriod] = React.useState('7d');

  const metrics = [
    { label: 'Total Transfers', value: '1,247', change: '+12.5%', trend: 'up', icon: Download },
    { label: 'Data Uploaded', value: '847 GB', change: '+8.3%', trend: 'up', icon: Upload },
    { label: 'Data Downloaded', value: '1.2 TB', change: '+15.2%', trend: 'up', icon: Download },
    { label: 'Active Users', value: '47', change: '+5.0%', trend: 'up', icon: Users },
  ];

  const transferStats = [
    { day: 'Mon', uploads: 156, downloads: 234 },
    { day: 'Tue', uploads: 189, downloads: 278 },
    { day: 'Wed', uploads: 167, downloads: 245 },
    { day: 'Thu', uploads: 201, downloads: 312 },
    { day: 'Fri', uploads: 178, downloads: 267 },
    { day: 'Sat', uploads: 134, downloads: 189 },
    { day: 'Sun', uploads: 145, downloads: 201 },
  ];

  const storageTrend = [
    { month: 'May', used: 245 },
    { month: 'Jun', used: 278 },
    { month: 'Jul', used: 312 },
    { month: 'Aug', used: 298 },
    { month: 'Sep', used: 325 },
    { month: 'Oct', used: 340 },
    { month: 'Nov', used: 347.5 },
  ];

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Analytics" 
        description="Performance insights and usage statistics"
        action={
          <div className="flex items-center gap-2">
            {(['7d', '30d', '90d'] as const).map((period) => (
              <button
                key={period}
                onClick={() => setSelectedPeriod(period)}
                className={`px-3 py-1.5 text-sm font-medium rounded-lg transition-colors ${
                  selectedPeriod === period 
                    ? 'bg-[var(--primary)] text-white' 
                    : 'bg-[var(--surface-elevated)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
                }`}
              >
                {period}
              </button>
            ))}
          </div>
        }
      />

      {/* Metrics Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        {metrics.map((metric, index) => (
          <motion.div
            key={index}
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: index * 0.1 }}
            className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4"
          >
            <div className="flex items-center justify-between mb-2">
              <span className="text-sm text-[var(--text-secondary)]">{metric.label}</span>
              <div className="h-8 w-8 rounded-lg bg-[var(--primary)]/10 flex items-center justify-center">
                <metric.icon className="h-4 w-4 text-[var(--primary)]" />
              </div>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary])">{metric.value}</p>
            <p className={cn('text-xs font-medium mt-1', metric.trend === 'up' ? 'text-[var(--success)]' : 'text-[var(--danger)]')}>
              {metric.change} from last period
            </p>
          </motion.div>
        ))}
      </div>

      {/* Charts Row */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Transfer Activity Chart */}
        <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
          <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
            <TrendingUp className="h-5 w-5" /> Transfer Activity
          </h2>
          <div className="space-y-3">
            {transferStats.map((stat, index) => (
              <div key={index} className="flex items-center gap-4">
                <span className="text-sm text-[var(--text-secondary)] w-8">{stat.day}</span>
                <div className="flex-1 flex items-end gap-1 h-16">
                  <div 
                    className="bg-[var(--primary)] rounded-t transition-all duration-300 hover:bg-[var(--primary-hover)]"
                    style={{ width: '40%', height: `${(stat.uploads / 250) * 100}%` }}
                    title={`Uploads: ${stat.uploads}`}
                  />
                  <div 
                    className="bg-[var(--success)] rounded-t transition-all duration-300 hover:bg-[var(--success-hover)]"
                    style={{ width: '40%', height: `${(stat.downloads / 350) * 100}%` }}
                    title={`Downloads: ${stat.downloads}`}
                  />
                </div>
                <div className="flex items-center gap-2 text-xs">
                  <span className="w-3 h-3 bg-[var(--primary)] rounded"></span>
                  <span className="text-[var(--text-muted)]">{stat.uploads}</span>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Storage Growth Chart */}
        <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
          <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
            <BarChart3 className="h-5 w-5" /> Storage Growth
          </h2>
          <div className="space-y-4">
            {storageTrend.map((stat, index) => (
              <div key={index} className="flex items-center justify-between">
                <span className="text-sm text-[var(--text-secondary)]">{stat.month}</span>
                <div className="flex-1 mx-4">
                  <div className="h-2 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
                    <div 
                      className="h-full bg-gradient-to-r from-[var(--primary)] to-[var(--secondary)] rounded-full"
                      style={{ width: `${(stat.used / 400) * 100}%` }}
                    />
                  </div>
                </div>
                <span className="text-sm font-medium text-[var(--text-primary])">{stat.used} GB</span>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Usage by Service */}
      <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-6">
        <h2 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
          <Globe className="h-5 w-5" /> Usage by Service
        </h2>
        <div className="space-y-3">
          {[
            { name: 'Google Drive', usage: 156.3, color: '#4285F4' },
            { name: 'OneDrive', usage: 98.7, color: '#0078D4' },
            { name: 'Dropbox', usage: 65.2, color: '#1E88E5' },
            { name: 'AWS S3', usage: 27.3, color: '#FF9900' },
          ].map((service, index) => (
            <div key={index} className="flex items-center justify-between p-3 bg-[var(--surface-elevated)] rounded-lg">
              <span className="text-sm font-medium text-[var(--text-primary])">{service.name}</span>
              <div className="flex items-center gap-4">
                <div className="w-32 h-2 bg-[var(--text-muted)]/20 rounded-full overflow-hidden">
                  <div 
                    className="h-full rounded-full"
                    style={{ width: `${(service.usage / 200) * 100}%`, backgroundColor: service.color }}
                  />
                </div>
                <span className="text-sm font-semibold text-[var(--text-primary])">{service.usage} GB</span>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Performance Metrics */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[
          { label: 'Avg Upload Speed', value: '2.4 MB/s', icon: Upload },
          { label: 'Avg Download Speed', value: '5.8 MB/s', icon: Download },
          { label: 'Sync Success Rate', value: '98.7%', icon: Activity },
        ].map((metric, index) => (
          <div key={index} className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
            <div className="flex items-center gap-3 mb-2">
              <div className="h-8 w-8 rounded-lg bg-[var(--primary)]/10 flex items-center justify-center">
                <metric.icon className="h-4 w-4 text-[var(--primary)]" />
              </div>
              <span className="text-sm text-[var(--text-secondary)]">{metric.label}</span>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary])">{metric.value}</p>
          </div>
        ))}
      </div>
    </motion.div>
  );
}

