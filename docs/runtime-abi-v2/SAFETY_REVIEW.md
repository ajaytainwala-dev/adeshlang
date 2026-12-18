# Runtime ABI v2 Safety Review

Status: initial review; not a certification.

## Findings from the v1 surface

The repository currently exposes multiple ABI families, including `crates/adesh-runtime/src/abi.rs`, `abi_v1.rs`, `native_abi.rs`, async/url/network C ABI modules, and linker-side contracts. This duplicates string/array/error/resource conventions.

The existing surface also contains raw pointer parameters, allocator-specific free functions, exported fallible operations with sentinel returns, and several independently named version constants. These are migration risks because a sentinel can conflate an error with a valid value and a pointer contract cannot be inferred from non-nullness.

The v1 implementation includes panic guards in important paths, but the guard policy is not yet a single auditable rule for every exported symbol. The v2 gate therefore requires an export inventory and generated boundary tests.

## Required gates before completion

- Inventory every `extern "C"` export and classify pointer, ownership, panic, and status behavior.
- Add negative tests for forged, stale, wrong-kind, cross-runtime, and generation-wrap handles.
- Run concurrent lifecycle tests under the supported target matrix.
- Run Miri for pure Rust handle-table tests and sanitizers for native FFI tests where available.
- Verify independent native executables and all three engines against the same corpus.

No platform or safety property is certified by this document.
