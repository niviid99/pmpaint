use raylib::prelude::*;

use crate::draw::{Brush, BrushMode, Canvas};

#[derive(PartialEq, Clone, Copy)]
enum ColorSelection {
    Red,
    Green,
    Blue,
    White,
}

impl ColorSelection {
    fn get_color(&self) -> Color {
        match self {
            ColorSelection::White => Color::WHITE,
            ColorSelection::Red => Color::RED,
            ColorSelection::Green => Color::GREEN,
            ColorSelection::Blue => Color::BLUE,
        }
    }
}

impl std::fmt::Display for ColorSelection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ColorSelection::White => write!(f, "White"),
            ColorSelection::Red => write!(f, "Red"),
            ColorSelection::Green => write!(f, "Green"),
            ColorSelection::Blue => write!(f, "Blue"),
        }
    }
}

pub struct Keyboard {
    brush_mode: BrushMode,
    brush_size_px: u32,
    indicator_font: Font,
    color_selection: ColorSelection,
}

impl Keyboard {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        Self {
            brush_mode: BrushMode::default(),
            brush_size_px: 10,
            indicator_font: rl
                .load_font_from_memory(thread, ".ttf", include_bytes!("../font.ttf"), 24, None)
                .unwrap(),
            color_selection: ColorSelection::White,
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

        if rl.is_key_pressed(KeyboardKey::KEY_C) {
            self.color_selection = match self.color_selection {
                ColorSelection::White => ColorSelection::Red,
                ColorSelection::Red => ColorSelection::Green,
                ColorSelection::Green => ColorSelection::Blue,
                ColorSelection::Blue => ColorSelection::White,
            };
            brush.color = self.color_selection.get_color();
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
            &format!("Color: {}", self.color_selection),
            Vector2::new(0.0, 90.0),
            24.0,
            1.0,
            Color::WHITE,
        );

        drawer.draw_text_ex(
            &self.indicator_font,
            "C - Color | B - mode | -/+ - size | Ctrl + S - save",
            Vector2::new(0.0, 570.0),
            24.0,
            1.0,
            Color::WHITE,
        );
    }
}
