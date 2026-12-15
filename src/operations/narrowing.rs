//! f32-only non-finite guard for operator narrowing (D-01, D-02).
//!
//! This helper is called at every final write site in the real-valued mutation
//! and crossover operators. It ensures that:
//!
//! - For `f32` genes: a non-finite narrowed value (NaN or ±inf) or an overflow
//!   to infinity keeps the previous gene value. This is D-01: never coerce a
//!   rejected non-finite value into a bound or any fabricated in-range value.
//! - For `f64`, `i32`, `i64` genes: the helper is a no-op (D-02 — f64 paths
//!   are untouched, integer paths keep their existing semantics).
//!
//! The function draws no random numbers, allocates no memory, and uses no
//! shared state. It is pure and safe to call from rayon-parallel operator steps.

use std::any::Any;

/// Guards the final f64→T narrowing write for real-valued operators.
///
/// # Behaviour
/// - If `T` downcasts to `f32` and the narrowed value is not finite (NaN or
///   ±inf), returns `previous` (the gene's current value) — D-01.
/// - Otherwise returns `narrowed` (which is `from_f64(new_f64)`).
/// - For non-`f32` types (`f64`, `i32`, `i64`), returns `narrowed` unchanged.
///
/// # Type Bounds
/// - `T: Copy + 'static` so it can be stored and returned, and downcast via
///   `std::any::Any`.
///
/// # WASM Safety
/// Uses only `std::any::Any` (available on wasm32). No RNG, no allocation,
/// no shared state, no system time.
#[inline]
pub(crate) fn narrow_keep_finite<T: Copy + 'static>(
    new_f64: f64,
    previous: T,
    from_f64: impl FnOnce(f64) -> T,
) -> T {
    let narrowed = from_f64(new_f64);

    // Check if the narrowed value is an f32 and if so, whether it is finite.
    // We use Any downcast because T is generic and we only special-case f32.
    if let Some(narrowed_f32) = (&narrowed as &dyn Any).downcast_ref::<f32>() {
        if !narrowed_f32.is_finite() {
            return previous;
        }
    }

    narrowed
}

#[cfg(test)]
mod tests {
    use super::narrow_keep_finite;

    #[test]
    fn narrowing_f32_nan_keeps_previous() {
        let result = narrow_keep_finite::<f32>(f64::NAN, 0.25, |x| x as f32);
        assert_eq!(result.to_bits(), 0.25_f32.to_bits());
    }

    #[test]
    fn narrowing_f32_pos_inf_keeps_previous() {
        let result = narrow_keep_finite::<f32>(f64::INFINITY, 0.25, |x| x as f32);
        assert_eq!(result.to_bits(), 0.25_f32.to_bits());
    }

    #[test]
    fn narrowing_f32_neg_inf_keeps_previous() {
        let result = narrow_keep_finite::<f32>(f64::NEG_INFINITY, 0.25, |x| x as f32);
        assert_eq!(result.to_bits(), 0.25_f32.to_bits());
    }

    #[test]
    fn narrowing_f32_overflow_keeps_previous() {
        // 1e39 as f32 -> +inf
        let result = narrow_keep_finite::<f32>(1e39, 0.25, |x| x as f32);
        assert_eq!(result.to_bits(), 0.25_f32.to_bits());
    }

    #[test]
    fn narrowing_f32_finite_returns_narrowed() {
        let result = narrow_keep_finite::<f32>(0.1, 0.25, |x| x as f32);
        assert_eq!(result.to_bits(), 0.1_f32.to_bits());
    }

    #[test]
    fn narrowing_f64_nan_untouched() {
        let result = narrow_keep_finite::<f64>(f64::NAN, 0.25, |x| x);
        assert!(result.is_nan());
    }

    #[test]
    fn narrowing_f64_finite_untouched() {
        let result = narrow_keep_finite::<f64>(0.1, 0.25, |x| x);
        assert_eq!(result, 0.1);
    }

    #[test]
    fn narrowing_i32_nan_untouched() {
        // f64::NAN as i32 = 0 (saturating)
        let result = narrow_keep_finite::<i32>(f64::NAN, 7, |x| x as i32);
        assert_eq!(result, 0);
    }

    #[test]
    fn narrowing_f32_idempotent() {
        // Re-narrowing an already-narrowed finite f32 value returns identical bits
        let v: f32 = 0.12345;
        let once = narrow_keep_finite::<f32>(v as f64, 0.0, |x| x as f32);
        let twice = narrow_keep_finite::<f32>(once as f64, 0.0, |x| x as f32);
        assert_eq!(once.to_bits(), twice.to_bits());
    }
}
