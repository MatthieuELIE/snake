use macroquad::prelude::*;

use snake::game::{Game, HEIGHT, WIDTH};
use snake::position::Position;

const CELL: i32 = 32;
const CELL_SIZE: f32 = CELL as f32;
pub const WINDOW_WIDTH: i32 = WIDTH * CELL;
pub const WINDOW_HEIGHT: i32 = HEIGHT * CELL;

pub fn draw(game: &Game) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let color = if (x + y) % 2 == 0 { GRAY } else { DARKGRAY };
            draw_cell(Position { x, y }, color);
        }
    }

    if let Some(apple) = game.apple() {
        draw_cell(apple, RED);
    }

    for &segment in game.snake().segments().iter().skip(1) {
        draw_cell(segment, DARKGREEN);
    }

    draw_cell(game.snake().head(), GREEN);
}

fn draw_cell(position: Position, color: Color) {
    let (x, y) = cell_origin(position);

    draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, color);
}

fn cell_origin(position: Position) -> (f32, f32) {
    (position.x as f32 * CELL_SIZE, position.y as f32 * CELL_SIZE)
}

#[cfg(test)]
mod tests;
