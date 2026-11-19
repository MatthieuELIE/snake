use crate::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub fn step(self, direction: Direction) -> Self {
        match direction {
            Direction::Up => Self {
                y: self.y - 1,
                ..self
            },
            Direction::Down => Self {
                y: self.y + 1,
                ..self
            },
            Direction::Left => Self {
                x: self.x - 1,
                ..self
            },
            Direction::Right => Self {
                x: self.x + 1,
                ..self
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_up_decreases_y() {
        assert_eq!(
            Position { x: 3, y: 7 }.step(Direction::Up),
            Position { x: 3, y: 6 }
        );
    }

    #[test]
    fn step_down_increases_y() {
        assert_eq!(
            Position { x: 3, y: 7 }.step(Direction::Down),
            Position { x: 3, y: 8 }
        );
    }

    #[test]
    fn step_left_decreases_x() {
        assert_eq!(
            Position { x: 3, y: 7 }.step(Direction::Left),
            Position { x: 2, y: 7 }
        );
    }

    #[test]
    fn step_right_increases_x() {
        assert_eq!(
            Position { x: 3, y: 7 }.step(Direction::Right),
            Position { x: 4, y: 7 }
        );
    }

    #[test]
    fn step_up_from_top_row_gives_negative_y() {
        assert_eq!(
            Position { x: 3, y: 0 }.step(Direction::Up),
            Position { x: 3, y: -1 }
        );
    }

    #[test]
    fn positions_with_same_coordinates_are_equal() {
        assert_eq!(Position { x: 3, y: 7 }, Position { x: 3, y: 7 });
    }

    #[test]
    fn copied_position_stays_usable() {
        let original = Position { x: 3, y: 7 };
        let copy = original;

        assert_eq!(original, copy);
    }
}
