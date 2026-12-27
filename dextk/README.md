# DexTK

DexTK is the independent, backend-neutral UI foundation for Dexface.

## Design goals

- Rust-only core with no third-party crate dependencies.
- Small value types and explicit ownership.
- Black/white default palette with user-defined accent colors.
- Testable widget trees and input dispatch without a running display server.
- Keep platform/window-system bindings outside the core crate.

## Current scope

The first foundation includes geometry, colors, light/dark palettes, theme tokens,
basic widget nodes, recursive lookup, and pointer click dispatch. It is not yet a
window system or renderer. Those are separate integration milestones.

## Test

From this directory, run:

```sh
cargo test --manifest-path Cargo.toml
```
