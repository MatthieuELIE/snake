fn main() {
    let sum = add(1, 2);
    println!("{sum}");
}

fn add(left: i32, right: i32) -> i32 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_sums_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn add_handles_negative_numbers() {
        assert_eq!(add(-4, 1), -3);
    }
}
