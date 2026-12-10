//! `RealGene` trait — continuous-value arithmetic for DE, Scatter Search, CMA-ES,
//! PSO and EDA engines.
//!
//! Differential Evolution, Scatter Search, CMA-ES, PSO and EDA all require treating gene
//! values as `f64` numbers so that mutation vectors and covariance updates can be
//! computed via subtraction and scaling. Any gene type that can expose a `f64`
//! value and create a new instance from a `f64` may implement this trait.
//!
//! # Blanket implementations
//!
//! [`crate::genotypes::Range<f64>`], [`crate::genotypes::MultiRangeGenotype<f64>`],
//! [`crate::genotypes::Range<f32>`] and [`crate::genotypes::MultiRangeGenotype<f32>`]
//! implement `RealGene` automatically, so existing range chromosomes work with
//! all real-valued engines out of the box.
//!
//! # f32 genes
//!
//! ## Exact widening
//!
//! `real_value()` is an exact widening: for any finite `f32` value `v`,
//! `v as f64` preserves the exact bit pattern.
//!
//! ## f32 `with_real_value` semantics (D-01, D-02, D-05, A1, A2)
//!
//! For `f32` genes, `with_real_value` works in three steps:
//!
//! 1. **Non-finite rejection (D-01)**: If the input `value` is NaN or ±inf, the
//!    previous gene value is returned **unchanged**. The value is never coerced
//!    to a bound. This differs from the `f64` impls, which do not clamp and
//!    allow NaN to pass through (D-02 asymmetry).
//!
//! 2. **f64 clamp**: A finite `value` is clamped to the gene's bounds **in f64**.
//!    - For `Range<f32>`: the clamp uses the **envelope** `(min lo, max hi)` across
//!      all declared range entries (A2). This means a value in a later range entry
//!      is preserved if it falls within the overall envelope.
//!    - For `MultiRangeGenotype<f32>`: the clamp uses `[lo, hi]`.
//!    - Inverted bounds (`lo > hi`) skip the clamp.
//!
//! 3. **Narrow with overflow guard**: The clamped f64 is narrowed with `as f32`
//!    (IEEE round-to-nearest). If the result is infinite (finite f64 beyond
//!    `f32::MAX`), the previous value is returned.
//!
//! ## `bounds()` returns first entry (D-05)
//!
//! For `Range<f32>` with multiple range entries, `bounds()` returns only the
//! first `(lo, hi)` entry widened to `f64`. This mirrors the `f64` behaviour.
//! PSO and EDA therefore clamp to range 0, while DE, CMA-ES and Scatter rely on
//! the envelope clamp inside `with_real_value`. This is the multi-entry difference.
//!
//! ## f64 asymmetry (A1 / D-02)
//!
//! The `f64` impls are deliberately unchanged: they neither clamp nor reject NaN.
//! This means `f64` DE, CMA-ES and Scatter can still leave the box — a documented
//! asymmetry. The `f32` path adds clamping and non-finite rejection; the `f64` path
//! does not.
//!
//! ## CMA-ES NaN mean guard (Pitfall 8)
//!
//! Because `f32` genes never become NaN (D-01), CMA-ES's internal NaN-mean guard
//! is never reached on the `f32` path. A NaN `sigma0` produces unchanged offspring.
//!
//! # Runnable f32 doctest
//!
//! ```rust
//! use genetic_algorithms::genotypes::Range;
//! use genetic_algorithms::traits::RealGene;
//!
//! let gene = Range::new(0, vec![(0.0f32, 1.0f32)], 0.25f32);
//! // Non-finite keeps previous value
//! assert_eq!(gene.with_real_value(f64::NAN).value.to_bits(), 0.25f32.to_bits());
//! assert_eq!(gene.with_real_value(f64::INFINITY).value.to_bits(), 0.25f32.to_bits());
//! assert_eq!(gene.with_real_value(f64::NEG_INFINITY).value.to_bits(), 0.25f32.to_bits());
//! // Finite out-of-range clamps
//! assert_eq!(gene.with_real_value(5.0).value, 1.0);
//! assert_eq!(gene.with_real_value(-5.0).value, 0.0);
//! // bounds() returns first entry
//! assert_eq!(gene.bounds(), Some((0.0, 1.0)));
//! ```
//!
//! # Precision floor
//!
//! When f32 genes are used with engines that maintain f64 internal state (CMA-ES,
//! PSO, DE, Scatter, EDA), the f32 quantisation creates a precision floor. The
//! per-gene relative error cannot go below roughly `ulp(x*) / 2` where `x*` is the
//! true optimum and `ulp` is the unit in the last place of the f32 representation.
//! This translates to a fitness floor of approximately `dim * (ulp(x*) / 2)^2`.
//!
//! Measured tolerances and floors (5-D shifted sphere, 3 seeds):
//!
//! | Engine | Gene error tolerance | Floor at 0.1 | Floor at 1000.1 |
//! |--------|---------------------|--------------|---------------|
//! | CMA-ES | 1e-4 | ~1e-17 | ~3e-9 |
//! | PSO    | 1e-4 | ~6e-17 | ~3e-9 |
//! | DE     | 1e-4 | ~1e-16 | ~3e-9 |
//! | Scatter| 1e-4 | ~1e-12 | ~1e-8 |
//! | EDA    | 1e-2 | ~5e-14 | ~7e-5 |
//!
//! Tests use `F32_TOL = 1e-4` relative gene error. An f64 shadow state is a
//! deferred follow-up (see CONTEXT.md deferred ideas).
//!
//! # Limitations
//!
//! - Non-finite or inverted bounds are not validated; inverted bounds skip the
//!   clamp (RESEARCH Open Q3).
//! - `Mutation::Value` on bounds `(f32::MIN, f32::MAX)`, and `Value`/`Uniform`
//!   on infinite bounds, panic in rand's range sampling, as they do for `f64` (A6).

