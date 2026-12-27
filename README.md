# Dexface

Dexface is a lightweight, Rust-first desktop project with a restrained
monochrome visual direction and a Hyprland-inspired workflow.

## Active Rust foundation

- **DexTK** (`dextk/`) — dependency-free UI primitives, event dispatch,
  drawing commands, and a small CPU rasterizer.
- **DexShell** (`dex-shell/`) — desktop state, panel layout, launcher/settings
  surfaces, workspace model, and persistent preferences.
- **Dex Display** (`dex-display/`) — the first native graphical session,
  using winit for a Wayland/X11 client window and softbuffer for CPU
  framebuffer presentation.

## Run the graphical session

```sh
cargo run -p dex-display --bin dex-session
```

Keyboard shortcuts: `F1` opens the launcher, `F2` opens settings, and
`Escape` closes the active overlay.

The session renders the actual DexTK/DexShell frame in a native window. It is
a client application, not yet a full Wayland compositor or layer-shell desktop.

## Settings

```sh
cargo run -p dex-shell --bin dex-settings -- show
cargo run -p dex-shell --bin dex-settings -- set appearance light
cargo run -p dex-shell --bin dex-settings -- set panel_position top
```

Preferences are stored under `$XDG_CONFIG_HOME/dexface/settings.conf`, or
`$HOME/.config/dexface/settings.conf`.

## Current limitations

Pointer-driven controls, application launching, wallpaper and icon-theme
loading, layer-shell integration, and compositor/window management are still
being migrated. The inherited Hexface/HexTk tree remains available for staged
porting and retains its required licensing notices.

See [DEXFACE_REWRITE.md](DEXFACE_REWRITE.md) for the migration plan.
