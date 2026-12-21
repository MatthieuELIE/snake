const TICK: f32 = 0.15;

pub fn advance(elapsed: f32, frame: f32) -> (bool, f32) {
    let total = elapsed + frame.min(TICK);

    if total >= TICK {
        return (true, total - TICK);
    }

    (false, total)
}

#[cfg(test)]
mod tests;
