//! Place generated atom centers on a paper page without changing bond lengths.

use ferrum_geometry::{
    GeometryError, POINTS_PER_MILLIMETRE, Point2, drawing_standard::BOND_LENGTH_PT,
};

use crate::{
    PaperDimensionsMmV1, PaperLayoutProjectionV1, PaperOrientationV1, PaperPageV1,
    PaperPropertiesPatchV1, PaperPropertyChangeV1,
};

/// Room for ordinary labels and strokes beyond a fresh drawing's atom centers.
const COMPOSITION_PAGE_MARGIN_PT: f64 = BOND_LENGTH_PT * 2.0;
pub(crate) const GENERATED_PAGE_MARGIN_PT: f64 = BOND_LENGTH_PT / 2.0;

/// Optional enlargement of the source paper in its existing orientation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageGrowthV1 {
    dimensions: PaperDimensionsMmV1,
    orientation: PaperOrientationV1,
}

impl PageGrowthV1 {
    fn for_extents(
        paper: &PaperLayoutProjectionV1,
        right: f64,
        bottom: f64,
    ) -> Result<Option<Self>, GeometryError> {
        let page = paper.page();
        if right <= page.scene_right() && bottom <= page.scene_bottom() {
            return Ok(None);
        }
        let width = if right > page.scene_right() {
            right / POINTS_PER_MILLIMETRE
        } else {
            page.width_mm()
        };
        let height = if bottom > page.scene_bottom() {
            bottom / POINTS_PER_MILLIMETRE
        } else {
            page.height_mm()
        };
        let orientation = paper
            .effective_paper_attributes()
            .orientation()
            .and_then(PaperOrientationV1::parse)
            .unwrap_or(PaperOrientationV1::Portrait);
        let (width, height) = match orientation {
            PaperOrientationV1::Portrait => (width, height),
            PaperOrientationV1::Landscape => (height, width),
        };
        let dimensions = PaperDimensionsMmV1::try_new(width, height)
            .map_err(|_| GeometryError::UnrepresentableGeometry)?;
        Ok(Some(Self {
            dimensions,
            orientation,
        }))
    }

    /// Keep the largest required dimensions among updates from the same snapshot.
    pub(crate) fn including(self, other: Self) -> Self {
        debug_assert_eq!(self.orientation, other.orientation);
        let dimensions = PaperDimensionsMmV1::try_new(
            self.dimensions.width().max(other.dimensions.width()),
            self.dimensions.height().max(other.dimensions.height()),
        )
        .expect("the maxima of validated paper dimensions are valid");
        Self { dimensions, ..self }
    }

    pub(crate) fn patch(self) -> PaperPropertiesPatchV1 {
        PaperPropertiesPatchV1::new(vec![
            PaperPropertyChangeV1::Type("custom".to_owned()),
            PaperPropertyChangeV1::Orientation(self.orientation),
            PaperPropertyChangeV1::Dimensions(self.dimensions),
        ])
        .expect("custom page growth supplies its validated dimensions and orientation")
    }
}

/// Translation and optional turn for a fresh drawing, centered on the final page.
pub(crate) fn center_on_page(
    points: impl IntoIterator<Item = (f64, f64)>,
    paper: &PaperLayoutProjectionV1,
    allow_quarter_turn: bool,
) -> Result<(bool, Point2, Option<PageGrowthV1>), GeometryError> {
    let page = paper.page();
    let bounds = Bounds::of(points)?;
    let margin = COMPOSITION_PAGE_MARGIN_PT;
    let quarter_turn = allow_quarter_turn && bounds.turn_reduces_overflow(page, margin);
    let bounds = if quarter_turn {
        bounds.turned()
    } else {
        bounds
    };
    let right = page
        .scene_right()
        .max(page.scene_left() + bounds.width() + 2.0 * margin);
    let bottom = page
        .scene_bottom()
        .max(page.scene_top() + bounds.height() + 2.0 * margin);
    let growth = PageGrowthV1::for_extents(paper, right, bottom)?;
    let translation = Point2::new(
        page.scene_left().midpoint(right) - bounds.left.midpoint(bounds.right),
        page.scene_top().midpoint(bottom) - bounds.top.midpoint(bounds.bottom),
    )?;
    Ok((quarter_turn, translation, growth))
}

/// Retain the chosen centroid and correct each clipped axis at the placed scale.
pub(crate) fn keep_placement_on_page(
    mut points: Vec<Point2>,
    anchor: Point2,
    paper: &PaperLayoutProjectionV1,
) -> Result<(Vec<Point2>, Option<PageGrowthV1>), GeometryError> {
    let page = paper.page();
    let margin = GENERATED_PAGE_MARGIN_PT;
    let mut bounds = Bounds::of(points.iter().map(|point| (point.x(), point.y())))?;
    if bounds.turn_reduces_overflow(page, margin) {
        for point in &mut points {
            *point = Point2::new(
                anchor.x() - (point.y() - anchor.y()),
                anchor.y() + (point.x() - anchor.x()),
            )?;
        }
        bounds = Bounds::of(points.iter().map(|point| (point.x(), point.y())))?;
    }
    let dx = clipped_axis_shift(
        page.scene_left() + margin - bounds.left,
        page.scene_right() - margin - bounds.right,
    );
    let dy = clipped_axis_shift(
        page.scene_top() + margin - bounds.top,
        page.scene_bottom() - margin - bounds.bottom,
    );
    for point in &mut points {
        *point = Point2::new(point.x() + dx, point.y() + dy)?;
    }
    let growth = PageGrowthV1::for_extents(
        paper,
        bounds.right + dx + margin,
        bounds.bottom + dy + margin,
    )?;
    Ok((points, growth))
}

fn clipped_axis_shift(minimum: f64, maximum: f64) -> f64 {
    if minimum <= maximum {
        0.0_f64.clamp(minimum, maximum)
    } else {
        // An oversized drawing can keep its anchor wherever its leading edge fits.
        minimum.max(0.0)
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl Bounds {
    fn of(points: impl IntoIterator<Item = (f64, f64)>) -> Result<Self, GeometryError> {
        let mut points = points.into_iter();
        let (x, y) = points.next().ok_or(GeometryError::EmptyCoordinateSet)?;
        let bounds = points.fold(
            Self {
                left: x,
                right: x,
                top: y,
                bottom: y,
            },
            |bounds, (x, y)| Self {
                left: bounds.left.min(x),
                right: bounds.right.max(x),
                top: bounds.top.min(y),
                bottom: bounds.bottom.max(y),
            },
        );
        if !bounds.width().is_finite() || !bounds.height().is_finite() {
            return Err(GeometryError::UnrepresentableGeometry);
        }
        Ok(bounds)
    }

    fn turned(self) -> Self {
        Self {
            left: -self.bottom,
            right: -self.top,
            top: self.left,
            bottom: self.right,
        }
    }

    fn width(self) -> f64 {
        self.right - self.left
    }

    fn height(self) -> f64 {
        self.bottom - self.top
    }

    fn turn_reduces_overflow(self, page: PaperPageV1, margin: f64) -> bool {
        let page_width = page.scene_right() - page.scene_left();
        let page_height = page.scene_bottom() - page.scene_top();
        let overflow = |width, height| {
            f64::max(
                (width + 2.0 * margin) / page_width,
                (height + 2.0 * margin) / page_height,
            )
            .max(1.0)
        };
        overflow(self.height(), self.width()) < overflow(self.width(), self.height())
    }
}
