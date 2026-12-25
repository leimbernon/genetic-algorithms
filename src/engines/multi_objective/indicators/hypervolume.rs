use super::{validate_dimension, validate_dimension_consistency, validate_non_empty};
use crate::error::GaError;
use std::cmp::Ordering;

/// Computes the exact Hypervolume indicator (Lebesgue measure) for 2 or more
/// objectives.
///
/// The hypervolume is the volume of the union of the boxes formed by each point
/// and the reference point, bounded by \[p_i, ref\[i\]\] in every objective `i`.
/// A larger hypervolume indicates better convergence and spread (for minimization).
/// The value is exact: it is never sampled or approximated, and the number of
/// objectives has no upper limit.
///
/// # Algorithm
///
/// The volume is computed by slicing along the last objective. The points are
/// sorted by that objective; each slab between two consecutive values (the last
/// one ends at the reference point) contributes its depth times the volume, in
/// one dimension less, of the points at or below the slab. The recursion ends at
/// 2 objectives, where a sweep over the first objective keeps the running
/// minimum of the second.
///
/// # Cost
///
/// O(n^(d-1) log n) for `n` points and `d` objectives: every further objective
/// multiplies the time by about the number of points. With many objectives or
/// many points the call can take a long time without any error. Indicator-based
/// engines such as SMS-EMOA call it once per point of the worst front in every
/// generation, so for more than 4 or 5 objectives prefer NSGA-III or MOEA/D.
///
/// # Errors
///
/// Returns `GaError::InvalidIndicatorConfiguration` if:
/// - `points` is empty
/// - Points have fewer than 2 objectives, or do not all have the same number
/// - `reference_point` has a different number of objectives than the points
/// - Any point is not strictly dominated by the reference point
///   (i.e., for each dimension i: point\[i\] < reference_point\[i\]); a NaN never is
///
/// # Panics
///
/// Does not panic on valid input.
pub fn hypervolume(points: &[Vec<f64>], reference_point: &[f64]) -> Result<f64, GaError> {
    validate_non_empty("points", points)?;
    let dim = validate_dimension_consistency(points)?;

    if dim < 2 {
        return Err(GaError::InvalidIndicatorConfiguration(
            "Hypervolume requires at least 2 objectives".to_string(),
        ));
    }

    validate_dimension("reference_point", reference_point, dim)?;

    for (i, point) in points.iter().enumerate() {
        if point
            .iter()
            .zip(reference_point)
            .any(|(value, bound)| value.is_nan() || bound.is_nan() || value >= bound)
        {
            return Err(GaError::InvalidIndicatorConfiguration(format!(
                "Point {} {:?} must be strictly dominated by reference point {:?}",
                i, point, reference_point
            )));
        }
    }

    let borrowed: Vec<&[f64]> = points.iter().map(Vec::as_slice).collect();
    Ok(hypervolume_nd(&borrowed, reference_point))
}

/// Ordering used to sort by one objective; NaN sorts after every number.
fn compare_objective(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b)
        .unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
}

/// Exact volume for `reference_point.len()` objectives, by slicing along the
/// last one. Only the first `reference_point.len()` values of each point are read.
fn hypervolume_nd(points: &[&[f64]], reference_point: &[f64]) -> f64 {
    let dim = reference_point.len();
    if dim == 2 {
        return hypervolume_2d(points, reference_point);
    }

    let last = dim - 1;
    let mut sorted: Vec<&[f64]> = points.to_vec();
    sorted.sort_by(|a, b| compare_objective(a[last], b[last]));

    let mut total = 0.0;
    for k in 0..sorted.len() {
        let z = sorted[k][last];
        let next = sorted
            .get(k + 1)
            .map_or(reference_point[last], |point| point[last]);
        let depth = next - z;
        if depth <= 0.0 {
            continue;
        }
        let slice: Vec<&[f64]> = sorted[..=k].iter().map(|point| &point[..last]).collect();
        total += depth * hypervolume_nd(&slice, &reference_point[..last]);
    }
    total
}

/// Area for 2 objectives: sort by the first and sweep, tracking the running
/// minimum of the second.
fn hypervolume_2d(points: &[&[f64]], reference_point: &[f64]) -> f64 {
    let mut dominated_points: Vec<(f64, f64)> =
        points.iter().map(|point| (point[0], point[1])).collect();

    dominated_points.sort_by(|a, b| compare_objective(a.0, b.0));

    let mut hv = 0.0;
    let mut best_f2 = reference_point[1];
    let mut x_cursor = 0.0;

    for &(f1, f2) in &dominated_points {
        let width = f1 - x_cursor;
        let height = reference_point[1] - best_f2;
        hv += width * height;
        best_f2 = best_f2.min(f2);
        x_cursor = f1;
    }

    let width = reference_point[0] - x_cursor;
    let height = reference_point[1] - best_f2;
    hv += width * height;

    hv
}
