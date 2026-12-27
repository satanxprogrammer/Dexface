# Dexface

Dexface is an independent Rust desktop environment focused on a restrained, customizable interface and efficient use of system resources.

The project is being rebuilt in stages from an LGPL-licensed upstream desktop codebase. Upstream copyright notices and license terms are retained. The goal is to replace inherited toolkit coupling with native Dexface components while preserving useful desktop functionality.

## Design

- **DexTK** — backend-neutral Rust UI primitives and monochrome theme system.
- **DexShell** — panel, launcher, window and workspace state.
- **DexCore** — session, settings, configuration and desktop services.
- **DexApps** — native desktop applications.

The visual direction is black and white by default, with optional accent colors, compact spacing, configurable panel placement, wallpaper and icon themes. Performance work prioritizes bounded allocations, low idle activity, lazy optional services, and measured rendering.

## Current status

The standalone `dextk` and `dex-shell` crates are the first independent foundations. The inherited Hexface desktop components are still present and still require HexTk. They have not yet been fully migrated to DexTK, and a complete graphical session is not claimed at this stage.

## Standalone crate tests

```sh
cargo test --manifest-path dextk/Cargo.toml
cargo test --manifest-path dex-shell/Cargo.toml
```

See [DEXFACE_REWRITE.md](DEXFACE_REWRITE.md) for the migration plan.
