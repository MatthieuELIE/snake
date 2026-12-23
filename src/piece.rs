use std::f32::consts::{FRAC_PI_2, PI};

use crate::direction::Direction;
use crate::position::Position;
use crate::snake::Snake;

/// The tail's cell, with the direction from it to the segment before it, the opposite of where the tail points; `None` for a one-cell snake.
pub fn tail_piece(snake: &Snake) -> Option<(Position, Direction)> {
    let mut from_tail = snake.segments().iter().rev().copied();
    let tail = from_tail.next()?;
    let neighbour = from_tail.next()?;

    Some((tail, tail.direction_to(neighbour)?))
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
    let segments = snake.segments();

    (1..segments.len() - 1)
        .filter_map(|i| piece_at(segments[i - 1], segments[i], segments[i + 1]))
        .collect()
}

fn piece_at(before: Position, current: Position, after: Position) -> Option<(Position, Piece)> {
    let to_previous = current.direction_to(before)?;
    let to_next = current.direction_to(after)?;

    Some((current, body_piece(to_previous, to_next)?))
}

/// One of the sprites the snake is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sprite {
    Head,
    Body,
    Corner,
    Tail,
}

/// Every sprite of the snake with its cell, clockwise rotation in radians and rank behind the head (0), in drawing order: body, tail, then the head on top.
pub fn sprites(snake: &Snake) -> Vec<(Sprite, Position, f32, usize)> {
    let mut sprites: Vec<_> = body_pieces(snake)
        .into_iter()
        .zip(1..)
        .map(|((position, piece), rank)| body_sprite(position, piece, rank))
        .collect();

    if let Some((tail, direction)) = tail_piece(snake) {
        let rank = snake.segments().len() - 1;

        sprites.push((Sprite::Tail, tail, direction.angle(), rank));
    }

    sprites.push((Sprite::Head, snake.head(), snake.direction().angle(), 0));

    sprites
}

fn body_sprite(position: Position, piece: Piece, rank: usize) -> (Sprite, Position, f32, usize) {
    let (sprite, angle) = match piece {
        Piece::Straight(angle) => (Sprite::Body, angle),
        Piece::Corner(angle) => (Sprite::Corner, angle),
    };

    (sprite, position, angle, rank)
}

#[cfg(test)]
mod tests;
