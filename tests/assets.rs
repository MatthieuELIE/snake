use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const SPRITES: [&str; 6] = ["apple", "background", "body", "corner", "head", "tail"];
const SIZE: usize = 32;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn source(name: &str) -> String {
    let path = assets().join("src").join(format!("{name}.txt"));

    fs::read_to_string(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

fn palette() -> HashSet<char> {
    source("palette")
        .lines()
        .filter_map(|line| line.chars().next())
        .collect()
}

#[test]
fn every_grid_is_32_by_32() {
    for name in SPRITES {
        let grid = source(name);
        let lines: Vec<&str> = grid.lines().collect();

        assert_eq!(lines.len(), SIZE, "{name}.txt has {} lines", lines.len());

        for (row, line) in lines.iter().enumerate() {
            let width = line.chars().count();

            assert_eq!(
                width,
                SIZE,
                "{name}.txt, line {}: {width} characters",
                row + 1
            );
        }
    }
}

#[test]
fn every_grid_uses_only_the_palette() {
    let palette = palette();

    for name in SPRITES {
        for (row, line) in source(name).lines().enumerate() {
            for pixel in line.chars() {
                assert!(
                    pixel == '.' || palette.contains(&pixel),
                    "{name}.txt, line {}: '{pixel}' is not in palette.txt",
                    row + 1
                );
            }
        }
    }
}

#[test]
fn every_png_the_game_loads_exists() {
    for name in SPRITES {
        let path = assets().join(format!("{name}.png"));

        assert!(path.is_file(), "{} is missing", path.display());
    }
}
