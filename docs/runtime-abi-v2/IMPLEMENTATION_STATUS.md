# Runtime ABI v2 Implementation Status

Last updated: foundation PR.

| Area | State | Evidence / next step |
|---|---|---|
| Versioned contract | Defined | ABI_SPECIFICATION.md |
| C-compatible layout rules | Defined | ABI_SPECIFICATION.md; compile-time tests pending |
| Generational handles | Pending | Implement runtime-instance table |
| Panic containment | Partial in v1 | Build complete export inventory and one boundary wrapper |
| Interpreter adapter | Pending | Add v2 adapter and differential corpus |
| Native JIT bridge/resolver | Pending | Migrate symbol table to v2 |
| Native AOT bridge/lowerer | Pending | Migrate calls and ownership |
| adeshlink resolution | Pending | Add v2 symbol contracts |
| Forged/stale/concurrent tests | Pending | Add lifecycle and fuzz suites |
| Miri/sanitizers | Pending | Run after implementation lands |
| Compatibility shims | Pending | Preserve v1 while engines migrate |

This PR intentionally does not claim ABI v2 is production-complete.
