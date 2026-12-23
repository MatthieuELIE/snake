const FRAMES_PER_SECOND: f64 = 10.0;
const LAG_FRAMES: i64 = 2;

/// Index of the frame to show, out of `count`, `time` seconds after the start, by the snake segment `rank` places behind the head.
pub fn frame(time: f64, rank: usize, count: usize) -> usize {
    let elapsed_frames = (time * FRAMES_PER_SECOND) as i64;
    let lagged = elapsed_frames - LAG_FRAMES * rank as i64;

    lagged.rem_euclid(count as i64) as usize
}

#[cfg(test)]
mod tests;
