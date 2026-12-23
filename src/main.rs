mod input;
mod render;
mod textures;

use macroquad::miniquad::date;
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
    rand::srand(date::now() as u64);

    let textures = textures::load();
    let mut game = Game::new();
    let mut elapsed: f32 = 0.0;

    loop {
        game = game.place_apple(|free| rand::gen_range(0, free));

        if let Some(direction) = get_last_key_pressed().and_then(input::direction) {
            game = game.want(direction);
        }

        if is_key_pressed(KeyCode::Space) {
            game = game.restart();
        }

        let (due, rest) = clock::advance(elapsed, get_frame_time());
        elapsed = rest;
        if due {
            game = game.tick();
        }

        render::draw(&game, &textures, get_time());
        next_frame().await;
    }
}
