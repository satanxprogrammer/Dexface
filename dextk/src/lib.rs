#![forbid(unsafe_code)]
//! DexTK: compact UI primitives for the Dexface desktop.
//!
//! This crate deliberately has no third-party dependencies and no platform
//! bindings. Window-system and renderer integrations live in separate crates,
//! keeping the core usable in tests, headless tools, and low-memory sessions.

pub mod raster;

use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WidgetId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self { origin: Point { x, y }, size: Size { width, height } }
    }

    pub fn contains(self, point: Point) -> bool {
        let right = self.origin.x.saturating_add(self.size.width.min(i32::MAX as u32) as i32);
        let bottom = self.origin.y.saturating_add(self.size.height.min(i32::MAX as u32) as i32);
        point.x >= self.origin.x && point.y >= self.origin.y
            && point.x < right && point.y < bottom
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Color {
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const TRANSPARENT: Self = Self { red: 0, green: 0, blue: 0, alpha: 0 };

    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue, alpha: 255 }
    }

    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self { red, green, blue, alpha }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    pub text: Color,
    pub muted_text: Color,
    pub border: Color,
    pub accent: Color,
    pub accent_text: Color,
}

impl Palette {
    pub const fn monochrome() -> Self {
        Self {
            background: Color::rgb(12, 12, 12),
            surface: Color::rgb(24, 24, 24),
            elevated: Color::rgb(34, 34, 34),
            text: Color::rgb(248, 248, 248),
            muted_text: Color::rgb(166, 166, 166),
            border: Color::rgb(58, 58, 58),
            accent: Color::WHITE,
            accent_text: Color::BLACK,
        }
    }

