//! HP (Hot Path) module — performance-critical operations.

use alloc::vec::Vec;

pub fn hot_path(input: &[u8]) -> Vec<u8> {
    input.to_vec()
}