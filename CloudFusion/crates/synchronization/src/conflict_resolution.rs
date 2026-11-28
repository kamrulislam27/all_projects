//! Conflict resolution strategies for file synchronization.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Policy for resolving sync conflicts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolutionPolicy {
    /// Always use newer file based on timestamp
    Newest,
    /// Always use older file based on timestamp
    Oldest,
    /// Always prefer source file
    SourceWins,
    /// Always prefer destination file
    DestinationWins,
    /// Keep both files (rename conflict to avoid overwrite)
    KeepBoth,
    /// Ask user for each conflict (interactive mode)
    AskUser,
    /// Skip the conflicted file
    Skip,
}

impl ConflictResolutionPolicy {
    /// Get human-readable name for policy
    pub fn display_name(&self) -> &'static str {
        match self {
            ConflictResolutionPolicy::Newest => "Newest File",
            ConflictResolutionPolicy::Oldest => "Oldest File",
            ConflictResolutionPolicy::SourceWins => "Source Always Wins",
            ConflictResolutionPolicy::DestinationWins => "Destination Always Wins",
            ConflictResolutionPolicy::KeepBoth => "Keep Both Files",
            ConflictResolutionPolicy::AskUser => "Ask User (Interactive)",
            ConflictResolutionPolicy::Skip => "Skip Conflicts",
        }
    }

    /// Check if user interaction is required
    pub fn requires_interaction(&self) -> bool {
        matches!(self, ConflictResolutionPolicy::AskUser)
    }
}

impl fmt::Display for ConflictResolutionPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Represents a file conflict between source and destination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileConflict {
    pub file_path: String,
    pub source_modified: chrono::DateTime<chrono::Utc>,
    pub dest_modified: chrono::DateTime<chrono::Utc>,
    pub source_size: u64,
    pub dest_size: u64,
    pub checksum_source: Option<String>,
    pub checksum_dest: Option<String>,
    pub conflict_type: ConflictType,
}

impl FileConflict {
    /// Create a new file conflict
    pub fn new(
        file_path: String,
        source_modified: chrono::DateTime<chrono::Utc>,
        dest_modified: chrono::DateTime<chrono::Utc>,
        source_size: u64,
        dest_size: u64,
    ) -> Self {
        Self {
            file_path,
            source_modified,
            dest_modified,
            source_size,
            dest_size,
            checksum_source: None,
            checksum_dest: None,
            conflict_type: ConflictType::ClearTimestampMismatch,
        }
    }

    /// Set the conflict type based on analysis
    pub fn classify(&mut self) {
        let time_diff = (self.source_modified.timestamp() - self.dest_modified.timestamp())
            .abs();

        if self.source_size != self.dest_size {
            self.conflict_type = ConflictType::SizeAndTimestamp;
        } else if time_diff > 60 {
            self.conflict_type = ConflictType::ClearTimestampMismatch;
        } else if time_diff > 0 {
            self.conflict_type = ConflictType::NearSameTimeModification;
        }
    }

    /// Determine which file to keep based on resolution policy
    pub fn resolve(&self, policy: &ConflictResolutionPolicy) -> ResolutionResult {
        match policy {
            ConflictResolutionPolicy::Newest => {
                if self.source_modified > self.dest_modified {
                    ResolutionResult::KeepSource
                } else {
                    ResolutionResult::KeepDestination
                }
            }
            ConflictResolutionPolicy::Oldest => {
                if self.source_modified < self.dest_modified {
                    ResolutionResult::KeepSource
                } else {
                    ResolutionResult::KeepDestination
                }
            }
            ConflictResolutionPolicy::SourceWins => {
                ResolutionResult::KeepSource
            }
            ConflictResolutionPolicy::DestinationWins => {
                ResolutionResult::KeepDestination
            }
            ConflictResolutionPolicy::KeepBoth => {
                ResolutionResult::KeepBoth(self.file_path.clone())
            }
            ConflictResolutionPolicy::AskUser => {
                ResolutionResult::RequiresUserInput(self.file_path.clone())
            }
            ConflictResolutionPolicy::Skip => {
                ResolutionResult::Skip
            }
        }
    }