    pub const fn light() -> Self {
        Self {
            background: Color::rgb(247, 247, 247),
            surface: Color::WHITE,
            elevated: Color::rgb(235, 235, 235),
            text: Color::rgb(18, 18, 18),
            muted_text: Color::rgb(92, 92, 92),
            border: Color::rgb(218, 218, 218),
            accent: Color::BLACK,
            accent_text: Color::WHITE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub palette: Palette,
    pub corner_radius: u8,
    pub spacing: u8,
    pub high_contrast: bool,
}

impl Theme {
    pub const fn dark() -> Self {
        Self { palette: Palette::monochrome(), corner_radius: 8, spacing: 8, high_contrast: false }
    }

    pub const fn light() -> Self {
        Self { palette: Palette::light(), corner_radius: 8, spacing: 8, high_contrast: false }
    }

    pub const fn with_accent(mut self, accent: Color, accent_text: Color) -> Self {
        self.palette.accent = accent;
        self.palette.accent_text = accent_text;
        self
    }

    pub const fn compact(mut self) -> Self {
        self.spacing = 4;
        self.corner_radius = 5;
        self
    }
}

impl Default for Theme {
    fn default() -> Self { Self::dark() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis { Horizontal, Vertical }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Length {
    Pixels(u16),
    Fill,
    Content,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Insets {
    pub top: u8,
    pub right: u8,
    pub bottom: u8,
    pub left: u8,
}

impl Insets {
    pub const fn all(value: u8) -> Self {
        Self { top: value, right: value, bottom: value, left: value }
    }

    pub const fn symmetric(horizontal: u8, vertical: u8) -> Self {
        Self { top: vertical, right: horizontal, bottom: vertical, left: horizontal }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetKind {
    Container { axis: Axis, gap: u8 },
    Label,
    Button,
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widget {
    pub id: WidgetId,
    pub kind: WidgetKind,
    pub bounds: Rect,
    pub padding: Insets,
    pub enabled: bool,
    pub text: String,
    pub children: Vec<Widget>,
}

impl Widget {
    pub fn new(id: WidgetId, kind: WidgetKind) -> Self {
        Self {
            id, kind, bounds: Rect::default(), padding: Insets::all(0),
            enabled: true, text: String::new(), children: Vec::new(),
        }
    }

    pub fn label(id: WidgetId, text: impl Into<String>) -> Self {
        let mut widget = Self::new(id, WidgetKind::Label);
        widget.text = text.into();
        widget
    }

    pub fn button(id: WidgetId, text: impl Into<String>) -> Self {
        let mut widget = Self::new(id, WidgetKind::Button);
        widget.text = text.into();
        widget.padding = Insets::symmetric(12, 8);
        widget
    }

    pub fn container(id: WidgetId, axis: Axis, gap: u8) -> Self {
        Self::new(id, WidgetKind::Container { axis, gap })
    }

    pub fn push(&mut self, child: Widget) {
        self.children.push(child);
    }

    pub fn find(&self, id: WidgetId) -> Option<&Widget> {
        if self.id == id { return Some(self); }
        self.children.iter().find_map(|child| child.find(id))
    }

    pub fn find_mut(&mut self, id: WidgetId) -> Option<&mut Widget> {
        if self.id == id { return Some(self); }
        self.children.iter_mut().find_map(|child| child.find_mut(id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEvent {
    PointerMoved(Point),
    PointerPressed(Point),
    PointerReleased(Point),
    KeyPressed { key_code: u32 },
    FocusChanged(Option<WidgetId>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiAction {
    Clicked(WidgetId),
    Focused(WidgetId),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiTree {
    pub root: Option<Widget>,
    pub focused: Option<WidgetId>,
    pressed: Option<WidgetId>,
}

impl UiTree {
    pub fn new(root: Widget) -> Self {
        Self { root: Some(root), focused: None, pressed: None }
    }

    pub fn dispatch(&mut self, event: UiEvent) -> Option<UiAction> {
        match event {
            UiEvent::FocusChanged(id) => {
                self.focused = id;
                id.map(UiAction::Focused)
            }
            UiEvent::PointerPressed(point) => {
                self.pressed = self.hit_test(point);
                self.pressed.map(UiAction::Focused)
            }
            UiEvent::PointerReleased(point) => {
                let released = self.hit_test(point);
                let pressed = self.pressed.take();
                match (pressed, released) {
                    (Some(a), Some(b)) if a == b => Some(UiAction::Clicked(a)),
                    _ => None,
                }
            }
            UiEvent::PointerMoved(_) | UiEvent::KeyPressed { .. } => None,
        }
    }

    fn hit_test(&self, point: Point) -> Option<WidgetId> {
        fn visit(widget: &Widget, point: Point, found: &mut Option<WidgetId>) {
            for child in &widget.children { visit(child, point, found); }
            if widget.enabled && widget.kind == WidgetKind::Button && widget.bounds.contains(point) {
                *found = Some(widget.id);
            }
        }
        let mut found = None;
        if let Some(root) = &self.root { visit(root, point, &mut found); }
        found
    }
}

/// A backend-neutral primitive emitted by a UI or desktop surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaintCommand {
    FillRect { rect: Rect, color: Color, radius: u8 },
    StrokeRect { rect: Rect, color: Color, width: u8, radius: u8 },
    Line { from: Point, to: Point, color: Color, width: u8 },
    Text { origin: Point, value: String, color: Color, size: u16 },
}

/// A single frame's drawing commands. Backends consume this list in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub size: Size,
    pub commands: Vec<PaintCommand>,
}

impl Frame {
    pub fn new(size: Size) -> Self { Self { size, commands: Vec::new() } }

    pub fn fill(&mut self, rect: Rect, color: Color, radius: u8) {
        if rect.size.width == 0 || rect.size.height == 0 { return; }
        self.commands.push(PaintCommand::FillRect { rect, color, radius });
    }

    pub fn stroke(&mut self, rect: Rect, color: Color, width: u8, radius: u8) {
        if rect.size.width == 0 || rect.size.height == 0 || width == 0 { return; }
        self.commands.push(PaintCommand::StrokeRect { rect, color, width, radius });
    }

    pub fn text(&mut self, origin: Point, value: impl Into<String>, color: Color, size: u16) {
        let value = value.into();
        if !value.is_empty() && size > 0 {
            self.commands.push(PaintCommand::Text { origin, value, color, size });
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildError(pub &'static str);

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.0) }
}

impl std::error::Error for BuildError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_omits_empty_primitives_and_keeps_order() {
        let mut frame = Frame::new(Size { width: 800, height: 600 });
        frame.fill(Rect::new(0, 0, 0, 10), Color::BLACK, 0);
        frame.fill(Rect::new(0, 0, 800, 600), Color::BLACK, 0);
        frame.text(Point { x: 12, y: 20 }, "Dexface", Color::WHITE, 14);
        assert_eq!(frame.commands.len(), 2);
        assert!(matches!(frame.commands[0], PaintCommand::FillRect { .. }));
        assert!(matches!(frame.commands[1], PaintCommand::Text { .. }));
    }

    #[test]
    fn monochrome_theme_is_dark_and_customizable() {
        let theme = Theme::dark().with_accent(Color::rgb(120, 180, 255), Color::BLACK);
        assert_eq!(theme.palette.background, Color::rgb(12, 12, 12));
        assert_eq!(theme.palette.accent, Color::rgb(120, 180, 255));
    }

    #[test]
    fn rectangle_uses_half_open_edges() {
        let rect = Rect::new(10, 20, 30, 40);
        assert!(rect.contains(Point { x: 10, y: 20 }));
        assert!(!rect.contains(Point { x: 40, y: 60 }));
    }

    #[test]
    fn dispatches_click_only_when_press_and_release_match() {
        let mut root = Widget::container(WidgetId(1), Axis::Vertical, 4);
        let mut button = Widget::button(WidgetId(2), "Open");
        button.bounds = Rect::new(0, 0, 100, 32);
        root.push(button);
        let mut tree = UiTree::new(root);
        tree.dispatch(UiEvent::PointerPressed(Point { x: 8, y: 8 }));
        assert_eq!(
            tree.dispatch(UiEvent::PointerReleased(Point { x: 8, y: 8 })),
            Some(UiAction::Clicked(WidgetId(2)))
        );
    }

    #[test]
    fn disabled_buttons_do_not_receive_pointer_events() {
        let mut button = Widget::button(WidgetId(2), "Disabled");
        button.bounds = Rect::new(0, 0, 100, 32);
        button.enabled = false;
        let mut tree = UiTree::new(button);
        tree.dispatch(UiEvent::PointerPressed(Point { x: 8, y: 8 }));
        assert_eq!(tree.dispatch(UiEvent::PointerReleased(Point { x: 8, y: 8 })), None);
    }
}
