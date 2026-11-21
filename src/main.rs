mod render;

use macroquad::prelude::*;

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
    let game = Game::new();

    loop {
        render::draw(&game);
        next_frame().await;
    }
}
