use std::f32::consts::PI;
use std::sync::OnceLock;

use crate::math;
use crate::point::Point;
use crate::polygon::RoundedPolygon;
use crate::rounding::CornerRounding;

macro_rules! material_shapes {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// The shapes of Material 3 Expressive.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum MaterialShape {
            $($(#[$doc])* $name,)*
        }

        impl MaterialShape {
            /// All shapes in the order of their declaration.
            pub const ALL: [Self; 35] = [$(Self::$name,)*];

            /// Returns the name, such as `SoftBurst`.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$name => stringify!($name),)*
                }
            }
        }
    };
}

material_shapes! {
    /// A circle.
    Circle,
    /// A square with rounded corners.
    Square,
    /// A square that leans to one side.
    Slanted,
    /// A square with a round top.
    Arch,
    /// A quarter of a circle.
    Fan,
    /// The head of an arrow that points up.
    Arrow,
    /// Half of a circle.
    SemiCircle,
    /// A diagonal ellipse.
    Oval,
    /// A diagonal pill.
    Pill,
    /// A triangle with rounded corners.
    Triangle,
    /// A diamond with rounded corners.
    Diamond,
    /// A wide hexagon with rounded corners.
    ClamShell,
    /// A pentagon with rounded corners.
    Pentagon,
    /// A cut gem with seven corners.
    Gem,
    /// A sun with 8 short rays.
    Sunny,
    /// A sun with 8 longer rays.
    VerySunny,
    /// A cookie with 4 bulges.
    Cookie4Sided,
    /// A cookie with 6 bulges.
    Cookie6Sided,
    /// A cookie with 7 bulges.
    Cookie7Sided,
    /// A cookie with 9 bulges.
    Cookie9Sided,
    /// A cookie with 12 bulges.
    Cookie12Sided,
    /// A ghost with a round head and a wavy hem.
    Ghostish,
    /// A clover with 4 leaves.
    Clover4Leaf,
    /// A clover with 8 leaves.
    Clover8Leaf,
    /// A star with 12 sharp points.
    Burst,
    /// A star with 10 blunt points.
    SoftBurst,
    /// A star with 15 long, sharp points.
    Boom,
    /// A star with 16 long, blunt points.
    SoftBoom,
    /// A flower with 8 petals.
    Flower,
    /// A cloud.
    Puffy,
    /// A diamond with wavy sides.
    PuffyDiamond,
    /// A circle with an edge of steps.
    PixelCircle,
    /// A triangle that points to the right, with edges of steps.
    PixelTriangle,
    /// The two halves of a bun.
    Bun,
    /// A heart.
    Heart,
}

impl From<MaterialShape> for RoundedPolygon {
    fn from(shape: MaterialShape) -> Self {
        shape.polygon().clone()
    }
}

