mod render;

use macroquad::prelude::*;

use snake::clock;
use snake::game::Game;

fn window_conf() -> Conf {
    Conf {
        window_title: "snake".to_string(),
        window_width: render::WINDOW_WIDTH,
        window_height: render::WINDOW_HEIGHT,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    let mut elapsed: f32 = 0.0;

    loop {
        if game.apple().is_none() {
            let free_cells = game.free_cells();
            let i = rand::gen_range(0, free_cells.len());
            game = game.with_apple(free_cells[i]);
        }

        let (due, rest) = clock::advance(elapsed, get_frame_time());
        elapsed = rest;
        if due {
            game = game.tick();
        }

        render::draw(&game);
        next_frame().await;
    }
}
