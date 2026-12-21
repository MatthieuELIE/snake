pub fn score_text(score: u32) -> String {
    format!("Score: {score}")
}

pub fn game_over_text(score: u32) -> String {
    format!("Game over - {} - Press Space", score_text(score))
}

pub fn won_text(score: u32) -> String {
    format!("You win - {} - Press Space", score_text(score))
}

#[cfg(test)]
mod tests;
