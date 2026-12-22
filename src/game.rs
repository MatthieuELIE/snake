use std::collections::VecDeque;

use crate::direction::Direction;
use crate::position::Position;
use crate::snake::Snake;

pub const WIDTH: i32 = 20;
pub const HEIGHT: i32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Over,
    Won,
}

pub struct Game {
    snake: Snake,
    apple: Option<Position>,
    score: u32,
    status: Status,
    wanted: VecDeque<Direction>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            snake: Snake::new(
                Position {
                    x: WIDTH / 2,
                    y: HEIGHT / 2,
                },
                3,
                Direction::Right,
            ),
            apple: None,
            score: 0,
            status: Status::Playing,
            wanted: VecDeque::new(),
        }
    }

    pub fn restart(self) -> Self {
        if self.status == Status::Over || self.status == Status::Won {
            return Self::new();
        }

        self
    }

    pub fn tick(self) -> Self {
        if self.status == Status::Over || self.status == Status::Won {
            return self;
        }

        self.take_wanted_turn().advance().end_if_lost()
    }

    fn take_wanted_turn(mut self) -> Self {
        match self.wanted.pop_front() {
            Some(direction) => self.turn(direction),
            None => self,
        }
    }

    fn advance(self) -> Self {
        let next_head = self.snake.head().step(self.snake.direction());
        if self.apple == Some(next_head) {
            return Self {
                snake: self.snake.grow(),
                apple: None,
                score: self.score + 1,
                ..self
            };
        }

        Self {
            snake: self.snake.step(),
            ..self
        }
    }

    fn end_if_lost(self) -> Self {
        if self.snake.hits_wall(WIDTH, HEIGHT) || self.snake.bites_itself() {
            return Self {
                status: Status::Over,
                ..self
            };
        }

        self
    }

    pub fn place_apple(self, pick: impl Fn(usize) -> usize) -> Self {
        if self.apple.is_some() {
            return self;
        }

        let free_cells = self.free_cells();
        if free_cells.is_empty() {
            return Self {
                status: Status::Won,
                ..self
            };
        }

        let apple = free_cells[pick(free_cells.len())];
        self.with_apple(apple)
    }

    fn free_cells(&self) -> Vec<Position> {
        (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| Position { x, y }))
            .filter(|cell| !self.snake.segments().contains(cell))
            .collect()
    }

    fn with_apple(self, apple: Position) -> Self {
        Self {
            apple: Some(apple),
            ..self
        }
    }

    pub fn turn(self, direction: Direction) -> Self {
        if self.status == Status::Over || self.status == Status::Won {
            return self;
        }

        Self {
            snake: self.snake.turn(direction),
            ..self
        }
    }

    pub fn want(mut self, direction: Direction) -> Self {
        let last = self
            .wanted
            .back()
            .copied()
            .unwrap_or(self.snake.direction());
        if direction == last || direction == last.opposite() {
            return self;
        }

        self.wanted.push_back(direction);

        self
    }

    pub fn snake(&self) -> &Snake {
        &self.snake
    }

    pub fn apple(&self) -> Option<Position> {
        self.apple
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn status(&self) -> Status {
        self.status
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
