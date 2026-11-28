//! Rclone configuration management.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RcloneConfig {
    pub remotes: HashMap<String, RemoteConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteConfig {
    pub r#type: String,
    pub config: HashMap<String, String>,
}

impl RcloneConfig {
    pub fn new() -> Self {
        Self { remotes: HashMap::new() }
    }

    pub fn add_remote(&mut self, name: String, remote_type: String, config: HashMap<String, String>) {
        self.remotes.insert(name, RemoteConfig { r#type: remote_type, config });
    }
}

impl Default for RcloneConfig {
    fn default() -> Self {
        Self::new()
    }
}