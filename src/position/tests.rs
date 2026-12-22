use super::*;

const CENTER: Position = Position { x: 10, y: 10 };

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

#[test]
fn neighbour_above_is_up() {
    assert_eq!(
        CENTER.direction_to(Position { x: 10, y: 9 }),
        Some(Direction::Up)
    );
}

#[test]
fn neighbour_below_is_down() {
    assert_eq!(
        CENTER.direction_to(Position { x: 10, y: 11 }),
        Some(Direction::Down)
    );
}

#[test]
fn neighbour_on_the_left_is_left() {
    assert_eq!(
        CENTER.direction_to(Position { x: 9, y: 10 }),
        Some(Direction::Left)
    );
}

#[test]
fn neighbour_on_the_right_is_right() {
    assert_eq!(
        CENTER.direction_to(Position { x: 11, y: 10 }),
        Some(Direction::Right)
    );
}

#[test]
fn cells_two_apart_have_no_direction() {
    assert_eq!(CENTER.direction_to(Position { x: 12, y: 10 }), None);
}

#[test]
fn diagonal_cells_have_no_direction() {
    assert_eq!(CENTER.direction_to(Position { x: 11, y: 11 }), None);
}

#[test]
fn same_cell_has_no_direction() {
    assert_eq!(CENTER.direction_to(CENTER), None);
}
