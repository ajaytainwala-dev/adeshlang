# Runtime ABI v2 Ownership

Status: contract baseline.

## Rules

- Every allocation has one producing allocator and one documented release operation.
- Borrowed pointers never outlive the call that receives them.
- A handle is an index/generation capability, not a pointer and not an ownership proof.
- Transfer consumes the source reference only after destination validation succeeds.
- Failed transfers leave the source unchanged.
- Double release, stale release, wrong-kind release, and cross-runtime release return an error and do not touch memory.
- Generation counters use checked increment; wraparound retires the slot instead of reusing an ambiguous generation.
- Runtime instances are not interchangeable. A handle created by instance A is invalid in instance B.
- Concurrent operations are safe only where the operation is documented as thread-safe. Handle table mutation is synchronized; borrowed object data is not implicitly synchronized.

## Validity

A handle is valid iff its encoded runtime id, slot, generation, kind, and live state match the table entry. This check occurs before accessing the entry. A nonzero integer or non-null pointer is never sufficient evidence.

## Destruction

Destruction first marks the entry dead, removes it from lookup, and only then releases the payload. This ordering prevents re-entrant lookup from observing a half-destroyed object.
