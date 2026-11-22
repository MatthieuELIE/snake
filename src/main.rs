mod input;
mod render;

use macroquad::miniquad::date;
use macroquad::prelude::*;

use snake::clock;
use snake::direction::Direction;
use snake::game::{Game, Status};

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
    rand::srand(date::now() as u64);

    let mut game = Game::new();
    let mut elapsed: f32 = 0.0;
    let mut wanted: Option<Direction> = None;

    loop {
        if game.apple().is_none() {
            let free_cells = game.free_cells();
            let i = rand::gen_range(0, free_cells.len());
            game = game.with_apple(free_cells[i]);
        }

        if let Some(direction) = get_last_key_pressed().and_then(input::direction) {
            wanted = Some(direction);
        }

        if is_key_pressed(KeyCode::Space) && game.status() == Status::Over {
            game = Game::new();
            wanted = None;
        }

        let (due, rest) = clock::advance(elapsed, get_frame_time());
        elapsed = rest;
        if due {
            if let Some(direction) = wanted {
                game = game.turn(direction);
            }

            game = game.tick();
        }

        render::draw(&game);
        next_frame().await;
    }
}
