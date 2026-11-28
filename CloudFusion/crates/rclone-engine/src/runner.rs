//! Rclone command runner with security isolation.

use std::process::Command;
use cf_core::CloudFusionError;

pub struct RcloneRunner {
    config_path: String,
}

impl RcloneRunner {
    pub fn new(config_path: String) -> Self {
        Self { config_path }
    }

    pub fn run(&self, args: &[&str]) -> Result<String, CloudFusionError> {
        let mut cmd = Command::new("rclone");
        cmd.arg("--config").arg(&self.config_path);
        cmd.args(args);

        let output = cmd
            .output()
            .map_err(|e| CloudFusionError::Provider(format!("rclone execution failed: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(CloudFusionError::Provider(stderr.to_string()));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}