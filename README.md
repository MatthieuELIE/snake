# snake

A Snake game in Rust, drawn with [macroquad](https://github.com/not-fl3/macroquad).

## Run

```sh
cargo run
```

## Controls

The arrow keys steer the snake and Space starts a new game after a game over.

## Sprites

The sprites are drawn in code, in `assets/src/snake.px.js`. `tools/sprites.sh` turns them into the PNG files of `assets/` with [pxl](https://github.com/uilianks/pxl) and [ImageMagick](https://imagemagick.org):

```sh
PXL=path/to/pxl/bin/pxl.js tools/sprites.sh
```

## License

MIT, see [LICENSE](LICENSE).
