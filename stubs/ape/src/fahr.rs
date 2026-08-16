//! FAHR module — Feature Activation Hash Record.

use blake3::Hash;

pub fn compute_fahr(input: &[u8]) -> Hash {
    blake3::hash(input)
}

pub fn verify_fahr(input: &[u8], expected: &Hash) -> bool {
    &compute_fahr(input) == expected
}