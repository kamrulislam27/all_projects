//! File system watching for real-time sync triggers.

use std::path::PathBuf;
use std::sync::Arc;
use tracing::{error, warn};
use uuid::Uuid;

/// Configuration for file watching
#[derive(Debug, Clone)]
pub struct WatcherConfig {
    /// Path to watch (can be local or virtual)
    pub path: PathBuf,
    /// Include subdirectories
    pub recursive: bool,
    /// File extensions to monitor (empty = all)
    pub include_extensions: Vec<String>,
    /// Patterns to exclude (glob patterns)
    pub exclude_patterns: Vec<String>,
    /// Delay between changes before emitting event (ms)
    pub debounce_delay_ms: u64,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            path: PathBuf::from("/"),
            recursive: true,
            include_extensions: vec![], // empty = all extensions
            exclude_patterns: vec![
                ".git".to_string(),
                ".DS_Store".to_string(),
                "Thumbs.db".to_string(),
                "*.tmp".to_string(),
                "*.swp".to_string(),
            ],
            debounce_delay_ms: 1000, // 1 second debounce
        }
    }
}

impl WatcherConfig {
    /// Create new config with path
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            ..Default::default()
        }
    }

    /// Set recursive watching
    pub fn recursive(mut self, recursive: bool) -> Self {
        self.recursive = recursive;
        self
    }

    /// Set file extensions to monitor
    pub fn with_extensions(mut self, extensions: Vec<String>) -> Self {
        self.include_extensions = extensions;
        self
    }

    /// Add exclude pattern
    pub fn with_exclude(mut self, pattern: String) -> Self {
        self.exclude_patterns.push(pattern);
        self
    }
}

/// Event type for file system changes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchEventType {
    Created,
    Modified,
    Deleted,
    MovedBefore,
    MovedAfter,
    Rename,
}

impl std::fmt::Display for WatchEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WatchEventType::Created => write!(f, "created"),
            WatchEventType::Modified => write!(f, "modified"),
            WatchEventType::Deleted => write!(f, "deleted"),
            WatchEventType::MovedBefore => write!(f, "moved_before"),
            WatchEventType::MovedAfter => write!(f, "moved_after"),
            WatchEventType::Rename => write!(f, "rename"),
        }
    }
}

/// File system watch event with metadata
#[derive(Debug, Clone)]
pub struct WatchEvent {
    /// Unique event ID
    pub id: Uuid,
    /// Event type
    pub event_type: WatchEventType,
    /// File path that changed
    pub path: PathBuf,
    /// Parent directory of the changed file
    pub parent: Option<PathBuf>,
    /// Timestamp of change detection
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Whether this triggered debounce coalescing
    pub debounced: bool,
}

impl WatchEvent {
    /// Create a new watch event
    pub fn new(event_type: WatchEventType, path: PathBuf) -> Self {
        let parent = path.parent().map(|p| p.to_path_buf());
        Self {
            id: Uuid::new_v4(),
            event_type,
            path,
            parent,
            timestamp: chrono::Utc::now(),
            debounced: false,
        }
    }

    /// Get the file name from the path
    pub fn filename(&self) -> Option<&str> {
        self.path.file_name().and_then(|s| s.to_str())
    }
}

/// File system watcher that monitors for changes
pub struct FileWatcher {
    config: WatcherConfig,
    event_tx: std::sync::mpsc::SyncSender<WatchEvent>,
    active: std::sync::Mutex<bool>,
    watch_tasks: std::sync::Mutex<Vec<tokio::task::JoinHandle<()>>>,
}

impl FileWatcher {
    /// Create a new file watcher with configuration
    pub fn new(config: WatcherConfig) -> Result<(Self, std::sync::mpsc::Receiver<WatchEvent>), String> {
        let (tx, rx) = std::sync::mpsc::sync_channel(100);

        Ok((
            Self {
                config,
                event_tx: tx,
                active: std::sync::Mutex::new(false),
                watch_tasks: std::sync::Mutex::new(Vec::new()),
            },
            rx,
        ))
    }

    /// Check if the watcher is currently active
    pub async fn is_active(&self) -> bool {
        *self.active.lock().unwrap()
    }

    /// Start watching for file changes
    pub fn start(&self) -> Result<(), String> {
        let mut active = self.active.lock().unwrap();
        if *active {
            return Err("Watcher already running".to_string());
        }
        *active = true;
        Ok(())
    }

    /// Stop watching
    pub fn stop(&self) -> Result<(), String> {
        let mut active = self.active.lock().unwrap();
        if !*active {
            return Err("Watcher not running".to_string());
        }
        *active = false;
        Ok(())
    }

    /// Check if a path should be watched based on filters
    pub fn should_watch(&self, path: &std::path::Path) -> bool {
        // Check include extensions
        if !self.config.include_extensions.is_empty() {
            let ext = path.extension().and_then(|e| e.to_str());
            if let Some(extension) = ext {
                if !self.config.include_extensions.iter().any(|e| e.eq_ignore_ascii_case(extension)) {
                    return false;
                }
            } else if !self.config.include_extensions.is_empty() {
                // If extensions specified but no extension, skip
                return false;
            }
        }

        // Check exclude patterns
        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        for pattern in &self.config.exclude_patterns {
            if self.pattern_matches(file_name, pattern) {
                return false;
            }
        }

        true
    }

