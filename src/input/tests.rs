use super::*;

#[test]
fn up_arrow_gives_up() {
    assert_eq!(direction(KeyCode::Up), Some(Direction::Up));
}

#[test]
fn down_arrow_gives_down() {
    assert_eq!(direction(KeyCode::Down), Some(Direction::Down));
}

#[test]
fn left_arrow_gives_left() {
    assert_eq!(direction(KeyCode::Left), Some(Direction::Left));
}

#[test]
fn right_arrow_gives_right() {
    assert_eq!(direction(KeyCode::Right), Some(Direction::Right));
}

#[test]
fn other_keys_give_no_direction() {
    for key in [KeyCode::Space, KeyCode::W, KeyCode::Enter, KeyCode::PageUp] {
        assert_eq!(direction(key), None);
    }
}
