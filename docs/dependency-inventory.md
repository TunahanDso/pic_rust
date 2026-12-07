# Dependency and distribution inventory — preliminary

No repository license was identified at alpha.27; public visibility is not a license grant. No license has been selected or changed by this update. Owner/contributor rights and distribution permission must be confirmed before charging for binaries or redistributing third-party material.

| Direct dependency / material | Source | Required verification |
|---|---|---|
| syn, proc-macro2 | root Cargo.toml | exact resolved version and SPDX/NOTICE |
| eframe/egui, rfd, serde, serde_json, semver | rs-code/Cargo.toml | transitive GUI and platform dependencies; notices |
| include_dir, serialport, ureq, tempfile, sha2 (alpha.30 candidate) | rs-code/Cargo.toml | transitive licenses including TLS/platform crates |
| RustPIC / RS Code / launcher | repo source | ownership, contributor permissions, trademark and license choice |
| AVR toolchain, Microchip IPE, Proteus | external installations | do not redistribute without applicable permission; reference official installation instructions |
| encyclopedia, diagrams, examples, assets | docs / examples / rs-code | author/source and third-party content/asset rights; no private course materials without permission |

Release checklist: run cargo metadata --format-version 1 against root and rs-code manifests in actual runner, retain exact resolved package IDs/licenses and lockfile hashes; review unknown/copyleft/custom licenses with qualified counsel; generate notices/SBOM and scan vulnerabilities; record external tool redistribution boundaries; obtain owner approval for product license. This inventory is not a legal opinion, full SBOM, or permission to distribute.

Beta.1 preview CI now bundles a sanitized resolved Cargo package inventory (name/version/license/source kind and license-file presence) plus generated lockfile SHA-256. This does not include every notice, non-Cargo component, dependency graph or a complete SPDX/CycloneDX SBOM. Rights review and lockfile pinning remain release blockers.
