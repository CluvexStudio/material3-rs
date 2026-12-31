use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader};

use crate::image::Image;

/// The reason why [`Image::decode`] cannot read a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageError(String);

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImageError {}

impl Image {
    /// Reads a PNG, JPEG or WebP file. Photos are turned upright.
    ///
    /// # Errors
    ///
    /// Returns an error if the file has another format or is damaged.
    pub fn decode(file: &[u8]) -> Result<Self, ImageError> {
        let error = |error: image::ImageError| ImageError(error.to_string());
        let reader = ImageReader::new(Cursor::new(file)).with_guessed_format();
        let reader = reader.map_err(|error| ImageError(error.to_string()))?;
        let mut decoder = reader.into_decoder().map_err(error)?;
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let mut image = DynamicImage::from_decoder(decoder).map_err(error)?;
        image.apply_orientation(orientation);
        let (width, height) = (image.width(), image.height());
        Self::from_rgba8(width, height, image.into_rgba8().into_raw())
            .ok_or_else(|| ImageError("the image is empty".to_owned()))
    }
}
