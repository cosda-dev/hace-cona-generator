//! `hace-cona-generator` — LIB ROOT (skeleton)
//!
//! Phase: **skeleton** — emits process spec only.
//! No real `Cargo.lock` resolution until Phase-2 wire-up.
//!
//! See CRD canon:
//!   - t:/workspaces/hace-rosa/canon/cona-ractor/FACTORY-PIPELINE.ail
//!   - t:/workspaces/hace-rosa/canon/cona-ractor/CLI-COMMAND-MATRIX.ail
//!
//! ## Procedure (pseudo)
//!
//! 1. StubResolver::resolve(target_kind: ConaTarget)  -> Template
//! 2. StubEngine::render(template, target_path, name) -> Workspace
//! 3. SdkWire::bind(workspace, target_kind)           -> Cargo.toml[injected]
//! 4. ManifestBuilder::create(workspace, name, target)-> manifest.ail
//! 5. PackEngine::prepare(workspace)                  -> .cap / .ame bundle
//!
//! CLI surface (`hace.exe`) MUST NOT call this directly — must forward to
//! `hace-me-clie::orchestrator::dispatch()` which drives the pipeline
//! through `ConaHook` (defined under `engine/hace/me/clie/src/hook.rs`).

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

pub mod factory;
pub mod stub;
pub mod wire;
pub mod manifest;
pub mod pack;

/// High-level target archetype — also referenced by `CLI-COMMAND-MATRIX.ail`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConaTarget {
    /// Functional Engine Module — `engine/hace/fem/<name>`.
    Fem,
    /// Adaptive Planner Entity — `engine/hace/ape/<name>`.
    Ape,
    /// Hyda Mini-App — `partners/*/hyda/<name>`.
    Hyda,
    /// Reda Classic Surface App — `partners/*/reda/<name>`.
    Reda,
}

impl ConaTarget {
    /// Cheap debug-only pretty-print used by CLI logs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fem  => "fem",
            Self::Ape  => "ape",
            Self::Hyda => "hyda",
            Self::Reda => "reda",
        }
    }
}

/// Public factory entry — called by `ConaHook` after scope validation.
/// `name` — slug-case identifier. `path` — pre-resolved target dir.
pub fn generate(
    target: ConaTarget,
    name: &str,
    path: &std::path::Path,
) -> Result<factory::Artifact, factory::FactoryError> {
    factory::ConaFactory::new(target, name.to_owned(), path.to_path_buf()).run()
}
