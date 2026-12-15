use raylib::prelude::*;

use crate::draw::{Brush, BrushMode, Canvas};

pub struct Keyboard {
    brush_mode: BrushMode,
    brush_size_px: u32,
    indicator_font: Font,
}

impl Keyboard {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        Self {
            brush_mode: BrushMode::default(),
            brush_size_px: 10,
            indicator_font: rl
                .load_font_from_memory(thread, ".ttf", include_bytes!("../font.ttf"), 24, None)
                .unwrap(),
        }
    }

    pub fn update(&mut self, rl: &mut RaylibHandle, brush: &mut Brush, canvas: &mut Canvas) {
        if rl.is_key_pressed(KeyboardKey::KEY_B) {
            brush.mode = match brush.mode {
                BrushMode::SolidBrush => BrushMode::Erase,
                BrushMode::Erase => BrushMode::SolidBrush,
            };
            self.brush_mode = brush.mode.clone();
        }

        if rl.is_key_pressed(KeyboardKey::KEY_EQUAL) {
            self.brush_size_px += 5;
            brush.size_px = self.brush_size_px;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_MINUS) {
            self.brush_size_px -= 5;
            brush.size_px = self.brush_size_px;
        }

        if rl.is_key_down(KeyboardKey::KEY_LEFT_CONTROL) && rl.is_key_pressed(KeyboardKey::KEY_S) {
            canvas.save();
        }
    }

    pub fn draw_indicator(&self, drawer: &mut RaylibDrawHandle) {
        drawer.draw_text_ex(
            &self.indicator_font,
            &format!("Mode: {}", self.brush_mode),
            Vector2::new(0.0, 50.0),
            24.0,
            1.0,
            Color::WHITE,
        );

        drawer.draw_text_ex(
            &self.indicator_font,
            &format!("Size: {}", self.brush_size_px),
            Vector2::new(0.0, 70.0),
            24.0,
            1.0,
            Color::WHITE,
        );

        drawer.draw_text_ex(
            &self.indicator_font,
            "B - mode | -/+ - size | Ctrl + S - save as canvas.ppm",
            Vector2::new(0.0, 570.0),
            24.0,
            1.0,
            Color::WHITE,
        );
    }
}
