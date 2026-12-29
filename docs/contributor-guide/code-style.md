# Code Style Guide ✍️
DreamSwarm follows standard Rust conventions with a few project-specific additions.

## Formatting & Lints
1. **`cargo fmt`**: Required for all commits. CI checks formatting with `cargo +nightly fmt --all -- --check`.
2. **`cargo clippy`**: CI runs `cargo clippy --all-targets --all-features -- -D warnings` (standard lints, not `--pedantic`). All warnings must be resolved before merging.
3. **`make check`**: Fast check for compilation and lints.

## Naming Conventions
- **`snake_case`**: Variables, functions, modules.
- **`PascalCase`**: Structs, Enums, Traits.
- **`SCREAMING_SNAKE_CASE`**: Constants and statics.

## Documentation
- **Public Items**: All `pub` items must have `///` doc comments.
- **Explain "Why"**: Comments should focus on intent and edge cases, not what the code does.

## Error Handling
- **`anyhow`**: Use for application-level error propagation.
- **Custom errors**: Use an explicit error enum or `anyhow::Context` for library-level error types. The crate does not depend on `thiserror`.
- **No `unwrap()`**: Do not add `unwrap()` in non-test code. Use `context()` or explicit error handling. (Existing code has a few `unwrap()` calls; fixing them is welcome.)

## Async
- **Tokio**: Use the Tokio runtime for all async operations.
- **Trait Sync**: All tools must be `Send + Sync`.
