//! Paints that can be used for filling and stroking text or paths.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use pdf_writer::types::{LineCapStyle, LineJoinStyle};

use crate::color::SpecialColor;
use crate::geom::Transform;
use crate::graphics::color::{cmyk, luma, rgb, Color};
use crate::num::NormalizedF32;
use crate::stream::Stream;

/// A linear gradient.
#[derive(Debug, Clone, PartialEq)]
pub struct LinearGradient {
    /// The x coordinate of the first point.
    pub x1: f32,
    /// The y coordinate of the first point.
    pub y1: f32,
    /// The x coordinate of the second point.
    pub x2: f32,
    /// The y coordinate of the second point.
    pub y2: f32,
    /// A transform that should be applied to the linear gradient.
    pub transform: Transform,
    /// The spread method of the linear gradient.
    pub spread_method: SpreadMethod,
    /// The color stops of the linear gradient.
    ///
    /// Note that all stops need to be in the same color space.
    pub stops: Vec<Stop>,
    /// Whether the gradient should be anti-aliased.
    pub anti_alias: bool,
}

impl Eq for LinearGradient {}

impl Hash for LinearGradient {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.x1.to_bits().hash(state);
        self.y1.to_bits().hash(state);
        self.x2.to_bits().hash(state);
        self.y2.to_bits().hash(state);
        self.transform.hash(state);
        self.spread_method.hash(state);
        self.stops.hash(state);
        self.anti_alias.hash(state);
    }
}

/// A radial gradient.
#[derive(Debug, Clone, PartialEq)]
pub struct RadialGradient {
    /// The x coordinate of the start circle.
    pub fx: f32,
    /// The y coordinate of the start circle.
    pub fy: f32,
    /// The radius of the start circle.
    pub fr: f32,
    /// The x coordinate of the end circle.
    pub cx: f32,
    /// The y coordinate of the end circle.
    pub cy: f32,
    /// The radius of the end circle.
    pub cr: f32,
    /// A transform that should be applied to the radial gradient.
    pub transform: Transform,
    /// The spread method of the radial gradient.
    ///
    /// _Note_: The spread methods `Repeat`/`Reflect` are currently not supported
    /// for radial gradients, and will fall back to `Pad`.
    pub spread_method: SpreadMethod,
    /// The color stops of the radial gradient.
    ///
    /// Note that all stops need to be in the same color space.
    pub stops: Vec<Stop>,
    /// Whether the gradient should be anti-aliased.
    pub anti_alias: bool,
}

impl Eq for RadialGradient {}

impl Hash for RadialGradient {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fx.to_bits().hash(state);
        self.fy.to_bits().hash(state);
        self.fr.to_bits().hash(state);
        self.cx.to_bits().hash(state);
        self.cy.to_bits().hash(state);
        self.cr.to_bits().hash(state);
        self.transform.hash(state);
        self.spread_method.hash(state);
        self.stops.hash(state);
        self.anti_alias.hash(state);
    }
}

/// A sweep gradient.
///
/// Angles start from the right and go counter-clockwise with increasing values.
#[derive(Debug, Clone, PartialEq)]
pub struct SweepGradient {
    /// The x coordinate of the center.
    pub cx: f32,
    /// The y coordinate of the center.
    pub cy: f32,
    /// The start angle.
    pub start_angle: f32,
    /// The end angle.
    pub end_angle: f32,
    /// A transform that should be applied to the sweep gradient.
    pub transform: Transform,
    /// The spread method of the sweep gradient.
    pub spread_method: SpreadMethod,
    /// The color stops of the sweep gradient.
    ///
    /// Note that all stops need to be in the same color space.
    pub stops: Vec<Stop>,
    /// Whether the gradient should be anti-aliased.
    pub anti_alias: bool,
}

impl Eq for SweepGradient {}

impl Hash for SweepGradient {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.cx.to_bits().hash(state);
        self.cy.to_bits().hash(state);
        self.start_angle.to_bits().hash(state);
        self.end_angle.to_bits().hash(state);
        self.transform.hash(state);
        self.spread_method.hash(state);
        self.stops.hash(state);
        self.anti_alias.hash(state);
    }
}

/// A pattern.
///
/// IMPORTANT: Note that you must only use a mask in the document that you created it with!
/// If you use it in a different document, you will end up with an invalid PDF file.
#[derive(Debug, PartialEq, Clone)]
pub struct Pattern {
    /// The stream of the pattern.
    pub stream: Stream,
    /// A transform that should be applied to the pattern.
    pub transform: Transform,
    /// The width of the pattern.
    pub width: f32,
    /// The height of the pattern.
    pub height: f32,
}

