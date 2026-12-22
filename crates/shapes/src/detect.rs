use crate::cubic::Cubic;
use crate::feature::{Feature, FeatureKind};
use crate::math::RELAXED_EPSILON;
use crate::point::is_collinear;
use crate::polygon::RoundedPolygon;

pub(crate) fn detect_features(cubics: &[Cubic]) -> Vec<Feature> {
    let Some((&first, following)) = cubics.split_first() else {
        return Vec::new();
    };
    let mut features = Vec::new();
    let mut add = |cubic: Cubic, next: &Cubic| {
        features.push(to_feature(cubic, next));
        if !is_smooth(&cubic, next) {
            features.push(to_feature(Cubic::empty(cubic.anchor1()), next));
        }
    };
    let mut current = first;
    for next in following {
        if can_join(&current, next) {
            current = join(&current, next);
        } else {
            add(current, next);
            current = *next;
        }
    }
    add(current, &first);
    features
}

fn to_feature(cubic: Cubic, next: &Cubic) -> Feature {
    let kind = if is_straight(&cubic) {
        FeatureKind::Edge
    } else if cubic.is_convex_to(next) {
        FeatureKind::ConvexCorner
    } else {
        FeatureKind::ConcaveCorner
    };
    Feature::new_unchecked(kind, vec![cubic])
}

fn is_straight(cubic: &Cubic) -> bool {
    !cubic.is_zero_length()
        && [cubic.control0(), cubic.control1()]
            .iter()
            .all(|&c| is_collinear(cubic.anchor0(), cubic.anchor1(), c, RELAXED_EPSILON))
}

fn is_smooth(cubic: &Cubic, next: &Cubic) -> bool {
    is_collinear(cubic.control1(), next.control0(), cubic.anchor1(), RELAXED_EPSILON)
}

fn can_join(cubic: &Cubic, next: &Cubic) -> bool {
    is_straight(cubic) && is_straight(next) && is_smooth(cubic, next)
        || cubic.is_zero_length()
        || next.is_zero_length()
}

fn join(cubic: &Cubic, next: &Cubic) -> Cubic {
    let controls = if cubic.is_zero_length() { next } else { cubic };
    Cubic::new(cubic.anchor0(), controls.control0(), controls.control1(), next.anchor1())
}

pub(crate) fn make_clockwise(polygon: RoundedPolygon) -> Result<RoundedPolygon, &'static str> {
    let signed_area: f32 = polygon
        .cubics()
        .iter()
        .map(|cubic| (cubic.anchor0(), cubic.anchor1()))
        .map(|(start, end)| (end.x - start.x) * (end.y + start.y))
        .sum();
    if signed_area < 0.0 {
        return Ok(polygon);
    }
    let mut features: Vec<Feature> = polygon.features().iter().map(Feature::reversed).collect();
    features[1..].reverse();
    RoundedPolygon::try_from_features(features, Some(polygon.center()))
}
