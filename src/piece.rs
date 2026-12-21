use std::f32::consts::{FRAC_PI_2, PI};

use crate::direction::Direction;
use crate::position::Position;
use crate::snake::Snake;

pub fn direction_between(from: Position, to: Position) -> Option<Direction> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;

    match (dx, dy) {
        (0, -1) => Some(Direction::Up),
        (0, 1) => Some(Direction::Down),
        (-1, 0) => Some(Direction::Left),
        (1, 0) => Some(Direction::Right),
        _ => None,
    }
}

/// The tail's cell, with the direction from it to the segment before it, the opposite of where the tail points; `None` for a one-cell snake.
pub fn tail_piece(snake: &Snake) -> Option<(Position, Direction)> {
    snake
        .segments()
        .iter()
        .rev()
        .zip(snake.segments().iter().rev().skip(1))
        .next()
        .and_then(|(&tail, &neighbour)| Some((tail, direction_between(tail, neighbour)?)))
}

/// A body sprite with its clockwise rotation in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    Straight(f32),
    Corner(f32),
}

/// Sprite of a body segment from the directions to its two neighbours; `None` when both lead to the same cell.
pub fn body_piece(to_previous: Direction, to_next: Direction) -> Option<Piece> {
    match (to_previous, to_next) {
        (Direction::Right, Direction::Left) | (Direction::Left, Direction::Right) => {
            Some(Piece::Straight(0.0))
        }
        (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => {
            Some(Piece::Straight(FRAC_PI_2))
        }
        (Direction::Left, Direction::Down) | (Direction::Down, Direction::Left) => {
            Some(Piece::Corner(0.0))
        }
        (Direction::Left, Direction::Up) | (Direction::Up, Direction::Left) => {
            Some(Piece::Corner(FRAC_PI_2))
        }
        (Direction::Right, Direction::Up) | (Direction::Up, Direction::Right) => {
            Some(Piece::Corner(PI))
        }
        (Direction::Right, Direction::Down) | (Direction::Down, Direction::Right) => {
            Some(Piece::Corner(FRAC_PI_2 * 3.0))
        }
        (Direction::Up, Direction::Up)
        | (Direction::Down, Direction::Down)
        | (Direction::Left, Direction::Left)
        | (Direction::Right, Direction::Right) => None,
    }
}

/// Every segment between the head and the tail with its sprite, from head to tail.
pub fn body_pieces(snake: &Snake) -> Vec<(Position, Piece)> {
    snake
        .segments()
        .iter()
        .zip(snake.segments().iter().skip(1))
        .zip(snake.segments().iter().skip(2))
        .filter_map(|((&before, &current), &after)| {
            let to_previous = direction_between(current, before)?;
            let to_next = direction_between(current, after)?;

            Some((current, body_piece(to_previous, to_next)?))
        })
        .collect()
}

/// One of the sprites the snake is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sprite {
    Head,
    Body,
    Corner,
    Tail,
}

/// Every sprite of the snake with its cell and clockwise rotation in radians, in drawing order: body, tail, then the head on top.
pub fn sprites(snake: &Snake) -> Vec<(Sprite, Position, f32)> {
    let mut sprites: Vec<_> = body_pieces(snake)
        .into_iter()
        .map(|(position, piece)| body_sprite(position, piece))
        .collect();

    if let Some((tail, direction)) = tail_piece(snake) {
        sprites.push((Sprite::Tail, tail, direction.angle()));
    }

    sprites.push((Sprite::Head, snake.head(), snake.direction().angle()));

    sprites
}

fn body_sprite(position: Position, piece: Piece) -> (Sprite, Position, f32) {
    match piece {
        Piece::Straight(angle) => (Sprite::Body, position, angle),
        Piece::Corner(angle) => (Sprite::Corner, position, angle),
    }
}

#[cfg(test)]
mod tests;
