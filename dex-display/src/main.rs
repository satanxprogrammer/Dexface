//! Dexface's first native graphical session.
//!
//! This is a normal Wayland/X11 client window, not a compositor. Winit selects
//! the available platform and Softbuffer presents the CPU-rendered DexTK frame.
use std::num::NonZeroU32;
use std::sync::Arc;

use dex_shell::{DexShell, ShellEvent, settings::SettingsStore};
use dextk::{raster::RasterBuffer, Size};
use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

type DexSurface = Surface<winit::event_loop::OwnedDisplayHandle, Arc<Window>>;

struct DexfaceSession {
    window: Option<Arc<Window>>,
    surface: Option<DexSurface>,
    shell: DexShell,
    raster: Option<RasterBuffer>,
}

impl DexfaceSession {
    fn new() -> Self {
        let settings = SettingsStore::user()
            .load()
            .unwrap_or_else(|error| {
                eprintln!("Dexface: using defaults (settings could not be read: {error})");
                dex_shell::ShellSettings::default()
            });
        let mut shell = DexShell::default();
        shell.settings = settings;
        Self { window: None, surface: None, shell, raster: None }
    }

    fn draw(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };
        let physical = window.inner_size();
        let (Some(width), Some(height)) = (
            NonZeroU32::new(physical.width),
            NonZeroU32::new(physical.height),
        ) else {
            return;
        };

        if surface.resize(width, height).is_err() {
            eprintln!("Dexface: could not resize the display buffer");
            return;
        }

        let size = Size { width: width.get(), height: height.get() };
        let frame = self.shell.render_frame(size);
        let raster = self.raster.get_or_insert_with(|| {
            RasterBuffer::new(size, self.shell.palette().background)
        });
        raster.render(&frame);

        let mut buffer = match surface.buffer_mut() {
            Ok(buffer) => buffer,
            Err(error) => {
                eprintln!("Dexface: could not acquire display buffer: {error}");
                return;
            }
        };
        let pixels = raster.pixels();
        if buffer.len() != pixels.len() {
            eprintln!("Dexface: display buffer size did not match the rendered frame");
            return;
        }
        buffer.copy_from_slice(pixels);
        window.pre_present_notify();
        if let Err(error) = buffer.present() {
            eprintln!("Dexface: could not present frame: {error}");
        }
    }

    fn toggle_launcher(&mut self) {
        if self.shell.launcher_open {
            self.shell.dispatch(ShellEvent::CloseLauncher);
        } else {
            self.shell.dispatch(ShellEvent::OpenLauncher);
        }
    }

    fn toggle_settings(&mut self) {
        if self.shell.settings_open {
            self.shell.dispatch(ShellEvent::CloseSettings);
        } else {
            self.shell.dispatch(ShellEvent::OpenSettings);
        }
    }
}

impl ApplicationHandler for DexfaceSession {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Dexface")
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(LogicalSize::new(720.0, 480.0));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                eprintln!("Dexface: could not create window: {error}");
                event_loop.exit();
                return;
            }
        };

        let context = match Context::new(event_loop.owned_display_handle()) {
            Ok(context) => context,
            Err(error) => {
                eprintln!("Dexface: display backend unavailable: {error}");
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                eprintln!("Dexface: could not create display surface: {error}");
                event_loop.exit();
                return;
            }
        };

        self.window = Some(window.clone());
        self.surface = Some(surface);
        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.window.as_ref().is_none_or(|window| window.id() != window_id) {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                let _ = SettingsStore::user().save(&self.shell.settings);
                event_loop.exit();
            }
            WindowEvent::Resized(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) => {
                        if self.shell.launcher_open {
                            self.shell.dispatch(ShellEvent::CloseLauncher);
                        } else if self.shell.settings_open {
                            self.shell.dispatch(ShellEvent::CloseSettings);
                        }
                    }
                    Key::Named(NamedKey::F1) => self.toggle_launcher(),
                    Key::Named(NamedKey::F2) => self.toggle_settings(),
                    _ => {}
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut session = DexfaceSession::new();
    event_loop.run_app(&mut session)?;
    Ok(())
}
