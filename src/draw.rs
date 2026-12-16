use std::{fs::File, io::Write};

use raylib::prelude::*;

#[derive(Copy, Clone)]
struct Pixel {
    painted: bool,
    color: Color,
}

impl Default for Pixel {
    fn default() -> Self {
        Self {
            painted: false,
            color: Color::BLACK,
        }
    }
}

pub struct Canvas {
    pixels: Box<[Pixel]>,
    update_required: bool,
    pixeloptbuffer: RenderTexture2D,
}

impl Canvas {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        Self {
            pixels: vec![Pixel::default(); 800 * 600].into_boxed_slice(),
            update_required: true,
            pixeloptbuffer: rl.load_render_texture(thread, 800, 600).unwrap(),
        }
    }

    pub fn save(&self) {
        let Ok(mut file) = File::create("canvas.ppm") else {
            println!("Failed to open canvas.ppm");
            return;
        };

        let header = b"P6\n800 600\n255\n";
        let _ = file.write(header);

        let mut data = vec![0u8; 800 * 600 * 3].into_boxed_slice();
        let mut index: usize = 0;
        for pixel in &self.pixels {
            if pixel.painted {
                data[index] = pixel.color.r;
                data[index + 1] = pixel.color.g;
                data[index + 2] = pixel.color.b;
            } else {
                data[index] = 0;
                data[index + 1] = 0;
                data[index + 2] = 0;
            }
            index += 3;
        }

        let _ = file.write(data.as_ref());

        println!("Saved as canvas.ppm (or not? :3)");
    }

    pub fn update(&mut self, rl: &mut RaylibHandle, thread: &RaylibThread) {
        if self.update_required {
            let mut drawer = rl.begin_texture_mode(thread, &mut self.pixeloptbuffer);
            drawer.clear_background(Color::BLACK);
            for (index, pixel) in self.pixels.iter().enumerate() {
                if pixel.painted {
                    drawer.draw_pixel(index as i32 % 800, index as i32 / 800, pixel.color);
                }
            }
            self.update_required = false;
        }
    }

    pub fn render(&self, drawer: &mut RaylibDrawHandle) {
        drawer.draw_texture(&self.pixeloptbuffer, 0, 0, Color::WHITE);
        drawer.draw_texture_rec(
            &self.pixeloptbuffer,
            Rectangle::new(0.0, 0.0, 800.0, -600.0),
            Vector2::new(0.0, 0.0),
            Color::WHITE,
        );
    }
}

#[derive(Default, PartialEq, Clone)]
pub enum BrushMode {
    #[default]
    SolidBrush,
    Erase,
}

impl std::fmt::Display for BrushMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BrushMode::SolidBrush => write!(f, "Brush"),
            BrushMode::Erase => write!(f, "Eraser"),
        }
    }
}

pub struct Brush {
    pub size_px: u32,
    pub color: Color,
    pub mode: BrushMode,
}

impl Brush {
    pub fn draw(&self, rl: &mut RaylibHandle, canvas: &mut Canvas) {
        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            let mouse_pos = rl.get_mouse_position();
            let cx = mouse_pos.x as i32;
            let cy = mouse_pos.y as i32;
            let radius = self.size_px as i32 / 2;

            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx * dx + dy * dy > radius * radius {
                        continue;
                    }

                    let px = cx + dx;
                    let py = cy + dy;

                    if px >= 0 && px < 800 && py >= 0 && py < 600 {
                        let index = (py * 800 + px) as usize;
                        match self.mode {
                            BrushMode::SolidBrush => {
                                canvas.pixels[index] = Pixel {
                                    color: self.color,
                                    painted: true,
                                }
                            }
                            BrushMode::Erase => {
                                canvas.pixels[index] = Pixel {
                                    color: self.color,
                                    painted: false,
                                }
                            }
                        }
                        canvas.update_required = true;
                    }
                }
            }
        }
    }
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            size_px: 10,
            color: Color::WHITE,
            mode: BrushMode::default(),
        }
    }
}
