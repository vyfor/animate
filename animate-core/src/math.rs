#[cfg(all(not(feature = "std"), not(feature = "libm")))]
compile_error!("`no_std` builds require the `libm` feature");

#[inline(always)]
pub(crate) fn sqrt(x: f32) -> f32 {
    #[cfg(feature = "libm")]
    return libm::sqrtf(x);
    #[cfg(all(not(feature = "libm"), feature = "std"))]
    return f32::sqrt(x);
    #[cfg(all(not(feature = "libm"), not(feature = "std")))]
    unimplemented!("`no_std` builds require the `libm` feature");
}

#[inline(always)]
pub(crate) fn round(x: f32) -> f32 {
    #[cfg(feature = "libm")]
    return libm::roundf(x);
    #[cfg(all(not(feature = "libm"), feature = "std"))]
    return f32::round(x);
    #[cfg(all(not(feature = "libm"), not(feature = "std")))]
    unimplemented!("`no_std` builds require the `libm` feature");
}

#[inline(always)]
pub(crate) fn ceil(x: f32) -> f32 {
    #[cfg(feature = "libm")]
    return libm::ceilf(x);
    #[cfg(all(not(feature = "libm"), feature = "std"))]
    return f32::ceil(x);
    #[cfg(all(not(feature = "libm"), not(feature = "std")))]
    unimplemented!("`no_std` builds require the `libm` feature");
}

/// Exact equivalent of `sqrt(sq) < epsilon` for non-negative `sq` (or `NaN`).
///
/// Squaring finite `f32` `epsilon` in `f64` is exact (48-bit product fits in
/// 53-bit significand with no underflow or overflow), so the unsettled hot path
/// rejects without invoking `sqrt` and only calls `sqrt` inside `0 < sq < epsilon^2`.
#[inline(always)]
pub(crate) fn sqrt_lt(sq: f32, epsilon: f32) -> bool {
    if !(epsilon > 0.0) {
        return false;
    }
    if epsilon.is_infinite() {
        return sq.is_finite();
    }
    let e64 = epsilon as f64;
    if !((sq as f64) < e64 * e64) {
        return false;
    }
    if sq == 0.0 {
        return true;
    }
    sqrt(sq) < epsilon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqrt_lt_matches_sqrt_across_edge_cases() {
        let epsilons: [f32; 16] = [
            f32::NAN,
            f32::NEG_INFINITY,
            -1.0,
            -0.0,
            0.0,
            f32::from_bits(1),
            f32::MIN_POSITIVE,
            1e-10,
            0.001,
            0.5,
            1.0,
            1.5,
            100.0,
            1e18,
            f32::MAX,
            f32::INFINITY,
        ];
        let squares: [f32; 14] = [
            f32::NAN,
            0.0,
            -0.0,
            f32::from_bits(1),
            f32::MIN_POSITIVE,
            1e-20,
            1e-6,
            0.25,
            1.0,
            2.25,
            10_000.0,
            1e36,
            f32::MAX,
            f32::INFINITY,
        ];

        for &e in &epsilons {
            for &sq in &squares {
                assert_eq!(
                    sqrt_lt(sq, e),
                    sqrt(sq) < e,
                    "mismatch for sq={sq:?} ({:#x}), eps={e:?} ({:#x})",
                    sq.to_bits(),
                    e.to_bits()
                );
            }
            if e.is_finite() && e > 0.0 {
                let sq = e * e;
                if sq.is_finite() {
                    let bits = sq.to_bits();
                    for delta in -4i32..=4 {
                        let v = f32::from_bits(bits.wrapping_add(delta as u32));
                        if v >= 0.0 {
                            assert_eq!(
                                sqrt_lt(v, e),
                                sqrt(v) < e,
                                "boundary mismatch for sq={v:?} ({:#x}), eps={e:?} ({:#x})",
                                v.to_bits(),
                                e.to_bits()
                            );
                        }
                    }
                }
            }
        }
    }
}
