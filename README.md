# hace-cona-generator

**Version**: 0.1.0  
**Edition**: 2021  
**License**: Apache-2.0  
**Description**: CONA Factory — FEM/APE/Hyda/Reda scaffolding generator (Hard Shell loader, Hard Core rule)

---

## Overview

`hace-cona-generator` (CONA Factory) provides scaffolding generation for FEM, APE, Hyda, and Reda modules. It implements the Hard Shell loader and Hard Core rule for module generation.

### Key Components

- **Factory** — Module factory and scaffolding
- **Manifest** — Generated manifest creation
- **Pack** — Bundle packaging
- **Stub** — Stub code generation
- **Wire** — Module wiring and connection

### Features

| Feature | Default | Description |
|---|---|---|
| `std` | ✅ | Standard library mode |
| `alloc-only` | ❌ | Allocator-only mode |

### Profile

- **dev**: opt-level = 0
- **release**: opt-level = "z", LTO, codegen-units = 1, strip, panic = "abort"

---

## Dependencies

- `hace-cona-base` (path dependency)
- `hace-cona-cli` (path dependency)
- `hace-cona-io` (path dependency)
- `hace-cona-pcb` (path dependency)
- `serde` 1.0
- `serde_json` 1.0
- `thiserror` 1.0
- `tracing` 0.1

---

## Build

```bash
cd engine/hace/cona/generator
cargo build --release
```

**END OF README**