impl Eq for Pattern {}

impl Hash for Pattern {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.stream.hash(state);
        self.transform.hash(state);
        self.width.to_bits().hash(state);
        self.height.to_bits().hash(state);
    }
}

/// A tiling pattern whose cell is placed by the caller.
///
/// The cell of a [`Pattern`] always is `[0 0 width height]`, and its
/// transform is combined with the transforms of the surface it is used
/// on. Here the bounding box, the steps and the matrix are written to the
/// file exactly as they are given, for callers that need full control over
/// the numbers of the pattern dictionary. The opacity of the fill or the
/// stroke is set on the path, not in the cell.
///
/// IMPORTANT: Note that you must only use a pattern in the document that you created it with!
/// If you use it in a different document, you will end up with an invalid PDF file.
#[derive(Debug, PartialEq, Clone)]
pub struct PlacedPattern {
    /// The stream of the pattern.
    pub stream: Stream,
    /// The matrix of the pattern, from pattern space to the default
    /// coordinate space of the content stream the pattern is used in.
    ///
    /// It is written as is: no transform of the surface is applied to it,
    /// including the one that makes the y axis of a page point downwards.
    pub matrix: Transform,
    /// The bounding box of the cell in pattern space: `[x0, y0, x1, y1]`.
    pub bbox: [f32; 4],
    /// The horizontal distance between two cells, in pattern space.
    pub x_step: f32,
    /// The vertical distance between two cells, in pattern space.
    pub y_step: f32,
}

impl Eq for PlacedPattern {}

impl Hash for PlacedPattern {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.stream.hash(state);
        self.matrix.hash(state);
        for el in &self.bbox {
            el.to_bits().hash(state);
        }
        self.x_step.to_bits().hash(state);
        self.y_step.to_bits().hash(state);
    }
}

/// A color stop of an [`AxialShading`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadingStop {
    /// The offset of the stop along the axis, between 0 and 1.
    pub offset: f32,
    /// The red, green and blue components of the stop in sRGB, each
    /// between 0 and 1. They are written as they are given, so a caller
    /// that wants four decimals in the file passes numbers that are
    /// rounded to four decimals.
    pub color: [f32; 3],
}

impl Eq for ShadingStop {}

impl Hash for ShadingStop {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.offset.to_bits().hash(state);
        for el in &self.color {
            el.to_bits().hash(state);
        }
    }
}

/// An axial shading in sRGB whose numbers are written as they are given.
///
/// A [`LinearGradient`] holds its colors in 8 bits, pads its stops to the
/// offsets 0 and 1 and combines its transform with the transforms of the
/// surface. Here the coordinates of the axis, the matrix of the pattern,
/// and the offsets and color components of the stops are written to the
/// file exactly as they are given. The shading is extended on both sides
/// of the axis.
///
/// Two stops are written as one exponential function, more as a stitching
/// function with one exponential function between each two neighbors. The
/// offsets must not decrease, the first one must be 0 and the last one 1.
/// A single stop is a solid color, and no stop is black.
#[derive(Debug, Clone, PartialEq)]
pub struct AxialShading {
    /// The coordinates of the axis in pattern space: `[x0, y0, x1, y1]`.
    pub coords: [f32; 4],
    /// The matrix of the pattern, from pattern space to the default
    /// coordinate space of the content stream the shading is used in.
    ///
    /// It is written as is: no transform of the surface is applied to it,
    /// including the one that makes the y axis of a page point downwards.
    pub matrix: Transform,
    /// The color stops of the shading.
    pub stops: Vec<ShadingStop>,
}

impl Eq for AxialShading {}

impl Hash for AxialShading {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for el in &self.coords {
            el.to_bits().hash(state);
        }
        self.matrix.hash(state);
        self.stops.hash(state);
    }
}

/// A radial shading in sRGB whose numbers are written as they are given,
/// as those of an [`AxialShading`] are. The shading is extended inside its
/// first circle and outside its second one.
#[derive(Debug, Clone, PartialEq)]
pub struct RadialShading {
    /// The two circles in pattern space: `[x0, y0, r0, x1, y1, r1]`.
    pub coords: [f32; 6],
    /// The matrix of the pattern, as that of an [`AxialShading`].
    pub matrix: Transform,
    /// The color stops of the shading, as those of an [`AxialShading`].
    pub stops: Vec<ShadingStop>,
}

impl Eq for RadialShading {}