use crate::genotypes::{MultiRangeGenotype, Range};
use crate::traits::GeneT;

/// Extension of [`GeneT`] that enables real-valued arithmetic.
///
/// Any gene type that can expose a `f64` value and create a new instance from a
/// `f64` may implement this trait. Used by [`DeEngine`](crate::de::DeEngine),
/// [`ScatterEngine`](crate::scatter::ScatterEngine),
/// [`CmaEngine`](crate::cma::CmaEngine),
/// [`PsoEngine`](crate::pso::PsoEngine), and
/// [`EdaRealEngine`](crate::eda::EdaRealEngine).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::genotypes::Range;
/// use genetic_algorithms::traits::{GeneT, RealGene};
///
/// let mut gene: Range<f64> = Default::default();
/// gene.set_value(3.14);
/// assert!((gene.real_value() - 3.14).abs() < 1e-10);
/// let shifted = gene.with_real_value(2.71);
/// assert!((shifted.real_value() - 2.71).abs() < 1e-10);
/// ```
pub trait RealGene: GeneT {
    /// Returns the gene's continuous value as `f64`.
    fn real_value(&self) -> f64;

    /// Returns a new gene with the same metadata but a different value.
    fn with_real_value(&self, value: f64) -> Self;

    /// Returns the `(lo, hi)` bounds for this gene if available.
    ///
    /// Used by the PSO engine for velocity initialization and boundary enforcement.
    /// The default implementation returns `None`; gene types backed by an explicit
    /// range table should override this method to expose those bounds.
    fn bounds(&self) -> Option<(f64, f64)> {
        None
    }
}

/// `Range<f64>` genes work with real-valued engines out of the box.
impl RealGene for Range<f64> {
    #[inline]
    fn real_value(&self) -> f64 {
        self.value
    }

    #[inline]
    fn with_real_value(&self, value: f64) -> Self {
        let mut g = self.clone();
        g.value = value;
        g
    }

    /// Returns the first `(lo, hi)` range entry for this gene.
    ///
    /// For genes constructed with multiple range entries, only the first entry is used.
    /// The caller is responsible for constructing such genes with a representative
    /// range in position 0.
    #[inline]
    fn bounds(&self) -> Option<(f64, f64)> {
        self.ranges.first().copied()
    }
}

