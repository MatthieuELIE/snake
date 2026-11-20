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

    fn advanced_body(&self) -> VecDeque<Position> {
        let mut body = self.body.clone();
        body.push_front(self.head().step(self.direction));

        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: Position = Position { x: 10, y: 10 };

    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    #[test]
    fn new_snake_of_length_3_has_3_segments() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        assert_eq!(snake.segments().len(), 3);
    }

    #[test]
    fn new_snake_head_is_the_given_position() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        assert_eq!(snake.head(), CENTER);
    }

    #[test]
    fn second_segment_is_opposite_to_the_direction() {
        for direction in ALL {
            let snake = Snake::new(CENTER, 3, direction);

            assert_eq!(snake.segments()[1], CENTER.step(direction.opposite()));
        }
    }

    #[test]
    fn segments_line_up_behind_the_head() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        assert_eq!(
            *snake.segments(),
            [
                Position { x: 10, y: 10 },
                Position { x: 9, y: 10 },
                Position { x: 8, y: 10 },
            ]
        );
    }

    #[test]
    fn new_snake_keeps_its_direction() {
        let snake = Snake::new(CENTER, 3, Direction::Up);

        assert_eq!(snake.direction(), Direction::Up);
    }

    #[test]
    fn step_moves_the_head_one_cell_in_the_direction() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let moved = snake.step();

        assert_eq!(moved.head(), CENTER.step(Direction::Right));
    }

    #[test]
    fn step_keeps_the_length_and_drops_the_tail() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let moved = snake.step();

        assert_eq!(moved.segments().len(), 3);
        assert!(!moved.segments().contains(&Position { x: 8, y: 10 }));
    }

    #[test]
    fn step_leaves_the_original_snake_unchanged() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        snake.step();

        assert_eq!(
            *snake.segments(),
            [
                Position { x: 10, y: 10 },
                Position { x: 9, y: 10 },
                Position { x: 8, y: 10 },
            ]
        );
    }

    #[test]
    fn grow_adds_one_segment() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let grown = snake.grow();

        assert_eq!(grown.segments().len(), 4);
    }

    #[test]
    fn grow_keeps_the_tail() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let grown = snake.grow();

        assert_eq!(
            *grown.segments(),
            [
                Position { x: 11, y: 10 },
                Position { x: 10, y: 10 },
                Position { x: 9, y: 10 },
                Position { x: 8, y: 10 },
            ]
        );
    }

    #[test]
    fn grow_moves_the_head_like_step() {
        for direction in ALL {
            let snake = Snake::new(CENTER, 3, direction);

            assert_eq!(snake.grow().head(), snake.step().head());
        }
    }

    #[test]
    fn grow_keeps_the_direction() {
        let snake = Snake::new(CENTER, 3, Direction::Up);

        assert_eq!(snake.grow().direction(), Direction::Up);
    }

    #[test]
    fn grow_leaves_the_original_snake_unchanged() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        snake.grow();

        assert_eq!(snake.segments().len(), 3);
    }

    #[test]
    fn turn_to_a_side_changes_the_direction() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        assert_eq!(snake.turn(Direction::Up).direction(), Direction::Up);
        assert_eq!(snake.turn(Direction::Down).direction(), Direction::Down);
    }

    #[test]
    fn turn_to_a_side_keeps_the_body() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let turned = snake.turn(Direction::Up);

        assert_eq!(turned.segments(), snake.segments());
    }

    #[test]
    fn turned_snake_steps_in_the_new_direction() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let moved = snake.turn(Direction::Up).step();

        assert_eq!(moved.head(), CENTER.step(Direction::Up));
    }

    #[test]
    fn turn_back_keeps_the_direction() {
        for direction in ALL {
            let snake = Snake::new(CENTER, 3, direction);

            assert_eq!(snake.turn(direction.opposite()).direction(), direction);
        }
    }

    #[test]
    fn turn_back_keeps_the_body() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        let turned = snake.turn(Direction::Left);

        assert_eq!(turned.segments(), snake.segments());
    }

    #[test]
    fn turn_leaves_the_original_snake_unchanged() {
        let snake = Snake::new(CENTER, 3, Direction::Right);

        snake.turn(Direction::Up);

        assert_eq!(snake.direction(), Direction::Right);
    }
}