impl Hash for RadialShading {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for el in &self.coords {
            el.to_bits().hash(state);
        }
        self.matrix.hash(state);
        self.stops.hash(state);
    }
}

/// A shading in sRGB whose color at each point is given by a PostScript
/// calculator function (a function of type 4), written as it is given.
///
/// PDF/A-2 and later forbid PostScript XObjects, not such a function: no
/// validation error is registered for it.
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionShading {
    /// The domain of the shading and of the function:
    /// `[x0, x1, y0, y1]`.
    pub domain: [f32; 4],
    /// The matrix of the pattern, as that of an [`AxialShading`].
    pub matrix: Transform,
    /// The code of the function, with its braces. It takes `x y` and
    /// leaves the red, green and blue components.
    pub code: Vec<u8>,
}

impl Eq for FunctionShading {}

impl Hash for FunctionShading {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for el in &self.domain {
            el.to_bits().hash(state);
        }
        self.matrix.hash(state);
        self.code.hash(state);
    }
}

/// A shading that is written with the numbers of the caller.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum GivenShading {
    Axial(AxialShading),
    Radial(RadialShading),
    Function(FunctionShading),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum InnerPaint {
    Color(Color),
    LinearGradient(LinearGradient),
    RadialGradient(RadialGradient),
    SweepGradient(SweepGradient),
    Pattern(Arc<Pattern>),
    PlacedPattern(Arc<PlacedPattern>),
    GivenShading(Arc<GivenShading>),
}

/// A paint.
///
/// You cannot construct this type directly, but instead can convert
/// into it by calling `into` on the various types of paint, such as linear
/// gradients and patterns.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
pub struct Paint(pub(crate) InnerPaint);

impl Paint {
    pub(crate) fn as_rgb(&self) -> Option<rgb::Color> {
        match &self.0 {
            InnerPaint::Color(c) => match c {
                Color::Regular(c) => c.as_rgb(),
                Color::Special(SpecialColor::Separation(c)) => c.space.fallback.as_rgb(),
            },
            _ => None,
        }
    }
}

impl From<rgb::Color> for Paint {
    fn from(value: rgb::Color) -> Self {
        Paint(InnerPaint::Color(value.into()))
    }
}

impl From<luma::Color> for Paint {
    fn from(value: luma::Color) -> Self {
        Paint(InnerPaint::Color(value.into()))
    }
}

impl From<cmyk::Color> for Paint {
    fn from(value: cmyk::Color) -> Self {
        Paint(InnerPaint::Color(value.into()))
    }
}

impl From<Color> for Paint {
    fn from(value: Color) -> Self {
        Paint(InnerPaint::Color(value))
    }
}

impl From<LinearGradient> for Paint {
    fn from(value: LinearGradient) -> Self {
        Paint(InnerPaint::LinearGradient(value))
    }
}

impl From<RadialGradient> for Paint {
    fn from(value: RadialGradient) -> Self {
        Paint(InnerPaint::RadialGradient(value))
    }
}

impl From<SweepGradient> for Paint {
    fn from(value: SweepGradient) -> Self {
        Paint(InnerPaint::SweepGradient(value))
    }
}

impl From<Pattern> for Paint {
    fn from(value: Pattern) -> Self {
        Paint(InnerPaint::Pattern(Arc::new(value)))
    }
}

impl From<PlacedPattern> for Paint {
    fn from(value: PlacedPattern) -> Self {
        Paint(InnerPaint::PlacedPattern(Arc::new(value)))
    }
}

impl From<AxialShading> for Paint {
    fn from(value: AxialShading) -> Self {
        Paint(InnerPaint::GivenShading(Arc::new(GivenShading::Axial(
            value,
        ))))
    }
}

impl From<RadialShading> for Paint {
    fn from(value: RadialShading) -> Self {
        Paint(InnerPaint::GivenShading(Arc::new(GivenShading::Radial(
            value,
        ))))
    }
}

impl From<FunctionShading> for Paint {
    fn from(value: FunctionShading) -> Self {
        Paint(InnerPaint::GivenShading(Arc::new(GivenShading::Function(
            value,
        ))))
    }
}

/// A spread method.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default)]
pub enum SpreadMethod {
    /// The pad spread method.
    #[default]
    Pad,
    /// The reflect spread method.
    Reflect,
    /// The repeat spread method.
    Repeat,
}

/// A color stop in a gradient.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
#[allow(private_bounds)]
pub struct Stop {
    /// The normalized offset of the stop.
    pub offset: NormalizedF32,
    /// The color of the stop.
    pub color: Color,
    /// The opacity of the stop.
    pub opacity: NormalizedF32,
}

