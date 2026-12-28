//! Tiny float maths so the exe needs neither std nor a C runtime.
pub const TAU: f32 = 6.283_185_5;

#[inline(always)]
pub fn floor(x: f32) -> f32 {
    let i = x as i32 as f32;
    if i > x { i - 1.0 } else { i }
}
#[inline(always)]
pub fn fract(x: f32) -> f32 { x - floor(x) }
#[inline(always)]
pub fn abs(x: f32) -> f32 { f32::from_bits(x.to_bits() & 0x7fff_ffff) }
#[inline(always)]
pub fn min(a: f32, b: f32) -> f32 { if a < b { a } else { b } }
#[inline(always)]
pub fn max(a: f32, b: f32) -> f32 { if a > b { a } else { b } }
#[inline(always)]
pub fn sat(x: f32) -> f32 { min(max(x, 0.0), 1.0) }
#[inline(always)]
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline(always)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// sine of a phase given in turns (1.0 = full circle)
#[inline(always)]
pub fn sint(p: f32) -> f32 {
    let x = p - floor(p + 0.5); // -0.5..0.5
    let x = if x > 0.25 { 0.5 - x } else if x < -0.25 { -0.5 - x } else { x } * TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_57 + y * (0.008_332_9 + y * (-0.000_198_0 + y * 2.6e-6))))
}
#[inline(always)]
pub fn sin(x: f32) -> f32 { sint(x / TAU) }
#[inline(always)]
pub fn cos(x: f32) -> f32 { sint(x / TAU + 0.25) }
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    let x = max(x, -120.0);
    let i = floor(x);
    let f = x - i;
    let m = 1.0 + f * (0.693_147_2 + f * (0.240_226_5 + f * (0.055_504_1 + f * (0.009_618_1 + f * 0.001_504_1))));
    m * f32::from_bits((((i as i32) + 127) as u32) << 23)
}
#[inline(always)]
pub fn exp(x: f32) -> f32 { exp2(x * 1.442_695) }
#[inline(always)]
pub fn sqrt(x: f32) -> f32 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use core::arch::x86_64::*;
        _mm_cvtss_f32(_mm_sqrt_ss(_mm_set_ss(max(x, 0.0))))
    }
    #[cfg(target_arch = "wasm32")]
    {
        if x <= 0.0 { return 0.0; }
        let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1fbd_1df5);
        y = 0.5 * (y + x / y);
        y = 0.5 * (y + x / y);
        0.5 * (y + x / y)
    }
}
/// cheap saturator, close to tanh
#[inline(always)]
pub fn soft(x: f32) -> f32 {
    let x = min(max(x, -3.0), 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

pub type V3 = [f32; 3];
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V3) -> V3 {
    let l = 1.0 / sqrt(dot(a, a));
    [a[0] * l, a[1] * l, a[2] * l]
}
pub fn mix3(a: V3, b: V3, t: f32) -> V3 { [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)] }
