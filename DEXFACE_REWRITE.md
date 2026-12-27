# Dexface rewrite

Dexface is being separated from the Hexface implementation in deliberate,
buildable stages. The original LGPL-2.0 license and upstream attribution remain
in place while inherited components are reviewed and replaced.

## Architecture

- **DexTK** — backend-neutral Rust UI primitives and theme system.
- **DexCore** — session, configuration, settings and desktop services.
- **DexShell** — desktop surface, panels, launcher and window-management UI.
- **DexApps** — first-party desktop applications.

## First implementation milestone

The initial DexTK crate is standalone, has no third-party dependencies, and
provides theme tokens, geometry, a small widget tree, and pointer event dispatch.
It intentionally does not claim to replace the existing HexTk-dependent desktop
until the platform adapters and applications have been migrated and tested.

## Performance policy

Prefer bounded allocations, explicit lifetimes where useful, no background
polling without a consumer, lazy loading for optional services, and measured
rendering over speculative optimization.
