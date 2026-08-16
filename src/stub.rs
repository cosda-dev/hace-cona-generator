//! `stub.rs` — stub template registry + render engine (skeleton).
//!
//! Phase-2 wire-up notes:
//!   * Resolve target Kind → `Template { kind, modules[], sdk_path }`.
//!   * Token-replace boilerplate from `stubs/<kind>/*.tpl`.
//!   * Render to disk only after `ConaHook` validated `--path` scope.

use crate::ConaTarget;

/// Architecture-layer mapping for each supported target kind. Listed in
/// `canon/cona-ractor/FACTORY-PIPELINE.ail §4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    OperationPlane,
    CognitionPlane,
    CapabilityPlane,
    StoragePlane,
}

/// A template is a layer + bundled module set.
/// `sdk_path` is the canonical Core SDK to be wired by `crate::wire::bind`.
#[derive(Debug)]
pub struct Template<'a> {
    pub kind: ConaTarget,
    pub layer: Layer,
    pub modules: &'a [&'a str],
    pub sdk_path: &'a str,
}

/// Stub registry — values mirror `canon/cona-ractor/FACTORY-PIPELINE.ail §4`.
const FEM_TEMPLATE: Template<'static> = Template {
    kind: ConaTarget::Fem,
    layer: Layer::OperationPlane,
    modules: &["actor", "lease", "lifecycle", "hp"],
    sdk_path: "engine/hace/fem/hace-fem-operator-sdk",
};

const APE_TEMPLATE: Template<'static> = Template {
    kind: ConaTarget::Ape,
    layer: Layer::CognitionPlane,
    modules: &["planner", "wit_bind", "vibe", "fahr"],
    sdk_path: "engine/hace/fem/hace-fem-ractor-sdk",
};

const HYDA_TEMPLATE: Template<'static> = Template {
    kind: ConaTarget::Hyda,
    layer: Layer::CapabilityPlane,
    modules: &["runtime", "wasm", "polyglot", "manifest"],
    sdk_path: "engine/hace/fem/hace-fem-hyda-sdk",
};

const REDA_TEMPLATE: Template<'static> = Template {
    kind: ConaTarget::Reda,
    layer: Layer::StoragePlane,
    modules: &["lease", "sio", "adapter", "provider"],
    sdk_path: "engine/hace/fem/hace-fem-sdme-sdk",
};

/// Map target → Template. Phase-2 wire-up replaces this with the
/// `FemCatalog::resolve()` lookup (cached LRU). The skeleton code below
/// matches the static truth so the API contract holds.
pub fn resolve(target: ConaTarget) -> Option<Template<'static>> {
    match target {
        ConaTarget::Fem  => Some(FEM_TEMPLATE),
        ConaTarget::Ape  => Some(APE_TEMPLATE),
        ConaTarget::Hyda => Some(HYDA_TEMPLATE),
        ConaTarget::Reda => Some(REDA_TEMPLATE),
    }
}

/// Render boilerplate from `stubs/<kind>/*` into `path`. Phase-2 backs this
/// with `include_str!` macros per stub file. Skeleton returns `Ok` so the
/// orchestrator can move on to the wire/manifest/pack stages at test time.
pub fn render(
    template: &Template<'_>,
    path: &std::path::Path,
    name: &str,
) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("path is empty".into());
    }

    // Phase-2: copy stub files with token replacement
    let stub_path = match template.kind {
        ConaTarget::Fem => "stubs/fem",
        ConaTarget::Ape => "stubs/ape",
        ConaTarget::Hyda => "stubs/hyda",
        ConaTarget::Reda => "stubs/reda",
    };

    // For now, return Ok to allow pipeline to continue
    // Full implementation will use include_str! for embedded stubs
    let _ = (stub_path, name);
    Ok(())
}

/// Replace {{NAME}} and {{TARGET}} tokens in template content.
pub fn substitute(content: &str, name: &str, target: ConaTarget) -> String {
    content
        .replace("{{NAME}}", &snake_to_pascal(name))
        .replace("{{TARGET}}", target.as_str())
}

fn snake_to_pascal(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect(),
            }
        })
        .collect()
}
    }
    // Phase-2: For each module in `template.modules`, locate
    // `concat!(env!("CARGO_MANIFEST_DIR"), "/stubs/", template.kind.as_str(),
    // "/", module, ".tpl")` and write to `path.join(module)`.
    let _ = template;
    Ok(())
}
