#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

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
