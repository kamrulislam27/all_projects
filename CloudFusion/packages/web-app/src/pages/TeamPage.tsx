import React from 'react';
import { motion } from 'framer-motion';
import { Users, Plus, Mail, Search, Filter, ChevronRight, Settings, Shield, UserCheck, UserPlus, AlertCircle } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { cn } from '../lib/utils';

export function TeamPage() {
  const [searchQuery, setSearchQuery] = React.useState('');

  const teamMembers = [
    { id: '1', name: 'John Smith', email: 'john@example.com', role: 'Admin', avatar: 'JS', status: 'active' as const, joined: 'Jan 2025' },
    { id: '2', name: 'Sarah Johnson', email: 'sarah@example.com', role: 'Editor', avatar: 'SJ', status: 'active' as const, joined: 'Feb 2025' },
    { id: '3', name: 'Mike Wilson', email: 'mike@example.com', role: 'Viewer', avatar: 'MW', status: 'inactive' as const, joined: 'Mar 2025' },
    { id: '4', name: 'Emily Brown', email: 'emily@example.com', role: 'Editor', avatar: 'EB', status: 'active' as const, joined: 'Apr 2025' },
    { id: '5', name: 'David Lee', email: 'david@example.com', role: 'Viewer', avatar: 'DL', status: 'pending' as const, joined: '-' },
  ];

  const teamStats = [
    { label: 'Total Members', value: teamMembers.length, icon: Users },
    { label: 'Active Now', value: teamMembers.filter(m => m.status === 'active').length, icon: UserCheck, color: '#10B981' },
    { label: 'Pending Invites', value: teamMembers.filter(m => m.status === 'pending').length, icon: UserPlus, color: '#FCD34D' },
  ];

  const handleInvite = () => {
    console.log('Open invite modal');
  };

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="Team & Members" 
        description="Manage team members and permissions"
        action={
          <button 
            onClick={handleInvite}
            className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] text-white rounded-lg transition-colors font-medium"
          >
            <Plus className="h-4 w-4" /> Invite Member
          </button>
        }
      />

      {/* Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {teamStats.map((stat, index) => (
          <div key={index} className="bg-[var(--surface)] border border-[var(--border)] rounded-xl p-4">
            <div className="flex items-center gap-3 mb-2">
              <div className={`h-8 w-8 rounded-lg flex items-center justify-center ${stat.color ? 'text-[var(--success)]' : ''}`} style={{ backgroundColor: stat.color ? `${stat.color}20` : undefined }}>
                <stat.icon className="h-4 w-4" />
              </div>
              <span className="text-sm text-[var(--text-secondary)]">{stat.label}</span>
            </div>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stat.value}</p>
          </div>
        ))}
      </div>

      {/* Search & Filter */}
      <div className="flex items-center gap-3 p-4 bg-[var(--surface)] border border-[var(--border)] rounded-xl">
        <Search className="h-4 w-4 text-[var(--text-muted)]" />
        <input 
          type="text"
          placeholder="Search team members..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="flex-1 bg-transparent text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
        />
        <button className="flex items-center gap-2 px-3 py-1.5 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg text-sm text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors">
          <Filter className="h-4 w-4" /> Filter
        </button>
      </div>

      {/* Team Members */}
      <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl overflow-hidden">
        {teamMembers.filter(m => m.name.toLowerCase().includes(searchQuery.toLowerCase()) || m.email.toLowerCase().includes(searchQuery.toLowerCase())).map((member, index) => (
          <motion.div
            key={member.id}
            initial={{ opacity: 0, x: -20 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ delay: index * 0.05 }}
            className="flex items-center justify-between p-4 border-b border-[var(--border)] last:border-0 hover:bg-[var(--surface-elevated)] transition-colors"
          >
            <div className="flex items-center gap-4">
              <div className="h-12 w-12 rounded-full bg-gradient-to-br from-[var(--primary)] to-[var(--secondary)] flex items-center justify-center text-white font-semibold">
                {member.avatar}
              </div>
              <div>
                <p className="font-medium text-[var(--text-primary)]">{member.name}</p>
                <p className="text-sm text-[var(--text-muted)]">{member.email}</p>
              </div>
            </div>

            <div className="flex items-center gap-6">
              <span className={cn(
                'px-2 py-1 rounded-full text-xs font-medium',
                member.role === 'Admin' && 'bg-[var(--primary)]/10 text-[var(--primary)]',
                member.role === 'Editor' && 'bg-[var(--warning)]/10 text-[var(--warning)]',
                member.role === 'Viewer' && 'bg-[var(--text-muted)]/10 text-[var(--text-muted)]'
              )}>
                {member.role}
              </span>

              {member.status === 'active' ? (
                <span className="flex items-center gap-1 px-2 py-1 bg-[var(--success)]/10 text-[var(--success)] rounded-full text-xs font-medium">
                  Active
                </span>
              ) : member.status === 'pending' ? (
                <span className="px-2 py-1 bg-[var(--warning)]/10 text-[var(--warning)] rounded-full text-xs font-medium">Pending</span>
              ) : (
                <span className="flex items-center gap-1 px-2 py-1 bg-[var(--text-muted)]/10 text-[var(--text-muted)] rounded-full text-xs font-medium">Inactive</span>
              )}

              <span className="text-sm text-[var(--text-muted)]">{member.joined !== '-' ? `Joined ${member.joined}` : ''}</span>

              <button className="p-2 text-[var(--text-muted)] hover:text-[var(--primary)] transition-colors">
                <Settings className="h-4 w-4" />
              </button>
            </div>
          </motion.div>
        ))}
      </div>

      {/* Permissions Info */}
      <div className="bg-[var(--surface-elevated)] border border-[var(--border)] rounded-xl p-4 flex items-start gap-3">
        <Shield className="h-5 w-5 text-[var(--primary)] mt-0.5" />
        <div>
          <p className="font-medium text-sm text-[var(--text-primary])">Role Permissions</p>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-2 mt-2">
            <div className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span className="px-1.5 py-0.5 bg-[var(--primary)]/10 text-[var(--primary)] rounded">Admin</span>
              <span>Full access to all features and settings</span>
            </div>
            <div className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span className="px-1.5 py-0.5 bg-[var(--warning)]/10 text-[var(--warning)] rounded">Editor</span>
              <span>Can edit and share files, cannot manage team</span>
            </div>
            <div className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
              <span className="px-1.5 py-0.5 bg-[var(--text-muted)]/10 text-[var(--text-muted)] rounded">Viewer</span>
              <span>Read-only access to shared files</span>
            </div>
          </div>
        </div>
      </div>
    </motion.div>
  );
}

