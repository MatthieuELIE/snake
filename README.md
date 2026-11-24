# snake

A Snake game in Rust, drawn with [macroquad](https://github.com/not-fl3/macroquad). I'm writing it by hand to learn Rust, one small step at a time, so the history reads as a list of what I learned.

Work in progress: the first version is not playable yet.

## Run

```sh
cargo run
```

## Check

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Controls

The arrow keys steer the snake and Space starts a new game after a game over.

## Sprites

Each sprite is a 32×32 text grid in `assets/src/`, one character per pixel, `.` for transparent, with the colours shared in `assets/src/palette.txt`. `tools/sprites.sh` turns the grids into the PNG files in `assets/` and needs [ImageMagick](https://imagemagick.org).
