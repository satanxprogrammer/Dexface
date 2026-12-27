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

The active root Cargo workspace contains the independent `dextk` and `dex-shell` crates. The inherited Hexface components remain in the repository for staged migration, but are deliberately excluded from the default build because they still depend on a system-installed HexTk SDK. Dexface now has a persistent settings store and a `dex-settings` command-line preferences utility. This is a functional foundation, not yet a complete graphical desktop session or compositor.

## Build and test

From the repository root:

```sh
cargo test --workspace
cargo run -p dex-shell --bin dex-settings -- show
cargo run -p dex-shell --bin dex-settings -- set appearance light
cargo run -p dex-shell --bin dex-settings -- set panel_position left
cargo run -p dex-shell --bin dex-settings -- reset
```

Preferences are stored in `$XDG_CONFIG_HOME/dexface/settings.conf`, or `~/.config/dexface/settings.conf` when XDG_CONFIG_HOME is not set.

See [DEXFACE_REWRITE.md](DEXFACE_REWRITE.md) for the migration plan.
