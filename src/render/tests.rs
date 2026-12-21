use super::*;

#[test]
fn cell_origin_of_the_first_cell_is_the_corner_of_the_window() {
    assert_eq!(cell_origin(Position { x: 0, y: 0 }), (0.0, 0.0));
}

#[test]
fn cell_origin_is_32_pixels_per_cell() {
    assert_eq!(cell_origin(Position { x: 2, y: 5 }), (64.0, 160.0));
}

#[test]
fn cell_origin_of_a_head_past_the_left_wall_is_left_of_the_window() {
    assert_eq!(cell_origin(Position { x: -1, y: 4 }), (-32.0, 128.0));
}

#[test]
fn end_text_of_a_game_in_progress_is_none() {
    assert_eq!(end_text(Status::Playing, 4), None);
}

#[test]
fn end_text_of_a_lost_game_is_the_game_over_text() {
    assert_eq!(end_text(Status::Over, 4), Some(hud::game_over_text(4)));
}

#[test]
fn end_text_of_a_won_game_is_the_win_text() {
    assert_eq!(end_text(Status::Won, 397), Some(hud::won_text(397)));
}
