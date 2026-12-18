use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Direction {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub fn angle(self) -> f32 {
        match self {
            Self::Up => FRAC_PI_2 * 3.0,
            Self::Down => FRAC_PI_2,
            Self::Left => PI,
            Self::Right => 0.0,
        }
    }
}

#[cfg(test)]
mod tests;
