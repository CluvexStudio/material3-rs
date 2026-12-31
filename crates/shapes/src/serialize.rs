use std::error::Error;
use std::fmt;

use crate::cubic::Cubic;
use crate::feature::{Feature, FeatureKind};

/// Writes features as a text for [`parse_features`].
pub fn serialize_features(features: &[Feature]) -> String {
    let mut text = String::from("V1");
    for feature in features {
        text.push(match feature.kind() {
            FeatureKind::Edge => 'n',
            FeatureKind::ConvexCorner => 'x',
            FeatureKind::ConcaveCorner => 'o',
        });
        let end = feature.end();
        let coordinates: Vec<String> = feature
            .cubics()
            .iter()
            .flat_map(|cubic| &cubic.0[..6])
            .chain(&[end.x, end.y])
            .map(f32::to_string)
            .collect();
        text += &coordinates.join(",");
    }
    text
}

/// Reads features from the format of `FeatureSerializer` in `androidx.graphics.shapes`.
///
/// # Errors
///
/// Returns an error if the text has no features, or if their numbers are not complete.
pub fn parse_features(text: &str) -> Result<Vec<Feature>, ParseFeaturesError> {
    let is_tag = |c: char| c.is_ascii_alphabetic();
    let text = skip_version(text);
    let start = text.find(is_tag).ok_or(ParseFeaturesError::NoFeatures)?;

    let mut features = Vec::new();
    let mut rest = &text[start..];
    while let Some(tag) = rest.chars().next() {
        rest = &rest[1..];
        let (coordinates, following) = rest.split_at(rest.find(is_tag).unwrap_or(rest.len()));
        let kind = match tag {
            'x' => FeatureKind::ConvexCorner,
            'o' => FeatureKind::ConcaveCorner,
            _ => FeatureKind::Edge,
        };
        features.push(Feature::new_unchecked(kind, parse_cubics(coordinates)?));
        rest = following;
    }
    Ok(features)
}

fn skip_version(text: &str) -> &str {
    let is_digit = |c: char| c.is_ascii_digit();
    match text.trim_start().strip_prefix('V') {
        Some(version) if version.starts_with(is_digit) => version.trim_start_matches(is_digit),
        _ => text,
    }
}

fn parse_cubics(text: &str) -> Result<Vec<Cubic>, ParseFeaturesError> {
    let coordinates = text
        .split(',')
        .map(str::trim)
        .map(|number| {
            number.parse().map_err(|_| ParseFeaturesError::InvalidNumber(number.to_owned()))
        })
        .collect::<Result<Vec<f32>, _>>()?;
    let count = coordinates.len();
    if count < 8 || count % 6 != 2 {
        return Err(ParseFeaturesError::CoordinateCount(count));
    }
    let cubics = coordinates.windows(8).step_by(6);
    Ok(cubics.map(|cubic| Cubic(std::array::from_fn(|i| cubic[i]))).collect())
}

/// The reason why [`parse_features`] cannot read a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseFeaturesError {
    /// There is no feature in the text.
    NoFeatures,
    /// This part of the text is not a number.
    InvalidNumber(String),
    /// A feature has this number of coordinates, instead of 2 and 6 more for each curve.
    CoordinateCount(usize),
}

impl fmt::Display for ParseFeaturesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFeatures => f.write_str("the text does not contain any features"),
            Self::InvalidNumber(text) => write!(f, "`{text}` is not a number"),
            Self::CoordinateCount(count) => {
                write!(f, "a feature has {count} coordinates instead of 2 plus 6 for each curve")
            }
        }
    }
}

impl Error for ParseFeaturesError {}
