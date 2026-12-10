//! `RealGene` trait — continuous-value arithmetic for DE, Scatter, and CMA-ES engines.
//!
//! Differential Evolution, Scatter Search, and CMA-ES all require treating gene
//! values as `f64` numbers so that mutation vectors and covariance updates can be
//! computed via subtraction and scaling.  Any gene type that can expose a `f64`
//! value and create a new instance from a `f64` may implement this trait.
//!
//! # Blanket implementations
//!
//! [`crate::genotypes::Range<f64>`] and [`crate::genotypes::MultiRangeGenotype<f64>`]
//! implement `RealGene` automatically, so existing range chromosomes work with
//! all real-valued engines out of the box.

use crate::genotypes::{MultiRangeGenotype, Range};
use crate::traits::GeneT;

/// Extension of [`GeneT`] that enables real-valued arithmetic.
///
/// Any gene type that can expose a `f64` value and create a new instance from a
/// `f64` may implement this trait. Used by [`DeEngine`](crate::de::DeEngine),
/// [`ScatterEngine`](crate::scatter::ScatterEngine), and
/// [`CmaEngine`](crate::cma::CmaEngine).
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
