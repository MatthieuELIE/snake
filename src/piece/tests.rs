use std::f32::consts::{FRAC_PI_2, PI};

use super::*;

const CENTER: Position = Position { x: 10, y: 10 };

#[test]
fn tail_of_a_straight_snake_leads_to_its_neighbour() {
    let snake = Snake::new(CENTER, 3, Direction::Right);

    assert_eq!(
        tail_piece(&snake),
        Some((Position { x: 8, y: 10 }, Direction::Right))
    );
}

#[test]
fn tail_of_a_long_snake_leads_to_its_neighbour() {
    let snake = Snake::new(CENTER, 5, Direction::Right);

    assert_eq!(
        tail_piece(&snake),
        Some((Position { x: 6, y: 10 }, Direction::Right))
    );
}

#[test]
fn tail_follows_the_turn_once_the_body_has_passed_it() {
    let snake = Snake::new(CENTER, 3, Direction::Right)
        .turn(Direction::Down)
        .step()
        .step();

    assert_eq!(tail_piece(&snake), Some((CENTER, Direction::Down)));
}

#[test]
fn tail_keeps_its_direction_until_the_turn_reaches_it() {
    let snake = Snake::new(CENTER, 3, Direction::Right)
        .turn(Direction::Down)
        .step();

    assert_eq!(
        tail_piece(&snake),
        Some((Position { x: 9, y: 10 }, Direction::Right))
    );
}

#[test]
fn one_cell_snake_has_no_tail_piece() {
    let snake = Snake::new(CENTER, 1, Direction::Right);

    assert_eq!(tail_piece(&snake), None);
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

fn assert_piece(actual: Option<Piece>, expected: Piece) {
    let same = match (actual, expected) {
        (Some(Piece::Straight(a)), Piece::Straight(b))
        | (Some(Piece::Corner(a)), Piece::Corner(b)) => close(a, b),
        _ => false,
    };

    assert!(same, "expected {expected:?}, got {actual:?}");
}

fn assert_piece_both_ways(one: Direction, other: Direction, expected: Piece) {
    assert_piece(body_piece(one, other), expected);
    assert_piece(body_piece(other, one), expected);
}

#[test]
fn left_and_right_neighbours_make_a_horizontal_body() {
    assert_piece_both_ways(Direction::Left, Direction::Right, Piece::Straight(0.0));
}

#[test]
fn up_and_down_neighbours_make_a_vertical_body() {
    assert_piece_both_ways(Direction::Up, Direction::Down, Piece::Straight(FRAC_PI_2));
}

#[test]
fn left_and_down_neighbours_make_an_unturned_corner() {
    assert_piece_both_ways(Direction::Left, Direction::Down, Piece::Corner(0.0));
}

#[test]
fn left_and_up_neighbours_make_a_corner_turned_by_a_quarter() {
    assert_piece_both_ways(Direction::Left, Direction::Up, Piece::Corner(FRAC_PI_2));
}

#[test]
fn up_and_right_neighbours_make_a_corner_turned_by_a_half() {
    assert_piece_both_ways(Direction::Up, Direction::Right, Piece::Corner(PI));
}

#[test]
fn right_and_down_neighbours_make_a_corner_turned_by_three_quarters() {
    assert_piece_both_ways(
        Direction::Right,
        Direction::Down,
        Piece::Corner(3.0 * FRAC_PI_2),
    );
}

#[test]
fn neighbours_on_the_same_side_make_no_piece() {
    for direction in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        assert_eq!(body_piece(direction, direction), None);
    }
}

fn assert_body_pieces(snake: &Snake, expected: &[(Position, Piece)]) {
    let actual = body_pieces(snake);

    assert_eq!(actual.len(), expected.len(), "got {actual:?}");

    for (&(position, piece), &(expected_position, expected_piece)) in actual.iter().zip(expected) {
        assert_eq!(position, expected_position);
        assert_piece(Some(piece), expected_piece);
    }
}

