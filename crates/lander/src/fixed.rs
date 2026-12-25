//! Whole numbers with 16 bits after the point

pub type Fix = i32;

pub const fn fix(x: f64) -> Fix {
    (x * 65536.0 + if x < 0.0 { -0.5 } else { 0.5 }) as Fix
}

pub const fn times(a: Fix, b: Fix) -> Fix {
    ((a as i64 * b as i64) >> 16) as Fix
}

/// Off by less than 0.0002. Any angle will do.
pub fn sine(angle: Fix) -> Fix {
    let turn = ((i64::from(angle) * 683_565_276) >> 16) as u32;
    let mut quarter = turn as i32;
    if !(-0x4000_0000..=0x4000_0000).contains(&quarter) {
        quarter = 0x8000_0000_u32.wrapping_sub(turn) as i32;
    }
    let z = quarter >> 14;
    let square = times(z, z);
    times(z, fix(1.570_626_8) - times(square, fix(0.643_229_2) - times(square, fix(0.072_710_2))))
}

pub fn cosine(angle: Fix) -> Fix {
    sine(angle.wrapping_add(fix(std::f64::consts::FRAC_PI_2)))
}

/// Rounded down. 0 for negative numbers.
pub fn root(x: Fix) -> Fix {
    if x <= 0 { 0 } else { ((x as u64) << 16).isqrt() as Fix }
}

/// xorshift32. The state must not be 0.
pub fn random_bits(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// Bell-shaped. The standard deviation is half of `deviation`, as in escapement.
pub fn noise(state: &mut u32, deviation: Fix) -> Fix {
    let sum: i32 = (0..4).map(|_| (random_bits(state) >> 16) as i32 - 32768).sum();
    times(sum, times(deviation, fix(0.866_025_4)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_has_half_the_deviation() {
        let (mut random, count) = (1, 100_000);
        let square = |x: Fix| (f64::from(x) / 65536.0).powi(2);
        let deviation = ((0..count).map(|_| square(noise(&mut random, fix(1.0)))).sum::<f64>() / f64::from(count)).sqrt();
        assert!((deviation - 0.5).abs() < 0.005, "{deviation}");
    }
}
