//! `RealGene` contract tests for `f32` genes (Phase 85, plan 01).
//!
//! Pins the f32 impls of `Range<f32>` and `MultiRangeGenotype<f32>`:
//! non-finite input keeps the previous value (D-01), finite values are clamped in f64 and
//! then narrowed, `bounds()` mirrors f64 (D-05), and the f64 impls are unchanged (D-02).
//!
//! Every test is independent: no RNG, no global state.

use genetic_algorithms::genotypes::{MultiRangeGenotype, Range as RangeGene};
use genetic_algorithms::traits::RealGene;

fn range_gene(lo: f32, hi: f32, value: f32) -> RangeGene<f32> {
    RangeGene::new(0, vec![(lo, hi)], value)
}

#[test]
fn real_gene_f32_non_finite_keeps_previous() {
    let g = range_gene(0.0, 1.0, 0.25);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let out = g.with_real_value(bad);
        assert_eq!(
            out.value.to_bits(),
            0.25f32.to_bits(),
            "Range<f32> must keep the previous value for {bad}"
        );
    }

    let m = MultiRangeGenotype::new(0, -2.0f32, 2.0f32, 0.5f32, 0.1);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let out = m.with_real_value(bad);
        assert_eq!(
            out.value.to_bits(),
            0.5f32.to_bits(),
            "MultiRangeGenotype<f32> must keep the previous value for {bad}"
        );
    }
}

#[test]
fn real_gene_f32_finite_out_of_range_clamps() {
    let g = range_gene(0.0, 1.0, 0.25);
    let hi = g.with_real_value(5.0);
    let lo = g.with_real_value(-5.0);
    assert_eq!(hi.value, 1.0);
    assert_eq!(lo.value, 0.0);
    // Clamped, not kept: the previous value was 0.25.
    assert_ne!(hi.value, 0.25);
    assert_ne!(lo.value, 0.25);

    let m = MultiRangeGenotype::new(0, -2.0f32, 2.0f32, 0.5f32, 0.1);
    assert_eq!(m.with_real_value(9.0).value, 2.0);
    assert_eq!(m.with_real_value(-9.0).value, -2.0);
}

#[test]
fn real_gene_f32_boundary_exact() {
    let g = range_gene(0.0, 1.0, 0.25);
    assert_eq!(g.with_real_value(1.0).value, 1.0);
    assert_eq!(g.with_real_value(0.0).value, 0.0);
    // One f64 epsilon above hi clamps to hi.
    assert_eq!(g.with_real_value(1.0 + f64::EPSILON).value, 1.0);
    // One f64 epsilon below hi narrows (round-to-nearest) to a value not above hi.
    assert!(g.with_real_value(1.0 - f64::EPSILON).value <= 1.0f32);

    // A positive value below the smallest f32 subnormal narrows to 0.0 inside the bounds.
    let tiny = range_gene(-0.0, 1e-30, 0.0);
    let out = tiny.with_real_value(1e-300).value;
    assert!(out.is_finite());
    assert!((-0.0..=1e-30).contains(&out));
    assert_eq!(out, 0.0);
}

#[test]
fn real_gene_f32_round_trip_exact() {
    for v in [0.1f32, -3.75f32, f32::from_bits(1), 0.0f32, 1.0f32] {
        let g = range_gene(-10.0, 10.0, v);
        assert_eq!(
            g.real_value(),
            v as f64,
            "real_value must be an exact widening"
        );
        let back = g.with_real_value(g.real_value());
        assert_eq!(
            back.value.to_bits(),
            g.value.to_bits(),
            "round trip must be bit-identical for {v:e}"
        );

        let m = MultiRangeGenotype::new(0, -10.0f32, 10.0f32, v, 0.1);
        assert_eq!(m.real_value(), v as f64);
        assert_eq!(
            m.with_real_value(m.real_value()).value.to_bits(),
            m.value.to_bits()
        );
    }
}

