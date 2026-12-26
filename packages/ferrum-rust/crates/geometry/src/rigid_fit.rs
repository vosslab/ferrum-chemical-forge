//! Orientation-preserving rigid registration for two-dimensional depictions.

use crate::{GeometryError, Point2};

/// A rotation about the origin followed by a translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidTransform2 {
    radians: f64,
    translation_x: f64,
    translation_y: f64,
}

impl RigidTransform2 {
    /// Applies this transform to a finite point.
    ///
    /// # Errors
    ///
    /// Returns an error when the result cannot be represented by finite coordinates.
    pub fn apply(self, point: Point2) -> Result<Point2, GeometryError> {
        let (sine, cosine) = self.radians.sin_cos();
        Point2::new(
            cosine.mul_add(point.x(), -sine * point.y()) + self.translation_x,
            sine.mul_add(point.x(), cosine * point.y()) + self.translation_y,
        )
    }

    /// Returns the rotation in radians.
    #[must_use]
    pub const fn radians(self) -> f64 {
        self.radians
    }
}

/// Fits an orientation-preserving rigid transform from `source` to `target`.
///
/// Both point slices use matching atom order. The fit has no scale or reflection,
/// so it preserves bond lengths and molecular handedness. A one-point component
/// is translated directly. Empty or mismatched inputs are rejected.
///
/// # Errors
///
/// Returns [`GeometryError::EmptyCoordinateSet`] for no points and
/// [`GeometryError::UnrepresentableGeometry`] for unequal or invalid input.
pub fn fit_rigid_transform(
    source: &[Point2],
    target: &[Point2],
) -> Result<RigidTransform2, GeometryError> {
    if source.is_empty() {
        return Err(GeometryError::EmptyCoordinateSet);
    }
    if source.len() != target.len() {
        return Err(GeometryError::UnrepresentableGeometry);
    }

    let count = source.len() as f64;
    let source_center = centroid(source, count)?;
    let target_center = centroid(target, count)?;
    let (cross, dot) = source
        .iter()
        .zip(target)
        .fold((0.0, 0.0), |(cross, dot), (start, end)| {
            let start_x = start.x() - source_center.x();
            let start_y = start.y() - source_center.y();
            let end_x = end.x() - target_center.x();
            let end_y = end.y() - target_center.y();
            (
                cross + start_x * end_y - start_y * end_x,
                dot + start_x * end_x + start_y * end_y,
            )
        });
    let radians = if source.len() == 1 || (cross == 0.0 && dot == 0.0) {
        0.0
    } else {
        cross.atan2(dot)
    };
    let (sine, cosine) = radians.sin_cos();
    let translation_x =
        target_center.x() - cosine.mul_add(source_center.x(), -sine * source_center.y());
    let translation_y =
        target_center.y() - sine.mul_add(source_center.x(), cosine * source_center.y());
    if ![radians, translation_x, translation_y]
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(GeometryError::UnrepresentableGeometry);
    }
    Ok(RigidTransform2 {
        radians,
        translation_x,
        translation_y,
    })
}

fn centroid(points: &[Point2], count: f64) -> Result<Point2, GeometryError> {
    Point2::new(
        points.iter().map(|point| point.x()).sum::<f64>() / count,
        points.iter().map(|point| point.y()).sum::<f64>() / count,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64) -> Point2 {
        Point2::new(x, y).expect("finite test point")
    }

    #[test]
    fn fit_preserves_orientation_and_translation() {
        let source = [point(0.0, 0.0), point(2.0, 0.0), point(0.0, 1.0)];
        let target = [point(10.0, 5.0), point(10.0, 7.0), point(9.0, 5.0)];
        let transform = fit_rigid_transform(&source, &target).expect("fit");
        for (start, expected) in source.into_iter().zip(target) {
            let actual = transform.apply(start).expect("apply");
            assert!(actual.distance_to(expected) < 1e-12);
        }
    }

    #[test]
    fn one_point_fit_translates_without_inventing_rotation() {
        let transform = fit_rigid_transform(&[point(2.0, 4.0)], &[point(-3.0, 9.0)]).expect("fit");
        assert_eq!(transform.radians(), 0.0);
        assert_eq!(transform.apply(point(2.0, 4.0)), Ok(point(-3.0, 9.0)));
    }

    #[test]
    fn fit_handles_the_deterministic_half_turn() {
        let source = [point(-2.0, 0.0), point(2.0, 0.0)];
        let target = [point(2.0, 0.0), point(-2.0, 0.0)];
        let transform = fit_rigid_transform(&source, &target).expect("fit");
        for (start, expected) in source.into_iter().zip(target) {
            assert!(transform.apply(start).expect("apply").distance_to(expected) < 1e-12);
        }
        assert!(transform.radians().abs() > 3.0);
    }
}
