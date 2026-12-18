# Runtime ABI v2 Specification

Status: contract baseline; implementation items are tracked in IMPLEMENTATION_STATUS.md.

## Version and negotiation

- ABI major: `2`; minor: `0`.
- `adesh_runtime_v2_negotiate(request, response)` returns a status and fills a caller-owned response only after validating its size and version.
- Major versions are incompatible. Minor versions are additive when the requested feature bits are supported.
- Every public struct begins with `size` and `version` where extensibility is required.

## Primitive and tagged values

All public integers use `uint8_t/uint16_t/uint32_t/uint64_t/int64_t`; booleans are `uint8_t` with values 0 or 1. Floating point is IEEE-754 binary64. A tagged value is:

```c
typedef struct {
  uint32_t kind;
  uint32_t flags;
  uint64_t payload;
} AdeshV2Value;
```

The struct is 16 bytes, alignment 8. Payload interpretation is determined only by kind. Unknown kinds are rejected.

## Owned data

Strings and byte sequences use an explicit descriptor:

```c
typedef struct {
  const uint8_t *data;
  uint64_t len;
  uint64_t capacity;
  uint32_t encoding;
  uint32_t flags;
} AdeshV2Bytes;
```

The descriptor is 32 bytes, alignment 8. Borrowed data is valid only for the duration of the call. Owned data must be released by the allocator/runtime named by the producing API; allocators must not be mixed.

Arrays, tuples, objects, structs, and enums are represented by handles. Their layout is opaque at the ABI boundary; access is through checked operations. This prevents Rust enum/discriminant and field-padding assumptions from becoming ABI promises.

## Option and Result

Option and Result are tagged values with explicit discriminants. Only documented tags are valid. Result carries either a value handle or an error handle; an error is never represented by a null success value.

## Closures

A closure is a handle to an immutable callable environment. Invocation receives a runtime instance, argument slice, and result destination. The environment is released by the runtime that created it. Function pointers are not exposed as data fields in portable values.

## References and resources

Strong and weak references are handles with distinct kinds. Strong clone increments ownership; strong release is idempotence-protected and rejects stale handles. Weak upgrade returns an explicit status and never resurrects a destroyed object. Files, sockets, futures, and tasks are resource handles and are closed through typed APIs.

## Status and errors

All fallible functions return `AdeshV2Status`. At minimum:

`OK, INVALID_ARGUMENT, INVALID_POINTER, INVALID_HANDLE, STALE_HANDLE, TYPE_MISMATCH, OWNERSHIP, ALLOCATION_FAILED, RUNTIME_FAILURE, UNSUPPORTED, PANIC`.

The last error is per-runtime and copied into a caller-provided buffer. Error text is diagnostic only; callers branch on status.

## FFI rules

No Rust layout, trait object, `Vec`, `String`, `Option`, `Result`, or Rust function ABI crosses the public boundary. Exported functions use `extern "C"`, validate every pointer and length, and contain panics before returning.
