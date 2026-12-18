# Runtime ABI v2 Compatibility

ABI v1 remains the compatibility target during migration. Existing v1 symbols and layouts must not be silently reinterpreted as v2.

A v2-capable runtime advertises major 2 through negotiation. A v1-only engine must continue using v1 symbols. A v2 engine talking to a v1 runtime fails explicitly with `UNSUPPORTED`; it must not fall back to guessed layouts or symbol aliases.

Compatibility is defined per symbol and feature bit, not by a single version string. New optional capabilities may be added in a minor release when their structs use size/version headers and unknown flags are rejected.

The final migration will update RUNTIME_MATRIX.md, CURRENT_STATE.md, and TARGET_MATRIX.md with tested engine/target combinations. Until then, those matrices remain the authoritative record of existing support.
