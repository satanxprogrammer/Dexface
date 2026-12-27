//! Small dependency-free software rasterizer for DexTK paint frames.
//!
//! This backend is intended for previews, tests, and lightweight display
//! adapters. Pixels are stored as 0x00RRGGBB words for easy presentation APIs.

use crate::{Color, Frame, PaintCommand, Point, Rect, Size};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterBuffer {
    size: Size,
    pixels: Vec<u32>,
}

impl RasterBuffer {
    pub fn new(size: Size, clear: Color) -> Self {
        let count = (size.width as usize).saturating_mul(size.height as usize);
        let mut buffer = Self { size, pixels: vec![0; count] };
        buffer.clear(clear);
        buffer
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(pack(color));
    }

    pub fn render(&mut self, frame: &Frame) {
        self.size = frame.size;
        let required = (self.size.width as usize).saturating_mul(self.size.height as usize);
        if self.pixels.len() != required {
            self.pixels.resize(required, 0);
        }
        for command in &frame.commands {
            match command {
                PaintCommand::FillRect { rect, color, radius } => {
                    self.fill_rect(*rect, *color, *radius);
                }
                PaintCommand::StrokeRect { rect, color, width, .. } => {
                    self.stroke_rect(*rect, *color, *width);
                }
                PaintCommand::Line { from, to, color, width } => {
                    self.line(*from, *to, *color, *width);
                }
                PaintCommand::Text { origin, value, color, size } => {
                    self.text(*origin, value, *color, *size);
                }
            }
        }
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color, radius: u8) {
        if rect.size.width == 0 || rect.size.height == 0 {
            return;
        }
        let left = rect.origin.x.max(0) as u32;
        let top = rect.origin.y.max(0) as u32;
        let right = rect.origin.x.saturating_add(rect.size.width.min(i32::MAX as u32) as i32)
            .max(0).min(self.size.width as i32) as u32;
        let bottom = rect.origin.y.saturating_add(rect.size.height.min(i32::MAX as u32) as i32)
            .max(0).min(self.size.height as i32) as u32;
        if left >= right || top >= bottom {
            return;
        }

        let r = u32::from(radius)
            .min(rect.size.width.saturating_sub(1) / 2)
            .min(rect.size.height.saturating_sub(1) / 2);
        for y in top..bottom {
            for x in left..right {
                if r == 0 || inside_rounded_rect(x, y, rect, r) {
                    self.blend_pixel(x, y, color);
                }
            }
        }
    }

    pub fn stroke_rect(&mut self, rect: Rect, color: Color, width: u8) {
        if width == 0 || rect.size.width == 0 || rect.size.height == 0 {
            return;
        }
        let w = u32::from(width).min(rect.size.width).min(rect.size.height);
        self.fill_rect(Rect::new(rect.origin.x, rect.origin.y, rect.size.width, w), color, 0);
        self.fill_rect(
            Rect::new(rect.origin.x, rect.origin.y.saturating_add((rect.size.height - w) as i32), rect.size.width, w),
            color,
            0,
        );
        self.fill_rect(Rect::new(rect.origin.x, rect.origin.y, w, rect.size.height), color, 0);
        self.fill_rect(
            Rect::new(rect.origin.x.saturating_add((rect.size.width - w) as i32), rect.origin.y, w, rect.size.height),
            color,
            0,
        );
    }

    pub fn line(&mut self, from: Point, to: Point, color: Color, width: u8) {
        let mut x = from.x;
        let mut y = from.y;
        let dx = (to.x - from.x).abs();
        let sx = if from.x < to.x { 1 } else { -1 };
        let dy = -(to.y - from.y).abs();
        let sy = if from.y < to.y { 1 } else { -1 };
        let mut error = dx + dy;
        let thickness = i32::from(width.max(1));
        loop {
            let offset = thickness / 2;
            self.fill_rect(
                Rect::new(x - offset, y - offset, thickness as u32, thickness as u32),
                color,
                0,
            );
            if x == to.x && y == to.y {
                break;
            }
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                y += sy;
            }
        }
    }

    pub fn text(&mut self, origin: Point, value: &str, color: Color, size: u16) {
        if size == 0 {
            return;
        }
        let scale = i32::from((size / 7).max(1));
        let mut cursor_x = origin.x;
        for character in value.chars() {
            if character == '\n' {
                cursor_x = origin.x;
                continue;
            }
            let rows = glyph(character.to_ascii_uppercase());
            for (row, bits) in rows.iter().enumerate() {
                for column in 0..5 {
                    if bits & (1 << (4 - column)) != 0 {
                        self.fill_rect(
                            Rect::new(
                                cursor_x + column * scale,
                                origin.y + row as i32 * scale,
                                scale as u32,
                                scale as u32,
                            ),
                            color,
                            0,
                        );
                    }
                }
            }
            cursor_x = cursor_x.saturating_add(6 * scale);
        }
    }

    fn blend_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.size.width || y >= self.size.height {
            return;
        }
        let index = (y as usize)
            .saturating_mul(self.size.width as usize)
            .saturating_add(x as usize);
        if let Some(pixel) = self.pixels.get_mut(index) {
            if color.alpha == 255 {
                *pixel = pack(color);
            } else if color.alpha != 0 {
                let old_r = ((*pixel >> 16) & 0xff) as u32;
                let old_g = ((*pixel >> 8) & 0xff) as u32;
                let old_b = (*pixel & 0xff) as u32;
                let a = u32::from(color.alpha);
                let inv = 255 - a;
                let red = (u32::from(color.red) * a + old_r * inv) / 255;
                let green = (u32::from(color.green) * a + old_g * inv) / 255;
                let blue = (u32::from(color.blue) * a + old_b * inv) / 255;
                *pixel = (red << 16) | (green << 8) | blue;
            }
        }
    }
}

