import React from 'react';
import { motion } from 'framer-motion';
import { FileText, Folder, Search, Filter, Grid3X3, List, Upload, Download, MoreVertical, ChevronRight, ArrowUpDown } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';

interface FileItem {
  id: string;
  name: string;
  type: 'file' | 'folder';
  size: number;
  modified: Date;
}

export function FilesPage() {
  const [viewMode, setViewMode] = React.useState<'grid' | 'list'>('list');
  const [selectedItems, setSelectedItems] = React.useState<Set<string>>(new Set());
  
  const mockFiles: FileItem[] = [
    { id: '1', name: 'Documents', type: 'folder', size: 0, modified: new Date(Date.now() - 86400000) },
    { id: '2', name: 'Images', type: 'folder', size: 0, modified: new Date(Date.now() - 172800000) },
    { id: '3', name: 'Videos', type: 'folder', size: 0, modified: new Date(Date.now() - 259200000) },
    { id: '4', name: 'Music', type: 'folder', size: 0, modified: new Date(Date.now() - 345600000) },
    { id: '5', name: 'Reports', type: 'folder', size: 0, modified: new Date(Date.now() - 432000000) },
    { id: '6', name: 'Q4_Financial_Report.xlsx', type: 'file', size: 2458624, modified: new Date(Date.now() - 3600000) },
    { id: '7', name: 'presentation_final.pptx', type: 'file', size: 8912384, modified: new Date(Date.now() - 7200000) },
    { id: '8', name: 'budget_2026.xlsx', type: 'file', size: 1048576, modified: new Date(Date.now() - 14400000) },
    { id: '9', name: 'Vacation_Photos_2025.zip', type: 'file', size: 524288000, modified: new Date(Date.now() - 28800000) }
  ];

  const formatSize = (bytes: number) => {
    if (bytes === 0) return '-';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
  };

  const formatDate = (date: Date) => {
    return new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric' }).format(date);
  };

  const handleSelectAll = () => {
    if (selectedItems.size === mockFiles.length) {
      setSelectedItems(new Set());
    } else {
      setSelectedItems(new Set(mockFiles.map(f => f.id)));
    }
  };

  const toggleSelect = (id: string) => {
    const newSet = new Set(selectedItems);
    if (newSet.has(id)) {
      newSet.delete(id);
    } else {
      newSet.add(id);
    }
    setSelectedItems(newSet);
  };

  return (
    <motion.div 
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-4"
    >
      <PageHeader 
        title="My Files" 
        description="Browse and manage your files"
        action={
          <button className="flex items-center gap-2 px-4 py-2 bg-[var(--primary)] hover:bg-[var(--primary-hover)] 
                           text-white rounded-lg transition-colors font-medium">
            <Upload className="h-4 w-4" /> Upload Files
          </button>
        }
      />

      {/* Toolbar */}
      <div className="flex items-center justify-between p-4 bg-[var(--surface)] border border-[var(--border)] rounded-xl">
        <div className="flex items-center gap-3 flex-1">
          <div className="relative flex-1 max-w-md">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 h-4 w-4 text-[var(--text-muted)]" />
            <input 
              type="text"
              placeholder="Search files..."
              className="w-full pl-10 pr-4 py-2 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-lg 
                         text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none focus:ring-2 
                         focus:ring-[var(--primary)]"
            />
          </div>
          <button className="flex items-center gap-2 px-3 py-2 bg-[var(--surface-elevated)] border border-[var(--border)] 
                           rounded-lg text-sm text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors">
            <Filter className="h-4 w-4" /> Filter
          </button>
        </div>
        
        <div className="flex items-center gap-2 ml-4">
          <button 
            onClick={() => setViewMode('grid')}
            className={`p-2 rounded-lg transition-colors ${viewMode === 'grid' ? 'bg-[var(--primary)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--surface-elevated)]'}`}
          >
            <Grid3X3 className="h-4 w-4" />
          </button>
          <button 
            onClick={() => setViewMode('list')}
            className={`p-2 rounded-lg transition-colors ${viewMode === 'list' ? 'bg-[var(--primary)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--surface-elevated)]'}`}
          >
            <List className="h-4 w-4" />
          </button>
        </div>
      </div>

      {/* File List/Grid */}
      {viewMode === 'list' ? (
        <div className="bg-[var(--surface)] border border-[var(--border)] rounded-xl overflow-hidden">
          {mockFiles.length === 0 ? (
            <div className="text-center py-12 text-[var(--text-muted)]">
              <Folder className="h-16 w-16 mx-auto mb-4 opacity-30" />
              <p>No files found</p>
            </div>
          ) : (
            <>
              <div className="grid grid-cols-12 gap-4 px-4 py-3 bg-[var(--surface-elevated)] border-b border-[var(--border)] text-sm font-medium text-[var(--text-secondary)]">
                <div className="col-span-1 flex items-center">
                  <input 
                    type="checkbox"
                    checked={selectedItems.size === mockFiles.length && mockFiles.length > 0}
                    onChange={handleSelectAll}
                    className="h-4 w-4 rounded border-[var(--border)] bg-[var(--surface-elevated)] text-[var(--primary)] focus:ring-[var(--primary)]"
                  />
                </div>
                <div className="col-span-6 flex items-center gap-2">
                  Name
                  <ArrowUpDown className="h-3 w-3" />
                </div>
                <div className="col-span-2 text-right">Size</div>
                <div className="col-span-2 text-right">Modified</div>
              </div>
              {mockFiles.map((file) => (
                <div 
                  key={file.id}
                  className={`grid grid-cols-12 gap-4 px-4 py-3 border-b border-[var(--border)] items-center hover:bg-[var(--surface-elevated)] transition-colors ${selectedItems.has(file.id) ? 'bg-[var(--surface-elevated)]' : ''}`}
                >
                  <div className="col-span-1 flex items-center">
                    <input 
                      type="checkbox"
                      checked={selectedItems.has(file.id)}
                      onChange={() => toggleSelect(file.id)}
                      className="h-4 w-4 rounded border-[var(--border)] bg-[var(--surface-elevated)] text-[var(--primary)] focus:ring-[var(--primary)]"
                    />
                  </div>
                  <div className="col-span-6 flex items-center gap-3">
                    {file.type === 'folder' ? (
                      <Folder className="h-5 w-5 text-[#FCD34D]" />
                    ) : (
                      <FileText className="h-5 w-5 text-[var(--text-secondary)]" />
                    )}
                    <span className="text-sm font-medium text-[var(--text-primary)]">{file.name}</span>
                  </div>
                  <div className="col-span-2 text-right text-sm text-[var(--text-secondary)]">
                    {formatSize(file.size)}
                  </div>
                  <div className="col-span-2 text-right text-sm text-[var(--text-muted)]">
                    {formatDate(file.modified)}
                  </div>
                </div>
              ))}
            </>
          )}
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
          {mockFiles.map((file) => (
            <div 
              key={file.id}
              className={`p-4 rounded-xl border transition-all duration-200 hover:shadow-lg cursor-pointer ${selectedItems.has(file.id) ? 'border-[var(--primary)] bg-[var(--surface-elevated)]' : 'border-[var(--border)] bg-[var(--surface)]'}`}
            >
              <div className="flex items-start justify-between mb-3">
                {file.type === 'folder' ? (
                  <Folder className="h-12 w-12 text-[#FCD34D]" />
                ) : (
                  <FileText className="h-12 w-12 text-[var(--text-secondary)]" />
                )}
                <button className="text-[var(--text-muted)] hover:text-[var(--text-primary)]">
                  <MoreVertical className="h-4 w-4" />
                </button>
              </div>
              <p className="text-sm font-medium text-[var(--text-primary)] truncate">{file.name}</p>
              <p className="text-xs text-[var(--text-muted)] mt-1">{formatDate(file.modified)}</p>
            </div>
          ))}
        </div>
      )}

      {/* Footer Stats */}
      <div className="flex items-center justify-between text-sm text-[var(--text-secondary)] px-4 py-3 bg-[var(--surface-elevated)] border border-[var(--border)] rounded-xl">
        <span>{mockFiles.length} items</span>
        <span>{selectedItems.size} selected</span>
      </div>
    </motion.div>
  );
}
