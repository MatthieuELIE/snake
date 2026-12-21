use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn no_tick_is_due_under_150_ms() {
    let (due, elapsed) = advance(0.0, 0.1);

    assert!(!due);
    assert!(close(elapsed, 0.1), "elapsed was {elapsed}");
}

#[test]
fn frames_add_up_until_a_tick_is_due() {
    let (due, elapsed) = advance(0.1, 0.04);

    assert!(!due);
    assert!(close(elapsed, 0.14), "elapsed was {elapsed}");
}

#[test]
fn a_tick_is_due_at_exactly_150_ms() {
    let (due, elapsed) = advance(0.0, 0.15);

    assert!(due);
    assert!(close(elapsed, 0.0), "elapsed was {elapsed}");
}

#[test]
fn a_tick_keeps_the_surplus() {
    let (due, elapsed) = advance(0.1, 0.1);

    assert!(due);
    assert!(close(elapsed, 0.05), "elapsed was {elapsed}");
}

#[test]
fn a_two_second_frame_gives_a_single_tick() {
    let (due, elapsed) = advance(0.0, 2.0);

    assert!(due);
    assert!(elapsed < TICK, "elapsed was {elapsed}");
}

#[test]
fn a_long_frame_keeps_the_time_already_waited() {
    let (due, elapsed) = advance(0.1, 2.0);

    assert!(due);
    assert!(close(elapsed, 0.1), "elapsed was {elapsed}");
}

#[test]
fn no_tick_is_due_on_the_frame_after_a_long_one() {
    let (_, elapsed) = advance(0.0, 2.0);
    let (due, _) = advance(elapsed, 1.0 / 60.0);

    assert!(!due);
}
