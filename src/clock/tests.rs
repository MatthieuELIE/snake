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