    /// Get time difference in seconds (source from dest)
    pub fn time_diff_seconds(&self) -> i64 {
        self.source_modified.timestamp() - self.dest_modified.timestamp()
    }
}

/// Type of file conflict detected
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    /// Clear timestamp difference (more than 1 minute apart)
    ClearTimestampMismatch,
    /// Similar timestamps but different sizes
    SizeAndTimestamp,
    /// Both modified nearly at same time (< 1 minute diff)
    NearSameTimeModification,
    /// Checksum mismatch only (same size, same time)
    ChecksumMismatch,
}

impl fmt::Display for ConflictType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConflictType::ClearTimestampMismatch => write!(f, "timestamp_mismatch"),
            ConflictType::SizeAndTimestamp => write!(f, "size_and_timestamp"),
            ConflictType::NearSameTimeModification => {
                write!(f, "near_same_time_modification")
            }
            ConflictType::ChecksumMismatch => write!(f, "checksum_mismatch"),
        }
    }
}

/// Result of conflict resolution decision
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionResult {
    /// Keep source file (overwrite destination)
    KeepSource,
    /// Keep destination file (don't overwrite)
    KeepDestination,
    /// Keep both - rename conflicted file
    KeepBoth(String), // filename to use for keep-source version
    /// Requires user input before proceeding
    RequiresUserInput(String), // path needing decision
    /// Skip this file entirely
    Skip,
}

impl fmt::Display for ResolutionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolutionResult::KeepSource => write!(f, "keep_source"),
            ResolutionResult::KeepDestination => write!(f, "keep_destination"),
            ResolutionResult::KeepBoth(name) => write!(f, "keep_both({})", name),
            ResolutionResult::RequiresUserInput(path) => {
                write!(f, "requires_user_input({})", path)
            }
            ResolutionResult::Skip => write!(f, "skip"),
        }
    }
}

/// Conflict resolver with strategy selection
pub struct ConflictResolver {
    policy: ConflictResolutionPolicy,
}

impl ConflictResolver {
    /// Create a new conflict resolver with specified policy
    pub fn new(policy: ConflictResolutionPolicy) -> Self {
        Self { policy }
    }

    /// Get current resolution policy
    pub fn policy(&self) -> &ConflictResolutionPolicy {
        &self.policy
    }

    /// Set new resolution policy
    pub fn set_policy(&mut self, policy: ConflictResolutionPolicy) {
        self.policy = policy;
    }

    /// Resolve a conflict according to current policy
    pub fn resolve(&self, conflict: &FileConflict) -> ResolutionResult {
        conflict.resolve(&self.policy)
    }

    /// Process multiple conflicts and return results
    pub fn resolve_all(
        &self,
        conflicts: &[FileConflict],
    ) -> Vec<ResolutionResult> {
        conflicts.iter().map(|c| self.resolve(c)).collect()
    }
}

/// Interactive conflict resolver that prompts user for decisions
pub struct InteractiveConflictResolver {
    choices: std::sync::Mutex<std::collections::HashMap<String, ResolutionResult>>,
}

impl InteractiveConflictResolver {
    pub fn new() -> Self {
        Self {
            choices: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Record a user's choice for a specific conflict
    pub fn record_choice(&self, path: String, result: ResolutionResult) {
        let mut choices = self.choices.lock().unwrap();
        choices.insert(path, result);
    }

    /// Get recorded choice if available
    pub fn get_choice(&self, path: &str) -> Option<ResolutionResult> {
        self.choices.lock().unwrap().get(path).cloned()
    }

    /// Check if all conflicts have been resolved
    pub fn all_resolved(&self, required_paths: &[String]) -> bool {
        for path in required_paths {
            if !self.choices.lock().unwrap().contains_key(path) {
                return false;
            }
        }
        true
    }

    /// Get all unresolved paths
    pub fn unresolved_paths(&self, required_paths: &[String]) -> Vec<String> {
        required_paths
            .iter()
            .filter(|p| !self.choices.lock().unwrap().contains_key(*p))
            .cloned()
            .collect()
    }
}

impl Default for InteractiveConflictResolver {
    fn default() -> Self {
        Self::new()
    }
}
