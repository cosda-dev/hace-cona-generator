//! WIT Bind module — WIT (WASM Interface Types) binding.

use alloc::vec::Vec;

pub fn bind(input: &[u8]) -> Vec<u8> {
    input.to_vec()
}

pub fn unbind(output: &[u8]) -> Vec<u8> {
    output.to_vec()
}