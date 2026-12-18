use super::*;

const CENTER: Position = Position { x: 10, y: 10 };

#[test]
fn neighbour_above_is_up() {
    assert_eq!(
        direction_between(CENTER, Position { x: 10, y: 9 }),
        Some(Direction::Up)
    );
}

#[test]
fn neighbour_below_is_down() {
    assert_eq!(
        direction_between(CENTER, Position { x: 10, y: 11 }),
        Some(Direction::Down)
    );
}

#[test]
fn neighbour_on_the_left_is_left() {
    assert_eq!(
        direction_between(CENTER, Position { x: 9, y: 10 }),
        Some(Direction::Left)
    );
}

#[test]
fn neighbour_on_the_right_is_right() {
    assert_eq!(
        direction_between(CENTER, Position { x: 11, y: 10 }),
        Some(Direction::Right)
    );
}

#[test]
fn cells_two_apart_have_no_direction() {
    assert_eq!(direction_between(CENTER, Position { x: 12, y: 10 }), None);
}

#[test]
fn diagonal_cells_have_no_direction() {
    assert_eq!(direction_between(CENTER, Position { x: 11, y: 11 }), None);
}

#[test]
fn same_cell_has_no_direction() {
    assert_eq!(direction_between(CENTER, CENTER), None);
}

#[test]
fn tail_of_a_straight_snake_leads_to_its_neighbour() {
    let snake = Snake::new(CENTER, 3, Direction::Right);

    assert_eq!(tail_direction(&snake), Some(Direction::Right));
}

#[test]
fn tail_of_a_long_snake_leads_to_its_neighbour() {
    let snake = Snake::new(CENTER, 5, Direction::Right);

    assert_eq!(tail_direction(&snake), Some(Direction::Right));
}

#[test]
fn tail_follows_the_turn_once_the_body_has_passed_it() {
    let snake = Snake::new(CENTER, 3, Direction::Right)
        .turn(Direction::Down)
        .step()
        .step();

    assert_eq!(tail_direction(&snake), Some(Direction::Down));
}

#[test]
fn tail_keeps_its_direction_until_the_turn_reaches_it() {
    let snake = Snake::new(CENTER, 3, Direction::Right)
        .turn(Direction::Down)
        .step();

    assert_eq!(tail_direction(&snake), Some(Direction::Right));
}

#[test]
fn one_cell_snake_has_no_tail_direction() {
    let snake = Snake::new(CENTER, 1, Direction::Right);

    assert_eq!(tail_direction(&snake), None);
}
