//! `pack.rs` — bundle packer. Skeleton.

#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("io failure: {0}")]
    Io(#[from] std::io::Error),
    #[error("manifest missing in workspace `{}`", _0.display())]
    ManifestMissing(std::path::PathBuf),
}

/// Prepare a `.cap` / `.ame` bundle at `path`. Phase-2 zips the rendered
/// files into `path.with_extension("cap")` (or `.ame` per target kind).
/// Skeleton just checks `path` is non-empty.
pub fn prepare(workspace: &std::path::Path) -> Result<(), PackError> {
    if workspace.as_os_str().is_empty() {
        return Err(PackError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "workspace path is empty",
        )));
    }
    Ok(())
}
