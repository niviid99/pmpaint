mod controlls;
mod draw;

use raylib::prelude::*;

use crate::{
    controlls::Keyboard,
    draw::{Brush, Canvas},
};

fn main() {
    let (mut rl, thread) = raylib::init().size(800, 600).title("pmpaint").build();
    rl.set_target_fps(90);

    let mut canvas = Canvas::new(&mut rl, &thread);
    let mut brush = Brush::default();

    let mut kb = Keyboard::new(&mut rl, &thread);

    while !rl.window_should_close() {
        kb.update(&mut rl, &mut brush, &mut canvas);

        brush.draw(&mut rl, &mut canvas);
        canvas.update(&mut rl, &thread);

        let mut drawer = rl.begin_drawing(&thread);
        drawer.clear_background(Color::BLACK);

        canvas.render(&mut drawer);
        kb.draw_indicator(&mut drawer);

        drawer.draw_fps(0, 0);
    }
}
