use super::*;

#[test]
fn animation_starts_on_the_first_frame() {
    assert_eq!(frame(0.0, 0, 16), 0);
}

#[test]
fn a_frame_lasts_100_ms() {
    assert_eq!(frame(0.099, 0, 16), 0);
    assert_eq!(frame(0.1, 0, 16), 1);
    assert_eq!(frame(0.35, 0, 16), 3);
}

#[test]
fn animation_goes_back_to_the_first_frame_after_the_last() {
    assert_eq!(frame(1.55, 0, 16), 15);
    assert_eq!(frame(1.65, 0, 16), 0);
}

#[test]
fn a_segment_lags_two_frames_behind_the_one_before_it() {
    assert_eq!(frame(0.55, 1, 16), 3);
    assert_eq!(frame(0.55, 2, 16), 1);
}

#[test]
fn a_lagging_segment_starts_near_the_end_of_the_strip() {
    assert_eq!(frame(0.0, 1, 16), 14);
    assert_eq!(frame(0.0, 9, 16), 14);
}
