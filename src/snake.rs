use std::collections::VecDeque;

use crate::direction::Direction;
use crate::position::Position;

#[derive(Debug)]
pub struct Snake {
    body: VecDeque<Position>,
    direction: Direction,
}

impl Snake {
    pub fn new(head: Position, length: usize, direction: Direction) -> Self {
        let mut body = VecDeque::new();
        body.push_front(head);
        for _ in 1..length {
            let last = body.back().expect("the head was pushed before the loop");
            body.push_back(last.step(direction.opposite()));
        }

        Self { body, direction }
    }

    pub fn head(&self) -> Position {
        self.body
            .front()
            .copied()
            .expect("a snake always has a head")
    }

    pub fn segments(&self) -> &VecDeque<Position> {
        &self.body
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn step(&self) -> Self {
        let mut body = self.advanced_body();
        body.pop_back();

        Self { body, ..*self }
    }

    pub fn grow(&self) -> Self {
        Self {
            body: self.advanced_body(),
            ..*self
        }
    }

    pub fn turn(&self, direction: Direction) -> Self {
        if direction == self.direction.opposite() {
            return Self {
                body: self.body.clone(),
                ..*self
            };
        }

        Self {
            direction,
            body: self.body.clone(),
        }
    }

    pub fn hits_wall(&self, width: i32, height: i32) -> bool {
        let head = self.head();

        head.x < 0 || head.x >= width || head.y < 0 || head.y >= height
    }

    pub fn bites_itself(&self) -> bool {
        let head = self.head();

        self.body.iter().skip(1).any(|&p| p == head)
    }

    fn advanced_body(&self) -> VecDeque<Position> {
        let mut body = self.body.clone();
        body.push_front(self.head().step(self.direction));

        body
    }
}

#[cfg(test)]
mod tests;
