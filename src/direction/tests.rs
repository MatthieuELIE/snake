use std::f32::consts::{FRAC_PI_2, PI};

use super::*;

const ALL: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

#[test]
fn opposite_of_each_direction_is_right() {
    assert_eq!(Direction::Up.opposite(), Direction::Down);
    assert_eq!(Direction::Down.opposite(), Direction::Up);
    assert_eq!(Direction::Left.opposite(), Direction::Right);
    assert_eq!(Direction::Right.opposite(), Direction::Left);
}

#[test]
fn opposite_of_opposite_is_the_starting_direction() {
    for direction in ALL {
        assert_eq!(direction.opposite().opposite(), direction);
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn angle_of_right_is_no_turn() {
    assert!(close(Direction::Right.angle(), 0.0));
}

#[test]
fn angle_of_down_is_a_quarter_turn_clockwise() {
    assert!(close(Direction::Down.angle(), FRAC_PI_2));
}

#[test]
fn angle_of_left_is_a_half_turn() {
    assert!(close(Direction::Left.angle(), PI));
}

#[test]
fn angle_of_up_is_three_quarter_turns_clockwise() {
    assert!(close(Direction::Up.angle(), 3.0 * FRAC_PI_2));
}
