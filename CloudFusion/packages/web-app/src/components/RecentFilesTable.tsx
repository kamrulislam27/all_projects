import React from 'react';
import { cn } from '../lib/utils';
import { File, Folder, Image, Video, Music, Archive, Clock, Download, Upload } from 'lucide-react';

interface FileItem {
  id: string;
  name: string;
  type: 'file' | 'folder';
  size: number;
  modified: Date;
}

interface RecentFilesTableProps {
  files: FileItem[];
  onFileClick?: (file: FileItem) => void;
  className?: string;
}

export function RecentFilesTable({ files, onFileClick, className }: RecentFilesTableProps) {
  const formatSize = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
  };

  const formatDate = (date: Date) => {
    return new Intl.DateTimeFormat('en-US', { 
      month: 'short', 
      day: 'numeric', 
      hour: '2-digit', 
      minute: '2-digit' 
    }).format(date);
  };

  const getFileIcon = (name: string, type: 'file' | 'folder') => {
    if (type === 'folder') return <Folder className="h-5 w-5 text-[#FCD34D]" />;
    
    const ext = name.split('.').pop()?.toLowerCase() || '';
    if (['jpg', 'jpeg', 'png', 'gif', 'svg'].includes(ext)) return <Image className="h-5 w-5 text-[#F472B6]" />;
    if (['mp4', 'avi', 'mov', 'mkv'].includes(ext)) return <Video className="h-5 w-5 text-[#A78BFA]" />;
    if (['mp3', 'wav', 'ogg'].includes(ext)) return <Music className="h-5 w-5 text-[#FBBF24]" />;
    if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return <Archive className="h-5 w-5 text-[#6EE7B7]" />;
    return <File className="h-5 w-5 text-[var(--text-secondary)]" />;
  };

  return (
    <div className={cn('space-y-2', className)}>
      {files.length === 0 ? (
        <div className="text-center py-8 text-[var(--text-muted)]">
          <File className="h-12 w-12 mx-auto mb-2 opacity-50" />
          <p>No recent files</p>
        </div>
      ) : (
        files.map((file) => (
          <div
            key={file.id}
            onClick={() => onFileClick?.(file)}
            className={cn(
              'flex items-center gap-3 p-3 rounded-lg hover:bg-[var(--surface-elevated)] cursor-pointer',
              'transition-colors'
            )}
          >
            <div className="flex-shrink-0">
              {getFileIcon(file.name, file.type)}
            </div>
            <div className="flex-1 min-w-0">
              <p className="text-sm font-medium text-[var(--text-primary)] truncate">{file.name}</p>
              <p className="text-xs text-[var(--text-muted)]">{formatDate(file.modified)}</p>
            </div>
            <div className="flex items-center gap-4">
              <span className="text-xs text-[var(--text-secondary)] font-mono">
                {formatSize(file.size)}
              </span>
              {file.type === 'folder' && (
                <Folder className="h-4 w-4 text-[var(--text-muted)]" />
              )}
            </div>
          </div>
        ))
      )}
    </div>
  );
}

interface TransferActivityItem {
  id: string;
  name: string;
  type: 'upload' | 'download';
  size: number;
  progress: number;
  status: 'active' | 'completed' | 'failed';
  timeAgo: string;
}

interface TransferActivityListProps {
  transfers: TransferActivityItem[];
  className?: string;
}

export function TransferActivityList({ transfers, className }: TransferActivityListProps) {
  const formatSize = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
  };

  return (
    <div className={cn('space-y-3', className)}>
      {transfers.length === 0 ? (
        <div className="text-center py-8 text-[var(--text-muted)]">
          <Clock className="h-12 w-12 mx-auto mb-2 opacity-50" />
          <p>No recent transfers</p>
        </div>
      ) : (
        transfers.map((transfer) => (
          <div key={transfer.id} className="space-y-2">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2">
                {transfer.type === 'upload' ? (
                  <Upload className="h-4 w-4 text-[var(--success)]" />
                ) : (
                  <Download className="h-4 w-4 text-[var(--primary)]" />
                )}
                <span className="text-sm font-medium text-[var(--text-primary)]">
                  {transfer.name}
                </span>
              </div>
              <span className={cn(
                'text-xs px-2 py-0.5 rounded-full font-medium',
                transfer.status === 'active' && 'bg-[var(--primary)]/10 text-[var(--primary)]',
                transfer.status === 'completed' && 'bg-[var(--success)]/10 text-[var(--success)]',
                transfer.status === 'failed' && 'bg-[var(--danger)]/10 text-[var(--danger)]'
              )}>
                {transfer.status.charAt(0).toUpperCase() + transfer.status.slice(1)}
              </span>
            </div>
            <div className="flex items-center justify-between text-xs text-[var(--text-muted)]">
              <span>{formatSize(transfer.size)}</span>
              <span>{transfer.timeAgo}</span>
            </div>
            {transfer.status === 'active' && (
              <div className="h-1.5 bg-[var(--surface-elevated)] rounded-full overflow-hidden">
                <div 
                  className="h-full rounded-full transition-all duration-300"
                  style={{ width: `${transfer.progress}%`, backgroundColor: '#635BFF' }}
                />
              </div>
            )}
          </div>
        ))
      )}
    </div>
  );
}
