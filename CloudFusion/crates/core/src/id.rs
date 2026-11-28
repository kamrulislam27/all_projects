//! Typed ID wrapper to prevent mixing up different entity IDs.

use serde::{Deserialize, Serialize};
use std::marker::PhantomData;
use uuid::Uuid;

/// A typed wrapper around UUID for strongly-typed entity references.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Id<T>(pub Uuid, #[serde(skip)] PhantomData<T>);

impl<T> Id<T> {
    pub fn new() -> Self {
        Self(Uuid::new_v4(), PhantomData)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl<T> Default for Id<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> std::fmt::Display for Id<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
