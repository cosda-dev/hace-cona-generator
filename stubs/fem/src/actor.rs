//! Actor module — handles FEM input processing.

use crate::{FemInput, FemOutput, FemError};
use alloc::vec::Vec;

pub async fn init(_ctx: hace_cona_fem_core::FemContext) -> Result<(), FemError> {
    Ok(())
}

pub async fn process(input: FemInput) -> Result<Vec<u8>, FemError> {
    Ok(input.data)
}