impl MaterialShape {
    /// Returns the outline, which fits into the square from 0.0 to 1.0. It is computed only once.
    pub fn polygon(self) -> &'static RoundedPolygon {
        static POLYGONS: [OnceLock<RoundedPolygon>; MaterialShape::ALL.len()] =
            [const { OnceLock::new() }; MaterialShape::ALL.len()];
        POLYGONS[self as usize].get_or_init(|| self.create().normalized())
    }

    fn create(self) -> RoundedPolygon {
        match self {
            Self::Circle => RoundedPolygon::circle(10, 1.0, Point::ZERO),
            Self::Square => RoundedPolygon::rectangle(1.0, 1.0, Point::ZERO, radius(0.3)),
            Self::Slanted => repeat(
                2,
                &[smooth(0.926, 0.970, 0.189, 0.811), smooth(-0.021, 0.967, 0.187, 0.057)],
            ),
            Self::Arch => {
                let rounding = [1.0, 1.0, 0.2, 0.2].map(radius);
                rotate(&RoundedPolygon::regular(4, 1.0, Point::ZERO, &rounding), -135.0)
            }
            Self::Fan => repeat(
                1,
                &[
                    smooth(1.004, 1.000, 0.148, 0.417),
                    round(0.000, 1.000, 0.151),
                    round(0.000, -0.003, 0.148),
                    round(0.978, 0.020, 0.803),
                ],
            ),
            Self::Arrow => repeat(
                1,
                &[
                    round(0.500, 0.892, 0.313),
                    round(-0.216, 1.050, 0.207),
                    smooth(0.499, -0.160, 0.215, 1.000),
                    round(1.225, 1.060, 0.211),
                ],
            ),
            Self::SemiCircle => {
                let rounding = [0.2, 0.2, 1.0, 1.0].map(radius);
                RoundedPolygon::rectangle(1.6, 1.0, Point::ZERO, &rounding)
            }
            Self::Oval => {
                let circle = RoundedPolygon::circle(8, 1.0, Point::ZERO);
                rotate(&circle.transformed(|x, y| (x, 0.64 * y)), -45.0)
            }
            Self::Pill => repeat_mirrored(
                2,
                &[round(0.961, 0.039, 0.426), sharp(1.001, 0.428), round(1.000, 0.609, 1.000)],
            ),
            Self::Triangle => {
                rotate(&RoundedPolygon::regular(3, 1.0, Point::ZERO, radius(0.2)), -90.0)
            }
            Self::Diamond => {
                repeat(2, &[smooth(0.500, 1.096, 0.151, 0.524), round(0.040, 0.500, 0.159)])
            }
            Self::ClamShell => repeat(
                2,
                &[
                    round(0.171, 0.841, 0.159),
                    round(-0.020, 0.500, 0.140),
                    round(0.170, 0.159, 0.159),
                ],
            ),
            Self::Pentagon => repeat_mirrored(
                1,
                &[
                    round(0.500, -0.009, 0.172),
                    round(1.030, 0.365, 0.164),
                    round(0.828, 0.970, 0.169),
                ],
            ),
            Self::Gem => repeat_mirrored(
                1,
                &[
                    smooth(0.499, 1.023, 0.241, 0.778),
                    round(-0.005, 0.792, 0.208),
                    round(0.073, 0.258, 0.228),
                    round(0.433, 0.000, 0.491),
                ],
            ),
            Self::Sunny => star(8, 0.8, 0.15),
            Self::VerySunny => repeat(8, &[round(0.500, 1.080, 0.085), round(0.358, 0.843, 0.085)]),
            Self::Cookie4Sided => {
                repeat(4, &[round(1.237, 1.236, 0.258), round(0.500, 0.918, 0.233)])
            }
            Self::Cookie6Sided => {
                repeat(6, &[round(0.723, 0.884, 0.394), round(0.500, 1.099, 0.398)])
            }
            Self::Cookie7Sided => rotate(&star(7, 0.75, 0.5), -90.0),
            Self::Cookie9Sided => rotate(&star(9, 0.8, 0.5), -90.0),
            Self::Cookie12Sided => rotate(&star(12, 0.8, 0.5), -90.0),
            Self::Ghostish => repeat_mirrored(
                1,
                &[
                    round(0.500, 0.000, 1.000),
                    round(1.000, 0.000, 1.000),
                    smooth(1.000, 1.140, 0.254, 0.106),
                    round(0.575, 0.906, 0.253),
                ],
            ),
            Self::Clover4Leaf => {
                repeat_mirrored(4, &[sharp(0.500, 0.074), round(0.725, -0.099, 0.476)])
            }
            Self::Clover8Leaf => repeat(8, &[sharp(0.500, 0.036), round(0.758, -0.101, 0.209)]),
            Self::Burst => repeat(12, &[round(0.500, -0.006, 0.006), round(0.592, 0.158, 0.006)]),
            Self::SoftBurst => {
                repeat(10, &[round(0.193, 0.277, 0.053), round(0.176, 0.055, 0.053)])
            }
            Self::Boom => repeat(15, &[round(0.457, 0.296, 0.007), round(0.500, -0.051, 0.007)]),
            Self::SoftBoom => repeat_mirrored(
                16,
                &[
                    sharp(0.733, 0.454),
                    round(0.839, 0.437, 0.532),
                    smooth(0.949, 0.449, 0.439, 1.000),
                    round(0.998, 0.478, 0.174),
                ],
            ),
            Self::Flower => repeat_mirrored(
                8,
                &[sharp(0.370, 0.187), round(0.416, 0.049, 0.381), round(0.479, 0.001, 0.095)],
            ),
            Self::Puffy => repeat_mirrored(
                2,
                &[
                    sharp(0.500, 0.053),
                    round(0.545, -0.040, 0.405),
                    round(0.670, -0.035, 0.426),
                    round(0.717, 0.066, 0.574),
                    sharp(0.722, 0.128),
                    round(0.777, 0.002, 0.360),
                    round(0.914, 0.149, 0.660),
                    round(0.926, 0.289, 0.660),
                    sharp(0.881, 0.346),
                    round(0.940, 0.344, 0.126),
                    round(1.003, 0.437, 0.255),
                ],
            )
            .transformed(|x, y| (x, 0.742 * y)),
            Self::PuffyDiamond => repeat_mirrored(
                4,
                &[round(0.870, 0.130, 0.146), sharp(0.818, 0.357), round(1.000, 0.332, 0.853)],
            ),
            Self::PixelCircle => repeat_mirrored(
                2,
                &[
                    sharp(0.500, 0.000),
                    sharp(0.704, 0.000),
                    sharp(0.704, 0.065),
                    sharp(0.843, 0.065),
                    sharp(0.843, 0.148),
                    sharp(0.926, 0.148),
                    sharp(0.926, 0.296),
                    sharp(1.000, 0.296),
                ],
            ),
            Self::PixelTriangle => repeat_mirrored(
                1,
                &[
                    sharp(0.110, 0.500),
                    sharp(0.113, 0.000),
                    sharp(0.287, 0.000),
                    sharp(0.287, 0.087),
                    sharp(0.421, 0.087),
                    sharp(0.421, 0.170),
                    sharp(0.560, 0.170),
                    sharp(0.560, 0.265),
                    sharp(0.674, 0.265),
                    sharp(0.675, 0.344),
                    sharp(0.789, 0.344),
                    sharp(0.789, 0.439),
                    sharp(0.888, 0.439),
                ],
            ),
            Self::Bun => repeat_mirrored(
                2,
                &[
                    sharp(0.796, 0.500),
                    round(0.853, 0.518, 1.000),
                    round(0.992, 0.631, 1.000),
                    round(0.968, 1.000, 1.000),
                ],
            ),
            Self::Heart => repeat_mirrored(
                1,
                &[
                    round(0.500, 0.268, 0.016),
                    round(0.792, -0.066, 0.958),
                    round(1.064, 0.276, 1.000),
                    round(0.501, 0.946, 0.129),
                ],
            ),
        }
    }
}

