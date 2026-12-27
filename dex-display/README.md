# Dexface graphical session

This crate provides the first actual graphical runtime for the independent
Dexface UI foundation.

## Run

```sh
cargo run -p dex-display --bin dex-session
```

The session uses **winit** to create a native Wayland or X11 client window and
**softbuffer** to present DexTK's CPU-rendered framebuffer. The existing
DexTK rasterizer and DexShell frame builder are used directly; no second UI
implementation or GPU requirement is introduced.

## Keyboard controls

- `F1` — open or close the application launcher surface.
- `F2` — open or close desktop settings.
- `Escape` — close the currently open launcher or settings surface.
- Window close — save the loaded preferences and exit.

Settings are loaded from `$XDG_CONFIG_HOME/dexface/settings.conf`, or
`$HOME/.config/dexface/settings.conf`.

## Scope

This is a regular desktop client window. It is not yet a Wayland layer-shell
background, compositor, window manager, or independent application launcher.
The next stages are pointer-driven controls, a proper layer-shell panel,
wallpaper/icon-theme loading, and compositor/window-management integration.
