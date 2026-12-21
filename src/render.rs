use macroquad::prelude::*;

use snake::game::{Game, HEIGHT, Status, WIDTH};
use snake::hud;
use snake::piece::{self, Sprite};
use snake::position::Position;
use snake::snake::Snake;

use crate::textures::Textures;

const CELL: i32 = 32;
const CELL_SIZE: f32 = CELL as f32;
pub const WINDOW_WIDTH: i32 = WIDTH * CELL;
pub const WINDOW_HEIGHT: i32 = HEIGHT * CELL;
const FONT_SIZE: u16 = 18;

pub fn draw(game: &Game, textures: &Textures) {
    draw_board(game, textures);
    draw_snake(game.snake(), textures);
    draw_score(game.score());

    if let Some(text) = end_text(game.status(), game.score()) {
        draw_centered_text(&text);
    }
}

fn draw_board(game: &Game, textures: &Textures) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            draw_sprite(Position { x, y }, &textures.background);
        }
    }

    if let Some(apple) = game.apple() {
        draw_sprite(apple, &textures.apple);
    }
}

fn draw_snake(snake: &Snake, textures: &Textures) {
    for (sprite, position, rotation) in piece::sprites(snake) {
        draw_rotated_sprite(position, texture(textures, sprite), rotation);
    }
}

fn texture(textures: &Textures, sprite: Sprite) -> &Texture2D {
    match sprite {
        Sprite::Head => &textures.head,
        Sprite::Body => &textures.body,
        Sprite::Corner => &textures.corner,
        Sprite::Tail => &textures.tail,
    }
}

fn draw_score(score: u32) {
    let text = hud::score_text(score);
    let dimensions = measure_text(&text, None, FONT_SIZE, 1.0);

    draw_text(&text, 0.0, dimensions.offset_y, FONT_SIZE as f32, WHITE);
}

fn end_text(status: Status, score: u32) -> Option<String> {
    match status {
        Status::Playing => None,
        Status::Over => Some(hud::game_over_text(score)),
        Status::Won => Some(hud::won_text(score)),
    }
}

fn draw_centered_text(text: &str) {
    let dimensions = measure_text(text, None, FONT_SIZE, 1.0);

    draw_text(
        text,
        WINDOW_WIDTH as f32 / 2.0 - dimensions.width / 2.0,
        WINDOW_HEIGHT as f32 / 2.0 - dimensions.height / 2.0 + dimensions.offset_y,
        FONT_SIZE as f32,
        YELLOW,
    );
}

fn draw_sprite(position: Position, texture: &Texture2D) {
    let (x, y) = cell_origin(position);

    draw_texture(texture, x, y, WHITE);
}

fn draw_rotated_sprite(position: Position, texture: &Texture2D, rotation: f32) {
    let (x, y) = cell_origin(position);

    draw_texture_ex(
        texture,
        x,
        y,
        WHITE,
        DrawTextureParams {
            rotation,
            ..Default::default()
        },
    );
}

fn cell_origin(position: Position) -> (f32, f32) {
    (position.x as f32 * CELL_SIZE, position.y as f32 * CELL_SIZE)
}

#[cfg(test)]
mod tests;
