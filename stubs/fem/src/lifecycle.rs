//! Lifecycle module — FEM boot/shutdown hooks.

use hace_cona_fem_core::{FemContext, FemError};

pub async fn init(_ctx: FemContext) -> Result<(), FemError> {
    Ok(())
}

pub async fn shutdown() -> Result<(), FemError> {
    Ok(())
}