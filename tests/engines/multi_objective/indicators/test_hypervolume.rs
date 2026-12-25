use genetic_algorithms::error::GaError;
use genetic_algorithms::multi_objective::indicators::hypervolume;

fn zdt1_reference_front(n: usize) -> Vec<Vec<f64>> {
    (0..n)
        .map(|i| {
            let f1 = i as f64 / (n - 1) as f64;
            let f2 = 1.0 - f1.sqrt();
            vec![f1, f2]
        })
        .collect()
}

#[test]
fn test_hypervolume_basic_single_point() {
    let points = vec![vec![0.5, 0.5]];
    let result = hypervolume(&points, &[1.0, 1.0]).unwrap();
    let expected = 0.25;
    assert!(
        (result - expected).abs() < 1e-10,
        "Expected {}, got {}",
        expected,
        result
    );
}

#[test]
fn test_hypervolume_two_point_front() {
    let points = vec![vec![0.2, 0.7], vec![0.6, 0.3]];
    let result = hypervolume(&points, &[1.0, 1.0]).unwrap();
    assert!(
        (result - 0.40).abs() < 1e-10,
        "Expected 0.40, got {}",
        result
    );
}

#[test]
fn test_hypervolume_zdt1() {
    let points = zdt1_reference_front(1000);
    // Reference point must strictly dominate all points; (0, 1.0) on ZDT1
    // front equals ref (1.0, 1.0) in f2, so use (1.1, 1.1) instead.
    let result = hypervolume(&points, &[1.1, 1.1]).unwrap();
    assert!(result > 0.6, "Expected HV > 0.6 for ZDT1, got {}", result);
}

#[test]
fn test_hypervolume_zdt1_with_reference_1_1_1_1() {
    let points = zdt1_reference_front(1000);
    let result = hypervolume(&points, &[1.1, 1.1]).unwrap();
    assert!(
        result > 0.66,
        "Expected HV > 0.66 with wider ref, got {}",
        result
    );
}

fn assert_close(result: f64, expected: f64) {
    assert!(
        (result - expected).abs() < 1e-10,
        "Expected {}, got {}",
        expected,
        result
    );
}

#[test]
fn test_hypervolume_3d() {
    let single = hypervolume(&[vec![0.5, 0.5, 0.5]], &[1.0, 1.0, 1.0]).unwrap();
    assert_close(single, 0.125);

    let reference = [4.0, 4.0, 4.0];
    let two = vec![vec![1.0, 2.0, 3.0], vec![2.0, 1.0, 3.0]];
    assert_close(hypervolume(&two, &reference).unwrap(), 8.0);

    let three = vec![
        vec![1.0, 2.0, 3.0],
        vec![2.0, 1.0, 3.0],
        vec![3.0, 3.0, 1.0],
    ];
    assert_close(hypervolume(&three, &reference).unwrap(), 10.0);
}

#[test]
fn test_hypervolume_3d_redundant_points_and_ties() {
    let reference = [4.0, 4.0, 4.0];
    let base = vec![
        vec![1.0, 2.0, 3.0],
        vec![2.0, 1.0, 3.0],
        vec![3.0, 3.0, 1.0],
    ];
    // Dominated point (2, 3, 3.5) and a repeated point (1, 2, 3) add nothing.
    let mut redundant = base.clone();
    redundant.push(vec![2.0, 3.0, 3.5]);
    redundant.push(vec![1.0, 2.0, 3.0]);
    assert_close(hypervolume(&redundant, &reference).unwrap(), 10.0);

    // The result does not depend on the order of the points.
    redundant.reverse();
    assert_close(hypervolume(&redundant, &reference).unwrap(), 10.0);
    let rotated: Vec<Vec<f64>> = redundant
        .iter()
        .cycle()
        .skip(2)
        .take(redundant.len())
        .cloned()
        .collect();
    assert_close(hypervolume(&rotated, &reference).unwrap(), 10.0);

    // (1, 2, 3) and (2, 1, 3) share the value 3 of the last objective.
    let ties = vec![vec![1.0, 2.0, 3.0], vec![2.0, 1.0, 3.0]];
    assert_close(hypervolume(&ties, &reference).unwrap(), 8.0);
}

#[test]
fn test_hypervolume_4d() {
    let points = vec![vec![1.0, 1.0, 2.0, 2.0], vec![2.0, 2.0, 1.0, 1.0]];
    assert_close(hypervolume(&points, &[3.0, 3.0, 3.0, 3.0]).unwrap(), 7.0);
}

#[test]
fn test_hypervolume_rejects_fewer_than_two_objectives() {
    let is_config_error =
        |r: Result<f64, GaError>| matches!(r, Err(GaError::InvalidIndicatorConfiguration(_)));
    // One objective.
    assert!(is_config_error(hypervolume(&[vec![1.0]], &[2.0])));
    // Points with 2 and 3 objectives mixed.
    assert!(is_config_error(hypervolume(
        &[vec![1.0, 1.0], vec![1.0, 1.0, 1.0]],
        &[2.0, 2.0, 2.0]
    )));
    // Reference point of another dimension.
    assert!(is_config_error(hypervolume(
        &[vec![1.0, 1.0, 1.0]],
        &[2.0, 2.0]
    )));
    // A 3-objective point that is not better than the reference in every objective.
    assert!(is_config_error(hypervolume(
        &[vec![1.0, 1.0, 2.0]],
        &[2.0, 2.0, 2.0]
    )));
}

#[test]
fn test_hypervolume_rejects_empty() {
    let points: Vec<Vec<f64>> = vec![];
    let result = hypervolume(&points, &[1.0, 1.0]);
    assert!(matches!(
        result,
        Err(GaError::InvalidIndicatorConfiguration(_))
    ));
}

#[test]
fn test_hypervolume_rejects_non_dominating_reference() {
    let points = vec![vec![0.5, 0.5]];
    let result = hypervolume(&points, &[0.5, 0.5]);
    assert!(matches!(
        result,
        Err(GaError::InvalidIndicatorConfiguration(_))
    ));
}

#[test]
fn test_hypervolume_dimension_mismatch() {
    let points = vec![vec![1.0], vec![2.0]];
    let result = hypervolume(&points, &[3.0, 3.0]);
    assert!(matches!(
        result,
        Err(GaError::InvalidIndicatorConfiguration(_))
    ));
}

#[test]
fn test_hypervolume_rejects_nan() {
    for (points, reference) in [
        (vec![vec![1.0, f64::NAN]], vec![2.0, 2.0]),
        (vec![vec![1.0, 1.0, f64::NAN]], vec![2.0, 2.0, 2.0]),
        (vec![vec![1.0, 1.0]], vec![2.0, f64::NAN]),
    ] {
        assert!(matches!(
            hypervolume(&points, &reference),
            Err(GaError::InvalidIndicatorConfiguration(_))
        ));
    }
}
