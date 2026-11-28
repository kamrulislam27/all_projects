//! Cloud provider adapter abstraction.

pub mod adapter;
pub mod capabilities;
pub mod google_drive;
pub mod onedrive;
pub mod dropbox;
pub mod webdav;

pub use adapter::{ProviderAdapter, ProviderCapabilities, FileEntry};