/// A line cap.
#[derive(Eq, PartialEq, Debug, Clone, Copy, Default, Hash)]
pub enum LineCap {
    /// The butt line cap.
    #[default]
    Butt,
    /// The round line cap.
    Round,
    /// The square line cap.
    Square,
}

impl LineCap {
    pub(crate) fn to_pdf_line_cap(self) -> LineCapStyle {
        match self {
            LineCap::Butt => LineCapStyle::ButtCap,
            LineCap::Round => LineCapStyle::RoundCap,
            LineCap::Square => LineCapStyle::ProjectingSquareCap,
        }
    }
}

/// A line join.
#[derive(PartialEq, Eq, Debug, Clone, Copy, Default, Hash)]
pub enum LineJoin {
    /// The miter line join.
    #[default]
    Miter,
    /// The round line join.
    Round,
    /// The bevel line join.
    Bevel,
}

impl LineJoin {
    pub(crate) fn to_pdf_line_join(self) -> LineJoinStyle {
        match self {
            LineJoin::Miter => LineJoinStyle::MiterJoin,
            LineJoin::Round => LineJoinStyle::RoundJoin,
            LineJoin::Bevel => LineJoinStyle::BevelJoin,
        }
    }
}

/// A stroke dash.
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeDash {
    /// The dash array.
    pub array: Vec<f32>,
    /// The offset of the dash.
    pub offset: f32,
}

impl Eq for StrokeDash {}

impl Hash for StrokeDash {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for el in &self.array {
            el.to_bits().hash(state);
        }

        self.offset.to_bits().hash(state);
    }
}

/// A stroke.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// The paint of the stroke.
    pub paint: Paint,
    /// The width of the stroke.
    pub width: f32,
    /// The miter limit of the stroke.
    pub miter_limit: f32,
    /// The line cap of the stroke.
    pub line_cap: LineCap,
    /// The line join of the stroke.
    pub line_join: LineJoin,
    /// The opacity of the stroke.
    pub opacity: NormalizedF32,
    /// The (optional) dash of the stroke.
    pub dash: Option<StrokeDash>,
}

impl Eq for Stroke {}

impl Hash for Stroke {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.paint.hash(state);
        self.width.to_bits().hash(state);
        self.miter_limit.to_bits().hash(state);
        self.line_cap.hash(state);
        self.line_join.hash(state);
        self.opacity.hash(state);
        self.dash.hash(state);
    }
}

impl Default for Stroke {
    fn default() -> Self {
        Stroke {
            paint: luma::Color::black().into(),
            width: 1.0,
            miter_limit: 10.0,
            line_cap: LineCap::default(),
            line_join: LineJoin::default(),
            opacity: NormalizedF32::ONE,
            dash: None,
        }
    }
}

impl Stroke {
    pub(crate) fn into_tiny_skia(self) -> tiny_skia_path::Stroke {
        let mut stroke = tiny_skia_path::Stroke {
            width: self.width,
            miter_limit: self.miter_limit,
            line_cap: match self.line_cap {
                LineCap::Butt => tiny_skia_path::LineCap::Butt,
                LineCap::Round => tiny_skia_path::LineCap::Round,
                LineCap::Square => tiny_skia_path::LineCap::Square,
            },
            line_join: match self.line_join {
                LineJoin::Miter => tiny_skia_path::LineJoin::Miter,
                LineJoin::Round => tiny_skia_path::LineJoin::Round,
                LineJoin::Bevel => tiny_skia_path::LineJoin::Bevel,
            },
            dash: None,
        };

        if let Some(stroke_dash) = self.dash {
            stroke.dash = tiny_skia_path::StrokeDash::new(stroke_dash.array, stroke_dash.offset);
        }

        stroke
    }
}

/// A fill rule.
#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash, Default)]
pub enum FillRule {
    /// The `non-zero` fill rule.
    #[default]
    NonZero,
    /// The `even-odd` fill rule.
    EvenOdd,
}

/// A fill.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fill {
    /// The paint of the fill.
    pub paint: Paint,
    /// The opacity of the fill.
    pub opacity: NormalizedF32,
    /// The fill rule that should be used when applying the fill.
    pub rule: FillRule,
}

impl Default for Fill {
    fn default() -> Self {
        Fill {
            paint: luma::Color::black().into(),
            opacity: NormalizedF32::ONE,
            rule: FillRule::default(),
        }
    }
}
