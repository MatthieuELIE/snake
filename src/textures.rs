use macroquad::prelude::*;

pub struct Textures {
    pub apple: Texture2D,
    pub background: Texture2D,
    pub head: Texture2D,
    pub tail: Texture2D,
    pub body: Texture2D,
    pub corner: Texture2D,
}

pub fn load() -> Textures {
    let apple = load_pixel_art(include_bytes!("../assets/apple.png"));
    let background = load_pixel_art(include_bytes!("../assets/background.png"));
    let head = load_pixel_art(include_bytes!("../assets/head.png"));
    let tail = load_pixel_art(include_bytes!("../assets/tail.png"));
    let body = load_pixel_art(include_bytes!("../assets/body.png"));
    let corner = load_pixel_art(include_bytes!("../assets/corner.png"));

    Textures {
        apple,
        background,
        head,
        tail,
        body,
        corner,
    }
}

fn load_pixel_art(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, None);
    texture.set_filter(FilterMode::Nearest);

    texture
}
