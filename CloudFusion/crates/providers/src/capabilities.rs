//! Provider capability constants.

use crate::adapter::ProviderCapabilities;

pub const GOOGLE_DRIVE_CAPS: ProviderCapabilities = ProviderCapabilities {
    supports_copy: true,
    supports_move: true,
    supports_checksum: true,
    supports_resume: true,
    supports_chunked_upload: true,
};

pub const ONEDRIVE_CAPS: ProviderCapabilities = ProviderCapabilities {
    supports_copy: true,
    supports_move: true,
    supports_checksum: false,
    supports_resume: true,
    supports_chunked_upload: true,
};

pub const DROPBOX_CAPS: ProviderCapabilities = ProviderCapabilities {
    supports_copy: true,
    supports_move: true,
    supports_checksum: true,
    supports_resume: false,
    supports_chunked_upload: true,
};

pub const WEBDAV_CAPS: ProviderCapabilities = ProviderCapabilities {
    supports_copy: false,
    supports_move: false,
    supports_checksum: false,
    supports_resume: false,
    supports_chunked_upload: false,
};