const CENTER: Point = Point::new(0.5, 0.5);

#[derive(Clone, Copy)]
struct Vertex {
    position: Point,
    rounding: CornerRounding,
}

const fn smooth(x: f32, y: f32, radius: f32, smoothing: f32) -> Vertex {
    Vertex { position: Point::new(x, y), rounding: CornerRounding::new(radius, smoothing) }
}

const fn round(x: f32, y: f32, radius: f32) -> Vertex {
    smooth(x, y, radius, 0.0)
}

const fn sharp(x: f32, y: f32) -> Vertex {
    round(x, y, 0.0)
}

const fn radius(radius: f32) -> CornerRounding {
    CornerRounding::new(radius, 0.0)
}

fn star(points: usize, inner_radius: f32, rounding: f32) -> RoundedPolygon {
    RoundedPolygon::star(points, 1.0, inner_radius, Point::ZERO, radius(rounding))
}

fn rotate(polygon: &RoundedPolygon, degrees: f32) -> RoundedPolygon {
    let (sin, cos) = (f64::from(degrees) * (std::f64::consts::PI / 180.0)).sin_cos();
    let (sin, cos) = (sin as f32, cos as f32);
    polygon.transformed(|x, y| (cos * x - sin * y, sin * x + cos * y))
}

fn repeat(repetitions: usize, vertices: &[Vertex]) -> RoundedPolygon {
    polygon((0..repetitions).flat_map(|repetition| {
        let angle = to_radians(repetition as f32 * 360.0 / repetitions as f32);
        let (sin, cos) = (math::sin(angle), math::cos(angle));
        vertices.iter().map(move |vertex| {
            let offset = vertex.position - CENTER;
            let rotated =
                Point::new(offset.x * cos - offset.y * sin, offset.x * sin + offset.y * cos);
            Vertex { position: rotated + CENTER, ..*vertex }
        })
    }))
}

fn repeat_mirrored(repetitions: usize, vertices: &[Vertex]) -> RoundedPolygon {
    let sections = repetitions * 2;
    let section_angle = 360.0 / sections as f32;
    let angle_of = |vertex: &Vertex| {
        let offset = vertex.position - CENTER;
        math::atan2(offset.y, offset.x) * 180.0 / PI
    };
    let first_angle = angle_of(&vertices[0]);
    polygon((0..sections).flat_map(|section| {
        let start = section_angle * section as f32;
        let is_mirrored = section % 2 == 1;
        let count = vertices.len();
        (0..count)
            .map(move |i| if is_mirrored { count - 1 - i } else { i })
            .filter(move |&i| i > 0 || !is_mirrored)
            .map(move |i| {
                let vertex = &vertices[i];
                let angle = if is_mirrored {
                    section_angle - angle_of(vertex) + 2.0 * first_angle
                } else {
                    angle_of(vertex)
                };
                let distance = (vertex.position - CENTER).length();
                Vertex {
                    position: Point::on_circle(distance, to_radians(start + angle)) + CENTER,
                    ..*vertex
                }
            })
    }))
}

fn polygon(vertices: impl Iterator<Item = Vertex>) -> RoundedPolygon {
    let (positions, rounding): (Vec<_>, Vec<_>) =
        vertices.map(|vertex| (vertex.position, vertex.rounding)).unzip();
    RoundedPolygon::from_vertices(&positions, Some(CENTER), &rounding[..])
}

fn to_radians(degrees: f32) -> f32 {
    degrees / 360.0 * 2.0 * PI
}