#[test]
fn body_pieces_leave_out_the_head_and_the_tail() {
    let snake = Snake::new(CENTER, 4, Direction::Right);

    assert_body_pieces(
        &snake,
        &[
            (Position { x: 9, y: 10 }, Piece::Straight(0.0)),
            (Position { x: 8, y: 10 }, Piece::Straight(0.0)),
        ],
    );
}

#[test]
fn body_pieces_follow_a_turn_from_head_to_tail() {
    let snake = Snake::new(CENTER, 5, Direction::Right)
        .turn(Direction::Down)
        .step()
        .step();

    assert_body_pieces(
        &snake,
        &[
            (Position { x: 10, y: 11 }, Piece::Straight(FRAC_PI_2)),
            (CENTER, Piece::Corner(0.0)),
            (Position { x: 9, y: 10 }, Piece::Straight(0.0)),
        ],
    );
}

#[test]
fn two_cell_snake_has_no_body_piece() {
    let snake = Snake::new(CENTER, 2, Direction::Right);

    assert_body_pieces(&snake, &[]);
}

#[test]
fn one_cell_snake_has_no_body_piece() {
    let snake = Snake::new(CENTER, 1, Direction::Right);

    assert_body_pieces(&snake, &[]);
}

#[test]
fn sprites_of_a_straight_snake_are_body_tail_then_head() {
    let snake = Snake::new(CENTER, 3, Direction::Right);

    assert_eq!(
        sprites(&snake),
        [
            (Sprite::Body, Position { x: 9, y: 10 }, 0.0, 1),
            (Sprite::Tail, Position { x: 8, y: 10 }, 0.0, 2),
            (Sprite::Head, CENTER, 0.0, 0),
        ]
    );
}

#[test]
fn sprites_give_the_corner_sprite_and_its_angle() {
    let snake = Snake::new(CENTER, 3, Direction::Right)
        .turn(Direction::Up)
        .step();

    assert_eq!(
        sprites(&snake),
        [
            (Sprite::Corner, CENTER, FRAC_PI_2, 1),
            (Sprite::Tail, Position { x: 9, y: 10 }, 0.0, 2),
            (Sprite::Head, Position { x: 10, y: 9 }, FRAC_PI_2 * 3.0, 0),
        ]
    );
}

#[test]
fn sprites_give_the_vertical_body_its_angle() {
    let snake = Snake::new(CENTER, 3, Direction::Down);

    assert_eq!(
        sprites(&snake)[0],
        (Sprite::Body, Position { x: 10, y: 9 }, FRAC_PI_2, 1)
    );
}

#[test]
fn sprites_turn_the_tail_toward_its_neighbour() {
    let snake = Snake::new(CENTER, 3, Direction::Left);

    assert_eq!(
        sprites(&snake)[1],
        (Sprite::Tail, Position { x: 12, y: 10 }, PI, 2)
    );
}

#[test]
fn sprites_turn_the_head_to_the_direction_of_the_snake() {
    let snake = Snake::new(CENTER, 3, Direction::Down);

    assert_eq!(
        sprites(&snake).last(),
        Some(&(Sprite::Head, CENTER, FRAC_PI_2, 0))
    );
}

#[test]
fn sprites_rank_each_segment_by_its_distance_from_the_head() {
    let snake = Snake::new(CENTER, 4, Direction::Right);

    let ranks: Vec<_> = sprites(&snake)
        .into_iter()
        .map(|(sprite, _, _, rank)| (sprite, rank))
        .collect();

    assert_eq!(
        ranks,
        [
            (Sprite::Body, 1),
            (Sprite::Body, 2),
            (Sprite::Tail, 3),
            (Sprite::Head, 0),
        ]
    );
}

#[test]
fn sprites_of_a_one_cell_snake_are_only_the_head() {
    let snake = Snake::new(CENTER, 1, Direction::Right);

    assert_eq!(sprites(&snake), [(Sprite::Head, CENTER, 0.0, 0)]);
}