fn pack(color: Color) -> u32 {
    (u32::from(color.red) << 16) | (u32::from(color.green) << 8) | u32::from(color.blue)
}

fn inside_rounded_rect(x: u32, y: u32, rect: Rect, radius: u32) -> bool {
    let left = rect.origin.x.max(0) as u32;
    let top = rect.origin.y.max(0) as u32;
    let right = left.saturating_add(rect.size.width);
    let bottom = top.saturating_add(rect.size.height);
    let nearest_x = x.clamp(left + radius, right.saturating_sub(radius + 1));
    let nearest_y = y.clamp(top + radius, bottom.saturating_sub(radius + 1));
    let dx = x.abs_diff(nearest_x);
    let dy = y.abs_diff(nearest_y);
    dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy)) <= radius.saturating_mul(radius)
}

fn glyph(character: char) -> [u8; 7] {
    match character {
        'A' => [14,17,17,31,17,17,17], 'B' => [30,17,17,30,17,17,30],
        'C' => [14,17,16,16,16,17,14], 'D' => [30,17,17,17,17,17,30],
        'E' => [31,16,16,30,16,16,31], 'F' => [31,16,16,30,16,16,16],
        'G' => [14,17,16,23,17,17,15], 'H' => [17,17,17,31,17,17,17],
        'I' => [14,4,4,4,4,4,14], 'J' => [7,2,2,2,18,18,12],
        'K' => [17,18,20,24,20,18,17], 'L' => [16,16,16,16,16,16,31],
        'M' => [17,27,21,21,17,17,17], 'N' => [17,25,21,19,17,17,17],
        'O' => [14,17,17,17,17,17,14], 'P' => [30,17,17,30,16,16,16],
        'Q' => [14,17,17,17,21,18,13], 'R' => [30,17,17,30,20,18,17],
        'S' => [15,16,16,14,1,1,30], 'T' => [31,4,4,4,4,4,4],
        'U' => [17,17,17,17,17,17,14], 'V' => [17,17,17,17,17,10,4],
        'W' => [17,17,17,21,21,21,10], 'X' => [17,17,10,4,10,17,17],
        'Y' => [17,17,10,4,4,4,4], 'Z' => [31,1,2,4,8,16,31],
        '0' => [14,17,19,21,25,17,14], '1' => [4,12,4,4,4,4,14],
        '2' => [14,17,1,2,4,8,31], '3' => [30,1,1,14,1,1,30],
        '4' => [2,6,10,18,31,2,2], '5' => [31,16,16,30,1,1,30],
        '6' => [14,16,16,30,17,17,14], '7' => [31,1,2,4,8,8,8],
        '8' => [14,17,17,14,17,17,14], '9' => [14,17,17,15,1,1,14],
        ':' => [0,4,4,0,4,4,0], '.' => [0,0,0,0,0,6,6],
        '-' => [0,0,0,31,0,0,0], '_' => [0,0,0,0,0,0,31],
        '/' => [1,2,2,4,8,8,16], ' ' => [0;7],
        _ => [31,17,5,4,4,0,4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_and_clips_rectangles() {
        let mut buffer = RasterBuffer::new(Size { width: 4, height: 3 }, Color::BLACK);
        buffer.fill_rect(Rect::new(-1, 1, 3, 2), Color::WHITE, 0);
        assert_eq!(buffer.pixels()[4], 0x00ff_ffff);
        assert_eq!(buffer.pixels()[5], 0x00ff_ffff);
        assert_eq!(buffer.pixels()[6], 0);
    }

    #[test]
    fn rasterizes_frame_text_and_background() {
        let mut frame = Frame::new(Size { width: 40, height: 16 });
        frame.fill(Rect::new(0, 0, 40, 16), Color::BLACK, 0);
        frame.text(Point { x: 1, y: 1 }, "A", Color::WHITE, 7);
        let mut buffer = RasterBuffer::new(frame.size, Color::BLACK);
        buffer.render(&frame);
        assert!(buffer.pixels().iter().any(|pixel| *pixel == 0x00ff_ffff));
    }

    #[test]
    fn tiny_rounded_rectangles_do_not_panic() {
        let mut buffer = RasterBuffer::new(Size { width: 2, height: 2 }, Color::BLACK);
        buffer.fill_rect(Rect::new(0, 0, 2, 2), Color::WHITE, 8);
        assert_eq!(buffer.pixels().len(), 4);
    }

    #[test]
    fn alpha_blends_over_existing_pixels() {
        let mut buffer = RasterBuffer::new(Size { width: 1, height: 1 }, Color::BLACK);
        buffer.fill_rect(Rect::new(0, 0, 1, 1), Color::rgba(255, 255, 255, 128), 0);
        assert_eq!(buffer.pixels()[0], 0x0080_8080);
    }
}
