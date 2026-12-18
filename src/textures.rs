use macroquad::prelude::*;

pub struct Textures {
    pub apple: Texture2D,
    pub background: Texture2D,
    pub head: Texture2D,
    pub tail: Texture2D,
}

pub async fn load() -> Result<Textures, macroquad::Error> {
    let apple = load_pixel_art("assets/apple.png").await?;
    let background = load_pixel_art("assets/background.png").await?;
    let head = load_pixel_art("assets/head.png").await?;
    let tail = load_pixel_art("assets/tail.png").await?;

    Ok(Textures {
        apple,
        background,
        head,
        tail,
    })
}

async fn load_pixel_art(path: &str) -> Result<Texture2D, macroquad::Error> {
    let texture = load_texture(path).await?;
    texture.set_filter(FilterMode::Nearest);

    Ok(texture)
}
