//! Rclone engine integration for CloudFusion.

pub mod config;
pub mod runner;

pub use config::RcloneConfig;
pub use runner::RcloneRunner;