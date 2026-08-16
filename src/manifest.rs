//! `manifest.rs` — manifest.ail emit + FAHR hash. Skeleton.

use crate::ConaTarget;

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("io failure: {0}")]
    Io(#[from] std::io::Error),
    #[error("template tagged target `{0:?}` is incompatible")]
    Incompatible(ConaTarget),
}

/// Build the canonical manifest.ail inside `path` and return its FAHR-style
/// 32-byte identity hash. Phase-2 emits the YAML body from
/// `canon/cona-ractor/FACTORY-PIPELINE.ail §10`.
pub fn create(
    path: &std::path::Path,
    name: &str,
    target: ConaTarget,
) -> Result<[u8; 32], ManifestError> {
    // Phase-2 will:
    //
    //   let yaml = serialize to manifest.ail (per canon).
    //   write to path.join("manifest.ail")
    //   hash with blake3 over canonical bytes.
    let _ = (path, name, target);

    // Skeleton returns a placeholder fixed-vector so the orchestrator flow
    // can be exercised offline.
    let stub: [u8; 32] = [
        0xfa, 0x06, 0xfa, 0xd0, 0xfa, 0xce, 0xfe, 0xed,
        0xc0, 0xde, 0xba, 0xbe, 0xf0, 0x0b, 0xad, 0x00,
        0xde, 0xad, 0xc0, 0xde, 0xca, 0xfe, 0xba, 0xbe,
        0xfe, 0xed, 0xfa, 0xce, 0xd0, 0xfa, 0xd0, 0xff,
    ];
    Ok(stub)
}
