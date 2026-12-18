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

/// Direction from the tail to the segment before it, the opposite of where the tail points; `None` for a one-cell snake.
pub fn tail_direction(snake: &Snake) -> Option<Direction> {
    snake
        .segments()
        .iter()
        .rev()
        .zip(snake.segments().iter().rev().skip(1))
        .next()
        .and_then(|(&tail, &neighbour)| direction_between(tail, neighbour))
}

#[cfg(test)]
mod tests;
