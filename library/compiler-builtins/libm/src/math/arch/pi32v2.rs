//! Architecture-specific support for pi32v2, whose floating point unit has no square root of its own.

use core::arch::asm;

/// The square root by the CORDIC instruction, `copex`. Its root is off by a unit or two in the last
/// place; the integer remainder puts that right, so this is the correctly rounded result.
// Inline into the exported symbol, which would only be a call of this otherwise.
#[inline(always)]
pub fn sqrtf(x: f32) -> f32 {
    let mut u = x.to_bits();
    let mut e = (u >> 23) as i32;
    if u.wrapping_sub(0x0080_0000) >= 0x7f00_0000 {
        // Not a positive normal number.
        if u << 1 == 0 || u == 0x7f80_0000 || x.is_nan() {
            return x + x;
        }
        if u >> 31 != 0 {
            return f32::NAN;
        }
        let shift = u.leading_zeros() as i32 - 8;
        u <<= shift;
        e = 1 - shift;
    }

    // x is 2^(2k) times a number from 1 to 2 (odd = 1) or from 2 to 4 (odd = 0): its significand is m.
    let odd = e & 1;
    let m = (u & 0x007f_ffff) | 0x0080_0000;
    let reduced = f32::from_bits((u & 0x007f_ffff) | (((128 - odd) as u32) << 23));

    let mut root = reduced;
    // SAFETY: `copex` only computes, from r0 (r1 is not an operand in this mode) into r0 and r1.
    unsafe {
        asm!(
            "r1_r0 = copex(r1_r0) (24)",
            inout("r0") root,
            out("r1") _,
            options(nomem, nostack, pure, preserves_flags)
        );
    }

    // The instruction gives 0.828... times the root. r is the root as a 24-bit integer, the root of
    // s = m * 2^(24 - odd); the nearest one has r^2 - r < s <= r^2 + r. s and r^2 differ by less than
    // 2^31, so the low words are enough for their difference.
    //
    // SAFETY: the product is from 2^23 to 2^24, give or take a few units.
    let mut r = unsafe { (root * (1.207_497_1 * 8_388_608.0)).to_int_unchecked::<i32>() };
    let s = (m << 23) << (1 - odd);
    let mut rem = s.wrapping_sub((r as u32).wrapping_mul(r as u32)) as i32;
    while rem > r {
        rem -= 2 * r + 1;
        r += 1;
    }
    while rem <= -r {
        rem += 2 * r - 1;
        r -= 1;
    }

    // r has the implicit bit, which adds one to the exponent (and one more where it rounds up to 2^24).
    f32::from_bits((((((e + odd) >> 1) + 62) as u32) << 23) + r as u32)
}
