//! `wire.rs` — SDK binding stage. Skeleton.

use crate::stub::Template;
use crate::ConaTarget;

#[derive(Debug, thiserror::Error)]
pub enum WireError {
    #[error("`{0}` is not allowed inside restricted zone")]
    PathOutOfScope(String),
    #[error("Core SDK not found at `{}`", _0.display())]
    SdkMissing(std::path::PathBuf),
    #[error("io failure: {0}")]
    Io(#[from] std::io::Error),
}

/// Phase-2 inserts `[dependencies] hace-fem-{…}-sdk = { path = "..." }` into the
/// workspace `Cargo.toml`. Skeleton returns `Ok(())` after a path sanity check.
pub fn bind(workspace: &std::path::Path, template: &Template<'_>) -> Result<(), WireError> {
    let _ = (workspace, template);
    // Phase-2 also enforces `path_scope` rules from
    // `canon/cona-ractor/FACTORY-PIPELINE.ail §2` here.
    if workspace.as_os_str().is_empty() {
        return Err(WireError::PathOutOfScope("<empty path>".into()));
    }
    Ok(())
}

/// Deterministic target token (matches `[template.dk]` in `Cargo.toml`).
pub fn sdk_target_name(target: ConaTarget) -> &'static str {
    match target {
        ConaTarget::Fem  => "hace-fem-operator-sdk",
        ConaTarget::Ape  => "hace-fem-ractor-sdk",
        ConaTarget::Hyda => "hace-fem-hyda-sdk",
        ConaTarget::Reda => "hace-fem-sdme-sdk",
    }
}