    /// Check if a glob pattern matches a filename
    fn pattern_matches(&self, filename: &str, pattern: &str) -> bool {
        let pattern_lower = pattern.to_lowercase();
        let filename_lower = filename.to_lowercase();

        match pattern_lower.as_str() {
            "*" => true,
            p if p.starts_with("*.") => {
                // Extension match like *.tmp
                let ext = p.strip_prefix("*.").unwrap_or("");
                filename_lower.ends_with(ext)
            }
            p if p.ends_with('*') => {
                // Prefix match like .git*
                filename_lower.starts_with(p.strip_suffix('*').unwrap_or(""))
            }
            _ => filename_lower == pattern_lower,
        }
    }

    /// Check if path is under our watched directory
    pub fn is_in_watch_path(&self, path: &std::path::Path) -> bool {
        self.config.path.strip_prefix(path).is_err()
    }

    /// Spawn watch tasks for all paths
    pub fn spawn_watcher_tasks(&mut self) {
        let tx = self.event_tx.clone();
        let path = self.config.path.clone();
        let recursive = self.config.recursive;
        let debounce_delay = std::time::Duration::from_millis(self.config.debounce_delay_ms);

        let handle = tokio::spawn(async move {
            Self::watch_directory_impl(path, recursive, tx, debounce_delay).await;
        });

        self.watch_tasks.lock().unwrap().push(handle);
    }

    /// Internal directory watcher implementation
    async fn watch_directory_impl(
        path: std::path::PathBuf,
        recursive: bool,
        event_tx: std::sync::mpsc::SyncSender<WatchEvent>,
        debounce_delay: std::time::Duration,
    ) {
        let _ = debounce_delay;
        // This is a placeholder - actual implementation would use:
        // - notify crate for Linux (inotify)
        // - mio or similar for macOS (FSEvents/IOKit)
        // - winapi for Windows (ReadDirectoryChangesW)
        // - polling as fallback

        // For now, we'll use a simple polling approach
        let mut last_seen = std::collections::HashMap::new();
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;

            match Self::scan_directory(&path, recursive) {
                Ok(files) => {
                    for file_path in files {
                        let status = Self::get_file_status(&file_path);
                        if let Some(prev_status) = last_seen.get(&file_path.clone()) {
                            if prev_status != &status {
                                // Status changed - emit event
                                if event_tx.send(WatchEvent::new(
                                    WatchEventType::Modified,
                                    file_path.clone(),
                                )).is_err() {
                                    error!("Failed to send watch event");
                                    break;
                                }
                            }
                        } else {
                            // New file detected
                            if event_tx.send(WatchEvent::new(
                                WatchEventType::Created,
                                file_path.clone(),
                            )).is_err() {
                                error!("Failed to send watch event");
                                break;
                            }
                        }
                        last_seen.insert(file_path, status);
                    }
                }
                Err(e) => {
                    warn!("Error scanning directory: {}", e);
                }
            }
        }
    }

    /// Scan directory for files
    fn scan_directory(path: &std::path::Path, recursive: bool) -> Result<Vec<std::path::PathBuf>, String> {
        let mut files = Vec::new();

        if path.is_file() {
            if true {
                // Would use self.should_watch here
                files.push(path.to_path_buf());
            }
            return Ok(files);
        }

        for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let file_path = entry.path();

            if file_path.is_dir() && recursive {
                let subfiles = Self::scan_directory(&file_path, true)?;
                files.extend(subfiles);
            } else if !file_path.is_dir() {
                if true {
                    // Would use self.should_watch here
                    files.push(file_path);
                }
            }
        }

        Ok(files)
    }

    /// Get current file status (size, modified time)
    fn get_file_status(path: &std::path::Path) -> FileStatus {
        match std::fs::metadata(path) {
            Ok(metadata) => FileStatus {
                size: metadata.len(),
                modified: metadata
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                is_file: metadata.is_file(),
            },
            Err(_) => FileStatus {
                size: 0,
                modified: 0,
                is_file: false,
            },
        }
    }

    /// Get currently running watch tasks
    pub fn get_running_tasks(&self) -> usize {
        self.watch_tasks.lock().unwrap().len()
    }
}

/// File status snapshot for change detection
#[derive(Debug, Clone)]
struct FileStatus {
    size: u64,
    modified: u64,
    is_file: bool,
}

impl PartialEq for FileStatus {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.modified == other.modified && self.is_file == other.is_file
    }
}

/// Watcher manager for coordinating multiple watchers
pub struct WatcherManager {
    watchers: std::sync::Mutex<std::collections::HashMap<String, Arc<FileWatcher>>>,
}

impl WatcherManager {
    pub fn new() -> Self {
        Self {
            watchers: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Register a watcher by path name
    pub async fn register(
        &self,
        name: String,
        config: WatcherConfig,
    ) -> Result<std::sync::mpsc::Receiver<WatchEvent>, String> {
        let (watcher, rx) = FileWatcher::new(config)?;
        let watcher = Arc::new(watcher);

        let mut watchers = self.watchers.lock().unwrap();
        watchers.insert(name, Arc::clone(&watcher));

        Ok(rx)
    }

    /// Get a registered watcher
    pub async fn get(&self, name: &str) -> Option<Arc<FileWatcher>> {
        self.watchers.lock().unwrap().get(name).cloned()
    }

    /// Stop all watchers
    pub async fn stop_all(&self) {
        let mut watchers = self.watchers.lock().unwrap();
        for watcher in watchers.values() {
            let _ = watcher.stop();
        }
        watchers.clear();
    }
}

impl Default for WatcherManager {
    fn default() -> Self {
        Self::new()
    }
}
