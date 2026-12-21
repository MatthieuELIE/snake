use super::*;

#[test]
fn score_text_of_a_new_game_is_score_0() {
    assert_eq!(score_text(0), "Score: 0");
}

#[test]
fn score_text_shows_every_digit_of_the_score() {
    assert_eq!(score_text(12), "Score: 12");
}

#[test]
fn game_over_text_shows_the_score_and_the_key_to_play_again() {
    assert_eq!(game_over_text(3), "Game over - Score: 3 - Press Space");
}

#[test]
fn won_text_shows_the_score_and_the_key_to_play_again() {
    assert_eq!(won_text(397), "You win - Score: 397 - Press Space");
}
