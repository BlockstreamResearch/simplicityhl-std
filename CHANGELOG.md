# Changelog

## Unreleased

### Added
- Extended functions for retrieving information from `OP_RETURN`.
- Conversion and bit functions for `u2` and `u4`.
- Functions for asserting script hashes.
- Fuzz tests for `secp256k1` operations.
- Fuzz tests for asserts and `OP_RETURN` functions.
- Fuzz tests for `AssetId` and `Amount` asserts and getters.
- Fuzz tests for issuance getters.
- Unit and fuzz tests for `enforce_relative_distance` and `enforce_relative_duration`.
- Fuzz tests for `u1`–`u256` math, `mul_div`, conversion and bit functions, and for `u128`, `u256` comparison and arithmetic primitives.
- `enforce_relative_distance` and `enforce_relative_duration`, replacements for the deprecated `jet::check_lock_distance` and `jet::check_lock_duration`.
- Functions for retrieving issuance and reissuance information.
- Comparison and assert functions for `Confidential1`, `Amount1`, `TokenAmount1`.

### Changed
- Bumped Simplex to 0.2.0.
- Aligned existing testing API with changes in Simplex.
- `secp256k1` unit tests run without a node, on fixed values.
- Asserts, binary and `OP_RETURN` unit tests run without a node, on fixed values.
- `AssetId` and `Amount` assert and getter unit tests, and script hash getter unit tests, run without a node, on fixed values.
- Issuance getter unit tests run without a node, on fixed values.
- `u1`–`u256` unit tests run without a node, on fixed values.

## [0.2.0]

### Breaking changes
- Removed `safe_` prefixes from math functions, so the default versions are overflow-checked.
- `u128`/`u256` functions that return a carry, borrow, or widened result got `_carry`, `_borrow`, and `_wide` suffixes (e.g. `add_128_carry`, `sub_256_borrow`, `mul_128_wide`).

### Added
- `mul_div` functions for all uint types.
- Functions for retrieving and asserting `AssetId` and `Amount`.
- Functions for retrieving script hashes.
- `full_add_256`, `full_mul_256_64`, `mul_512_128_wide`, `calculate_normalizer_base_128` and `algorithm_d_256_128` helpers.

### Changed
- Bumped Simplex to 0.0.12.
- Organized code into modules.
- Refactored test structure.
- Added a CI check that keeps `docs/stdlib.json` in sync with the library.

## [0.1.0]

Initial release!
- Checked arithmetic operations for `u8`, `u16`, `u32`, `u64`, `u128` and `u256`.
- `OP_RETURN` detection utilities.
- Implementation of `and`, `or`, `not`, and `xor` binary operators.
- Basic numeric assertions.
- Equality and conversion operators for `secp256k1` points.
