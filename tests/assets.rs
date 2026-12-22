use std::fs;
use std::path::Path;

const SPRITES: [&str; 6] = ["apple", "background", "body", "corner", "head", "tail"];
const SIZE: u32 = 32;

/// Width and height of a PNG, read from its header.
fn dimensions(name: &str) -> (u32, u32) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(format!("{name}.png"));
    let bytes = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());

    (number(16), number(20))
}

#[test]
fn every_sprite_is_32_by_32() {
    for name in SPRITES {
        assert_eq!(dimensions(name), (SIZE, SIZE), "{name}.png");
    }
}
