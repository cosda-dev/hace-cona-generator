//! `factory.rs` — top-level orchestrator of the CONA factory pipeline.
//!
//! Skeleton only. Phase-2 wires:
//!   1. stub::resolve(target)
//!   2. stub::render(template, path, name)
//!   3. wire::bind(workspace, target)
//!   4. manifest::create(workspace, name, target)
//!   5. pack::prepare(workspace)

use crate::ConaTarget;

/// Final artifact produced by `ConaFactory::run()`.
#[derive(Debug)]
pub struct Artifact {
    pub target: ConaTarget,
    pub name: String,
    pub path: std::path::PathBuf,
    /// Identity-stable hash of the workspace, computed from the canonicalised
    /// rendered files (FAHR analog). Set by `manifest::create` after binding.
    pub fahr: [u8; 32],
}

/// Errors that escalate to the calling `ConaHook` (it decides abort vs fallback).
#[derive(Debug, thiserror::Error)]
pub enum FactoryError {
    #[error("`{0}` is not a recognised target kind")]
    UnknownTarget(String),
    #[error("stub template is missing for target `{0:?}`")]
    TemplateNotFound(ConaTarget),
    #[error("destination path collision at `{}`", _0.display())]
    PathCollides(std::path::PathBuf),
    #[error("`{0}` exceeds a restricted zone — denied by Authority Surface")]
    PathOutOfScope(std::path::PathBuf),
    #[error("adapter injection failed — see `{0}`")]
    WireFailure(String),
    #[error("manifest build reported: {0}")]
    ManifestFailure(String),
    #[error("pack prepare failed: {0}")]
    PackFailure(String),
    #[error("internal: {0}")]
    Internal(String),
}

/// Top-level factory state. Only the procedure lives here; the detailed
/// stage methods all live in submodules.
pub struct ConaFactory {
    pub target: ConaTarget,
    pub name: String,
    pub path: std::path::PathBuf,
}

impl ConaFactory {
    pub fn new(target: ConaTarget, name: String, path: std::path::PathBuf) -> Self {
        Self { target, name, path }
    }

    /// Run the full pipeline. Implementation deferred to Phase-2; this stub
    /// returns `TemplateNotFound` for every input so the API contract is in
    /// place without prescribing the phase-2 internals yet.
    pub fn run(self) -> Result<Artifact, FactoryError> {
        // Phase-2 (wire-up) sequencing:
        let template = crate::stub::resolve(self.target)
            .ok_or(FactoryError::TemplateNotFound(self.target))?;

        crate::stub::render(&template, &self.path, &self.name)
            .map_err(|e| FactoryError::ManifestFailure(e))?;

        crate::wire::bind(&self.path, &template)
            .map_err(FactoryError::WireFailure)?;

        let fahr = crate::manifest::create(&self.path, &self.name, self.target)
            .map_err(FactoryError::ManifestFailure)?;

        crate::pack::prepare(&self.path)
            .map_err(|e| FactoryError::PackFailure(e.to_string()))?;

        Ok(Artifact {
            target: self.target,
            name: self.name,
            path: self.path,
            fahr,
        })
    }
}
