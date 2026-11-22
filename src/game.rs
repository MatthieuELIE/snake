use crate::direction::Direction;
use crate::position::Position;
use crate::snake::Snake;

pub const WIDTH: i32 = 20;
pub const HEIGHT: i32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Over,
}

pub struct Game {
    snake: Snake,
    apple: Option<Position>,
    score: u32,
    status: Status,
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
        }
    }

    pub fn tick(self) -> Self {
        if self.status == Status::Over {
            return self;
        }

        let snake = self.snake.step();
        let next = if self.apple == Some(snake.head()) {
            Self {
                snake: self.snake.grow(),
                apple: None,
                score: self.score + 1,
                ..self
            }
        } else {
            Self { snake, ..self }
        };

        if next.snake.hits_wall(WIDTH, HEIGHT) || next.snake.bites_itself() {
            return Self {
                status: Status::Over,
                ..next
            };
        }

        next
    }

    pub fn free_cells(&self) -> Vec<Position> {
        (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| Position { x, y }))
            .filter(|cell| !self.snake.segments().contains(cell))
            .collect()
    }

    pub fn with_apple(self, apple: Position) -> Self {
        Self {
            apple: Some(apple),
            ..self
        }
    }

    pub fn turn(self, direction: Direction) -> Self {
        Self {
            snake: self.snake.turn(direction),
            ..self
        }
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
