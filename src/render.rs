use macroquad::prelude::*;

use snake::game::{Game, HEIGHT, Status, WIDTH};
use snake::hud;
use snake::piece::{self, Piece};
use snake::position::Position;

use crate::textures::Textures;

const CELL: i32 = 32;
const CELL_SIZE: f32 = CELL as f32;
pub const WINDOW_WIDTH: i32 = WIDTH * CELL;
pub const WINDOW_HEIGHT: i32 = HEIGHT * CELL;
const FONT_SIZE: u16 = 18;

pub fn draw(game: &Game, textures: &Textures) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            draw_sprite(Position { x, y }, &textures.background);
        }
    }

    if let Some(apple) = game.apple() {
        draw_sprite(apple, &textures.apple);
    }

    let snake = game.snake();

    for (position, piece) in piece::body_pieces(snake) {
        let (texture, rotation) = match piece {
            Piece::Straight(angle) => (&textures.body, angle),
            Piece::Corner(angle) => (&textures.corner, angle),
        };

        draw_rotated_sprite(position, texture, rotation);
    }

    if let Some(direction) = piece::tail_direction(snake) {
        let tail = snake
            .segments()
            .back()
            .copied()
            .expect("a snake with a tail direction has a tail");

        draw_rotated_sprite(tail, &textures.tail, direction.angle());
    }

    draw_rotated_sprite(snake.head(), &textures.head, snake.direction().angle());

    let score_text = hud::score_text(game.score());
    let score_text_dimensions = measure_text(&score_text, None, FONT_SIZE, 1.0);

    draw_text(
        &score_text,
        0.0,
        score_text_dimensions.offset_y,
        FONT_SIZE as f32,
        WHITE,
    );

    let end_text = match game.status() {
        Status::Playing => None,
        Status::Over => Some(hud::game_over_text(game.score())),
        Status::Won => Some(hud::won_text(game.score())),
    };

    if let Some(end_text) = end_text {
        let end_text_dimensions = measure_text(&end_text, None, FONT_SIZE, 1.0);

        draw_text(
            &end_text,
            WINDOW_WIDTH as f32 / 2.0 - end_text_dimensions.width / 2.0,
            WINDOW_HEIGHT as f32 / 2.0 - end_text_dimensions.height / 2.0
                + end_text_dimensions.offset_y,
            FONT_SIZE as f32,
            YELLOW,
        );
    }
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
