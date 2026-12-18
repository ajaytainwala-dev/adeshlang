# Runtime ABI v2 Architecture

Status: foundation proposal; backend migration is not complete.

## Scope

ABI v2 is the common C-compatible contract for the interpreter, Native JIT, Native AOT, and adeshlink. Rust implementation details remain private to `adesh-runtime`; generated code may depend only on the declarations and rules in ABI_SPECIFICATION.md.

The migration is additive. Existing v1 symbols remain available while each backend is moved to v2 and covered by differential tests.

## Boundary model

```
engine value model
      |
      v2 adapter (owned by engine)
      |
stable repr(C) values, handles, status codes
      |
runtime instance + validated handle tables
      |
Rust implementation
```

A runtime instance owns its handle namespace. A handle is never a raw pointer and is valid only when its runtime id, slot, generation, and kind all match a live entry.

## Required layers

1. **Contract layer**: fixed-width C-compatible structs, constants, and symbol names.
2. **Boundary layer**: pointer/range validation, panic containment, status conversion.
3. **Resource layer**: generational handles, ownership transitions, reference counts.
4. **Engine adapters**: interpreter, JIT, AOT, and linker resolver.
5. **Verification layer**: layout, lifecycle, concurrency, fuzz, and differential tests.

The interpreter may retain its native Rust value representation internally. JIT and AOT must not reproduce that representation in generated code.

## Migration sequence

- Land the contract and compile-time layout tests.
- Add a runtime-instance handle table and v2 status/error boundary.
- Add interpreter adapter and differential tests.
- Switch JIT resolver/lowering to v2 symbols.
- Switch AOT bridge and adeshlink resolution to v2 symbols.
- Retain v1 compatibility shims until all supported artifacts have migrated.

## Explicit non-goals

Cranelift is an implementation option, not part of runtime semantics. Cryptographic tokens are not used for handle validation. Arbitrary non-null pointers are never treated as dereferenceable.