#[test]
fn real_gene_f32_overflow_keeps_previous() {
    let g = RangeGene::new(0, vec![], 0.5f32);
    assert_eq!(g.bounds(), None);
    // Finite in f64 but not representable in f32: keep the previous value.
    assert_eq!(g.with_real_value(1e39).value, 0.5);
    assert_eq!(g.with_real_value(f64::MAX).value, 0.5);
    assert_eq!(g.with_real_value(-1e39).value, 0.5);
    // Finite and representable: passed through.
    assert_eq!(g.with_real_value(3.0e38).value, 3.0e38f32);
    assert_eq!(g.with_real_value(2.5).value, 2.5);
    // Non-finite: previous value.
    assert_eq!(g.with_real_value(f64::NAN).value, 0.5);
}

#[test]
fn real_gene_f32_bounds_first_entry() {
    let g = RangeGene::new(0, vec![(0.0f32, 1.0f32), (5.0f32, 6.0f32)], 0.5f32);
    assert_eq!(g.bounds(), Some((0.0, 1.0)));

    let m = MultiRangeGenotype::new(0, -2.0f32, 2.0f32, 0.5f32, 0.1);
    assert_eq!(m.bounds(), Some((-2.0, 2.0)));
}

#[test]
fn real_gene_f32_multi_entry_envelope_clamp() {
    let g = RangeGene::new(0, vec![(0.0f32, 1.0f32), (5.0f32, 6.0f32)], 0.5f32);
    // A value that lives in the second entry is kept, not destroyed.
    assert_eq!(g.with_real_value(5.5).value, 5.5);
    // Beyond the envelope (min lo, max hi) it is clamped.
    assert_eq!(g.with_real_value(7.0).value, 6.0);
    assert_eq!(g.with_real_value(-1.0).value, 0.0);

    // Touching entries accept the shared edge and interior values unchanged.
    let t = RangeGene::new(0, vec![(0.0f32, 1.0f32), (1.0f32, 2.0f32)], 0.5f32);
    assert_eq!(t.with_real_value(1.0).value, 1.0);
    assert_eq!(t.with_real_value(1.5).value, 1.5);
}

#[test]
fn real_gene_f32_degenerate_and_inverted_bounds_no_panic() {
    let d = range_gene(1.5, 1.5, 1.5);
    assert_eq!(d.with_real_value(3.0).value, 1.5);
    assert_eq!(d.with_real_value(-3.0).value, 1.5);

    // Inverted bounds: the clamp is skipped (lo > hi), no panic.
    let inv = range_gene(1.0, 0.0, 0.5);
    assert_eq!(inv.with_real_value(0.5).value, 0.5);

    let minv = MultiRangeGenotype::new(0, 1.0f32, 0.0f32, 0.5f32, 0.1);
    assert_eq!(minv.with_real_value(0.25).value, 0.25);
}

#[test]
fn real_gene_f32_metadata_preserved() {
    let g = RangeGene::new(7, vec![(0.0f32, 1.0f32), (5.0f32, 6.0f32)], 0.5f32);
    let out = g.with_real_value(0.75);
    assert_eq!(out.id, 7);
    assert_eq!(*out.ranges, *g.ranges);
    assert_eq!(out.value, 0.75);

    let m = MultiRangeGenotype::new(3, -2.0f32, 2.0f32, 0.5f32, 0.37);
    let mo = m.with_real_value(1.25);
    assert_eq!(mo.id, 3);
    assert_eq!(mo.lo, -2.0);
    assert_eq!(mo.hi, 2.0);
    assert_eq!(mo.mutation_rate, 0.37);
    assert_eq!(mo.value, 1.25);
}

#[test]
fn real_gene_f32_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<RangeGene<f32>>();
    assert_send_sync::<MultiRangeGenotype<f32>>();
}

#[test]
fn real_gene_f64_api_unchanged_no_clamp() {
    fn takes_real_gene<G: RealGene>(g: &G) -> f64 {
        g.with_real_value(0.5).real_value()
    }

    let g64 = RangeGene::new(0, vec![(0.0f64, 1.0f64)], 0.25f64);
    let g32 = RangeGene::new(0, vec![(0.0f32, 1.0f32)], 0.25f32);
    assert_eq!(takes_real_gene(&g64), 0.5);
    assert_eq!(takes_real_gene(&g32), 0.5);

    // f64 impls are untouched: no clamping and no non-finite guard (D-02, F32-05).
    assert_eq!(g64.with_real_value(5.0).value, 5.0);
    assert!(g64.with_real_value(f64::NAN).value.is_nan());
}