/// `MultiRangeGenotype<f64>` genes work with real-valued engines out of the box.
impl RealGene for MultiRangeGenotype<f64> {
    #[inline]
    fn real_value(&self) -> f64 {
        self.value
    }

    #[inline]
    fn with_real_value(&self, value: f64) -> Self {
        let mut g = self.clone();
        g.value = value;
        g
    }

    #[inline]
    fn bounds(&self) -> Option<(f64, f64)> {
        Some((self.lo, self.hi))
    }
}

/// Narrows an `f64` engine value to `f32`, enforcing finiteness and bounds.
///
/// Order of operations (the order matters):
/// 1. A non-finite `value` (NaN or ±inf) is rejected and `previous` is returned. The
///    value is never coerced to a bound, because `f64::max` / `f64::min` silently
///    discard NaN and would otherwise fabricate an in-range value.
/// 2. A finite `value` is clamped to `bounds` **in f64** when `bounds` is
///    `Some((lo, hi))` with `lo <= hi`. `f64::clamp` is deliberately avoided: it panics
///    on NaN or inverted bounds. Inverted bounds skip the clamp instead.
/// 3. The clamped value is narrowed with `as f32` (IEEE round-to-nearest). A finite
///    `f64` beyond `f32::MAX` narrows to infinity, in which case `previous` is
///    returned.
///
/// Draws no random numbers and does not allocate.
#[inline]
pub(crate) fn narrow_f32(value: f64, bounds: Option<(f64, f64)>, previous: f32) -> f32 {
    if !value.is_finite() {
        return previous;
    }
    let v = match bounds {
        Some((lo, hi)) if lo <= hi => value.max(lo).min(hi),
        _ => value,
    };
    let n = v as f32;
    if n.is_finite() {
        n
    } else {
        previous
    }
}

/// Emits the `RealGene` impls for `Range<$t>` and `MultiRangeGenotype<$t>` for a gene
/// type that is narrowed from `f64` through [`narrow_f32`]. Keeps the two impls in
/// lockstep.
macro_rules! impl_real_gene_narrowed {
    ($t:ty) => {
        /// Values are clamped in `f64`, then narrowed; a non-finite or overflowing
        /// result keeps the previous value.
        impl RealGene for Range<$t> {
            #[inline]
            fn real_value(&self) -> f64 {
                self.value as f64
            }

            #[inline]
            fn with_real_value(&self, value: f64) -> Self {
                let mut g = self.clone();
                let envelope = if self.ranges.is_empty() {
                    None
                } else {
                    let lo = self
                        .ranges
                        .iter()
                        .map(|r| r.0 as f64)
                        .fold(f64::INFINITY, f64::min);
                    let hi = self
                        .ranges
                        .iter()
                        .map(|r| r.1 as f64)
                        .fold(f64::NEG_INFINITY, f64::max);
                    Some((lo, hi))
                };
                g.value = narrow_f32(value, envelope, self.value);
                g
            }

            /// Returns the first `(lo, hi)` range entry widened to `f64`, mirroring the
            /// `f64` impl (no envelope across multiple entries).
            #[inline]
            fn bounds(&self) -> Option<(f64, f64)> {
                self.ranges.first().map(|&(lo, hi)| (lo as f64, hi as f64))
            }
        }

        /// Values are clamped in `f64`, then narrowed; a non-finite or overflowing
        /// result keeps the previous value.
        impl RealGene for MultiRangeGenotype<$t> {
            #[inline]
            fn real_value(&self) -> f64 {
                self.value as f64
            }

            #[inline]
            fn with_real_value(&self, value: f64) -> Self {
                let mut g = self.clone();
                g.value = narrow_f32(value, Some((self.lo as f64, self.hi as f64)), self.value);
                g
            }

            #[inline]
            fn bounds(&self) -> Option<(f64, f64)> {
                Some((self.lo as f64, self.hi as f64))
            }
        }
    };
}

impl_real_gene_narrowed!(f32);
