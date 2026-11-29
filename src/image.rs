//! Image

use crate::vec3::Color;

pub struct Image {
    pub height: usize,
    pub width: usize,
    pub pixels: Vec<Color>,
}
