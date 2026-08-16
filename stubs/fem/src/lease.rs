//! Lease module — resource lease management.

use alloc::string::String;

pub struct Lease {
    pub id: String,
    pub holder: String,
}

impl Lease {
    pub fn new(id: &str, holder: &str) -> Self {
        Self {
            id: id.into(),
            holder: holder.into(),
        }
    }
}