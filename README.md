# snake

A Snake game in Rust, drawn with [macroquad](https://github.com/not-fl3/macroquad). I'm writing it by hand to learn Rust, one small step at a time, so the history reads as a list of what I learned.

## Run

```sh
cargo run
```

Run it from the repository folder: the game loads its sprites from `assets/`.

## Controls

The arrow keys steer the snake and Space starts a new game after a game over.

## Sprites

The sprites are text grids in `assets/src/`, which `tools/sprites.sh` turns into the PNG files of `assets/` with [ImageMagick](https://imagemagick.org).

## License

MIT, see [LICENSE](LICENSE).
