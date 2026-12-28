//! The soundtrack: composed as tables, rendered once at start-up. 96 BPM, D minor -> F major.
//! Every voice is written into a dry bus plus a reverb send, then mixed, ducked and limited.
use crate::math::*;
use crate::timeline::{kick_env, DROP, LENGTH};

pub const RATE: usize = 44100;
pub const SAMPLES: usize = RATE * LENGTH as usize;
const SR: f32 = RATE as f32;
const BEAT: f32 = 0.625;
/// four float buses: music L/R, send L/R
pub const WORK: usize = SAMPLES * 4 + REV;
const REV: usize = 65536 * 8;

struct Bus<'a> { l: &'a mut [f32], r: &'a mut [f32], sl: &'a mut [f32], sr: &'a mut [f32] }
impl Bus<'_> {
    #[inline(always)]
    fn add(&mut self, i: usize, v: f32, pan: f32, send: f32) {
        if i < SAMPLES {
            let (a, b) = (v * (1.0 - pan) , v * (1.0 + pan));
            // in bounds: i < SAMPLES and every bus is SAMPLES long
            unsafe {
                *self.l.get_unchecked_mut(i) += a; *self.r.get_unchecked_mut(i) += b;
                *self.sl.get_unchecked_mut(i) += a * send; *self.sr.get_unchecked_mut(i) += b * send;
            }
        }
    }
}
struct Rng(u32);
impl Rng {
    #[inline(always)]
    fn n(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 >> 8) as f32 / 8388608.0 - 1.0 }
}
/// zero-delay state variable filter
#[derive(Clone, Copy, Default)]
struct Svf { a: f32, b: f32 }
impl Svf {
    #[inline(always)]
    fn run(&mut self, x: f32, g: f32, k: f32) -> (f32, f32, f32) {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * self.a + g * a1 * v3;
        let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, v1, x - k * v1 - v2) // low, band, high
    }
}
fn cut(f: f32) -> f32 { let x = min(f / SR, 0.45) * 3.14159; let s = x * x; x * (1.0 + s * (0.3333 + s * 0.1333)) } // tan
fn hz(n: f32) -> f32 { 440.0 * exp2((n - 69.0) / 12.0) }
/// band-limited-ish saw (polyBLEP)
#[inline(always)]
fn saw(p: f32, d: f32) -> f32 {
    let mut v = 2.0 * p - 1.0;
    if p < d { let t = p / d; v -= t + t - t * t - 1.0; } else if p > 1.0 - d { let t = (p - 1.0) / d; v -= t * t + t + t + 1.0; }
    v
}
fn at(t: f32) -> usize { (max(t, 0.0) * SR) as usize }

/// detuned saw stack through a moving low-pass: pads, strings, reese bass
fn stack(b: &mut Bus, t0: f32, len: f32, note: f32, amp: f32, c0: f32, c1: f32, att: f32, rel: f32, det: f32, send: f32, rng: &mut Rng) {
    let n = 5;
    let (i0, m) = (at(t0), at(len + rel));
    for v in 0..n {
        let k = (v as f32 - 2.0) / 2.0;
        let d = hz(note + k * det + 0.02 * rng.n()) / SR;
        let mut p = fract(rng.n() + 1.0);
        let mut f = Svf::default();
        let pan = k * 0.75;
        let mut g = 0.1;
        for i in 0..m {
            let t = i as f32 / SR;
            p += d; if p >= 1.0 { p -= 1.0; }
            if i & 31 == 0 { let u = sat(t / len); g = cut(mix(c0, c1, u) * (1.0 + 0.15 * sin(t * 1.7 + v as f32))); }
            let e = sat(t / att) * sat((len + rel - t) / rel);
            let (lo, _, _) = f.run(saw(p, d), g, 1.1);
            b.add(i0 + i, lo * e * e * amp * 0.3, pan, send);
        }
    }
}
/// felt piano: inharmonic decaying partials plus a soft hammer
fn piano(b: &mut Bus, t0: f32, note: f32, vel: f32, send: f32, rng: &mut Rng) {
    let f = hz(note);
    let i0 = at(t0);
    let pan = (note - 66.0) * 0.016;
    for h in 1..9 {
        let hf = h as f32;
        let fh = f * hf * sqrt(1.0 + 0.0006 * hf * hf);
        if fh > 9000.0 { break; }
        let a = vel * 0.36 * exp(-0.62 * (hf - 1.0) * (1.55 - vel)) / max(hf, 1.0);
        let dec = (0.55 + 0.35 * hf) * (0.6 + f / 700.0);
        let (mut p, mut q) = (fract(rng.n() + 1.0), 0.3);
        let (d, d2) = (fh / SR, fh * 1.0011 / SR);
        let mut e = 1.0;
        let k = exp(-dec / SR);
        for i in 0..at(min(7.0 / dec, 6.0)) {
            p = fract(p + d); q = fract(q + d2);
            e *= k;
            let at_ = sat(i as f32 / 130.0);
            b.add(i0 + i, (sint(p) * 0.6 + sint(q) * 0.4) * a * e * at_, pan, send);
        }
    }
    let mut f1 = Svf::default();
    let g = cut(700.0);
    for i in 0..2600 { let e = 1.0 - i as f32 / 2600.0; let n = f1.run(rng.n(), g, 1.0).0; b.add(i0 + i, n * e * e * e * vel * 0.05, pan, send); }
}
/// glassy two-operator pluck for the arpeggio, with its own ping-pong echo
fn pluck(b: &mut Bus, t0: f32, note: f32, vel: f32, bright: f32, send: f32) {
    let d = hz(note) / SR;
    let n = at(0.9);
    let mut buf_p = 0.0f32;
    let i0 = at(t0);
    for i in 0..n {
        let t = i as f32 / SR;
        buf_p = fract(buf_p + d);
        let e = exp(-t * 7.0) * sat(t * 600.0) * sat((0.9 - t) * 20.0);
        let m = exp(-t * 16.0) * bright;
        let v = (sint(buf_p + m * 0.32 * sint(fract(buf_p * 2.0))) + 0.3 * sint(fract(buf_p * 3.0 + 0.1)) * m) * e * vel * 0.16;
        let mut g = 1.0;
        for k in 0..5usize {
            let pan = if k == 0 { 0.0 } else if k & 1 == 1 { -0.75 } else { 0.75 };
            b.add(i0 + i + k * at(BEAT * 0.75), v * g, pan, send);
            g *= 0.48;
        }
    }
}
fn kick(b: &mut Bus, t0: f32, amp: f32) {
    let mut p = 0.0;
    for i in 0..at(0.65) {
        let t = i as f32 / SR;
        p += (44.0 + 150.0 * exp(-t * 32.0) + 700.0 * exp(-t * 260.0)) / SR;
        b.add(at(t0) + i, soft(sint(fract(p)) * 1.9) * exp(-t * 5.2) * sat((0.65 - t) * 9.0) * amp * 0.72, 0.0, 0.03);
    }
}
/// layered noise + tone, used for snare, claps and taikos
fn hit(b: &mut Bus, t0: f32, f0: f32, f1: f32, tone: f32, nc: f32, ndec: f32, tdec: f32, amp: f32, send: f32, pan: f32, rng: &mut Rng) {
    let (mut p, mut f) = (0.0, [Svf::default(); 2]);
    let g = cut(nc);
    for i in 0..at(1.4) {
        let t = i as f32 / SR;
        p += mix(f1, f0, exp(-t * 28.0)) / SR;
        let o = sat((1.4 - t) * 4.0);
        let body = soft(sint(fract(p)) * 1.6) * exp(-t * tdec) * tone;
        let e = exp(-t * ndec) * 0.8;
        let (nl, nr) = (f[0].run(rng.n(), g, 0.9).1, f[1].run(rng.n(), g, 0.9).1);
        b.add(at(t0) + i, (body + (nl + nr) * 0.4 * e) * amp * o, pan, send);
        b.add(at(t0) + i, (nl - nr) * 0.3 * e * amp * o, 1.0, send);
    }
}
fn hat(b: &mut Bus, t0: f32, dec: f32, amp: f32, pan: f32, rng: &mut Rng) {
    let mut f = Svf::default();
    let g = cut(8200.0);
    for i in 0..at(min(6.0 / dec, 0.6)) { let t = i as f32 / SR; let h = f.run(rng.n(), g, 0.8).2; b.add(at(t0) + i, h * exp(-t * dec) * amp * 0.36, pan, 0.10); }
}
/// noise sweep; rises when c1 > c0
fn sweep(b: &mut Bus, t0: f32, len: f32, c0: f32, c1: f32, a0: f32, a1: f32, send: f32, rng: &mut Rng) {
    for ch in 0..2 {
        let mut f = Svf::default();
        let mut g = 0.1;
        for i in 0..at(len) {
            let u = i as f32 / (len * SR);
            if i & 31 == 0 { g = cut(c0 * exp2(u * 1.442695 * ln(c1 / c0))); }
            let x = f.run(rng.n(), g, 0.35).1;
            b.add(at(t0) + i, x * mix(a0, a1, u * u) * sat(u * 60.0) * sat((1.0 - u) * 90.0), if ch == 0 { -0.9 } else { 0.9 }, send);
        }
    }
}
fn ln(x: f32) -> f32 { // only used with small ratios
    let e = ((x.to_bits() >> 23) as i32 - 127) as f32;
    let m = f32::from_bits((x.to_bits() & 0x7fffff) | 0x3f80_0000);
    let y = (m - 1.0) / (m + 1.0);
    let s = y * y;
    e * 0.693_147_2 + 2.0 * y * (1.0 + s * (0.333_33 + s * (0.2 + s * 0.142_8)))
}
fn boom(b: &mut Bus, t0: f32, amp: f32, rng: &mut Rng) {
    let mut p = 0.0;
    for i in 0..at(4.5) {
        let t = i as f32 / SR;
        p += (31.0 + 58.0 * exp(-t * 3.2)) / SR;
        b.add(at(t0) + i, soft(sint(fract(p)) * 2.2) * exp(-t * 1.05) * sat((4.5 - t) * 2.0) * amp, 0.0, 0.06);
    }
    sweep(b, t0, 3.5, 2600.0, 90.0, amp * 0.9, 0.0, 0.7, rng);
}

// two bars per chord: Dm9  Bbmaj7  Fadd9  C/E  (then Gm9 for the turn)
const CH: [[i8; 6]; 5] = [
    [38, 57, 60, 64, 65, 69],
    [34, 58, 62, 65, 69, 72],
    [41, 57, 60, 65, 67, 72],
    [40, 55, 60, 64, 67, 74],
    [43, 58, 62, 65, 69, 74],
];
const PROG: [u8; 24] = [0, 0, 1, 2, /*8*/ 0, 1, 2, 3, /*16*/ 0, 1, 2, 3, /*24*/ 4, 1, /*28*/ 0, 1, 2, 3, 0, 1, /*40*/ 1, 3, 2, 2];
// one phrase per chord, all chord tones: (beat, note) pairs, played at beats 0, 3, 4 and 6
const PHRASE: [[i8; 4]; 5] = [[69, 76, 74, 72], [65, 72, 69, 70], [72, 67, 69, 65], [67, 76, 74, 72], [70, 77, 74, 69]];
// (first chord slot, last, loudness, octave shift)
const LEAD: [(usize, usize, f32, f32); 6] = [(1, 3, 0.95, 0.0), (5, 7, 0.75, 0.0), (9, 11, 0.62, 0.0), (14, 17, 1.0, 12.0), (18, 19, 1.0, 12.0), (20, 21, 0.95, 0.0)];

pub fn render(out: &mut [i16], work: &mut [f32], progress: &mut dyn FnMut(i32)) {
    let (l, rest) = work.split_at_mut(SAMPLES);
    let (r, rest) = rest.split_at_mut(SAMPLES);
    let (sl, rest) = rest.split_at_mut(SAMPLES);
    let (sr, rev) = rest.split_at_mut(SAMPLES);
    let mut b = Bus { l, r, sl, sr };
    let mut rng = Rng(7);
    let bar = 4.0 * BEAT;
    let rg = &mut rng;

    // sea and air under everything
    for ch in 0..2 {
        let (mut f, mut f2) = (Svf::default(), Svf::default());
        let mut g = 0.0; let mut a = 0.0;
        for i in 0..SAMPLES {
            let t = i as f32 / SR;
            if i & 63 == 0 {
                let w = 0.5 + 0.5 * sin(t * 0.83 + ch as f32 * 1.3) * sin(t * 0.31 + 0.7);
                let outside = 1.0 - smooth(37.0, 43.0, t) + smooth(84.0, 87.0, t);
                a = (0.010 + 0.055 * w * w) * mix(0.18, 1.0, outside) * smooth(0.0, 5.0, t);
                g = cut(320.0 + 5200.0 * w * w);
            }
            let x = f.run(rg.n(), g, 1.3).0;
            let x = f2.run(x, 0.012, 1.2).2;
            b.add(i, x * a * 1.6, if ch == 0 { -0.8 } else { 0.8 }, 0.15);
        }
    }
    progress(1);

    for k in 0..24usize {
        let t = k as f32 * 2.0 * bar;
        if t >= LENGTH - 2.0 { break; }
        let c = &CH[PROG[k] as usize];
        let full = k >= 14 && k < 20;
        let build = smooth(20.0, 70.0, t);
        // pad, opening up towards the drop
        let n = if k < 2 { 3 } else { 6 };
        for (j, &note) in c.iter().enumerate().take(n).skip(1) {
            let (c0, c1) = if full { (3000.0, 5600.0) } else { (mix(330.0, 1000.0, build), mix(480.0, 1700.0, build)) };
            let a = if full { 0.105 } else { mix(0.060, 0.092, build) };
            stack(&mut b, t, 2.0 * bar, note as f32 + if full && j > 3 { 12.0 } else { 0.0 }, a, c0, c1, if full { 0.05 } else { 1.8 }, if full { 0.35 } else { 2.2 }, 0.13, 0.42, rg);
        }
        // low end
        let root = c[0] as f32;
        if full {
            for h in 0..2 {
                let t = t + h as f32 * bar;
                for (s, d) in [(0.0, 1.4), (1.5, 1.9), (3.5, 0.5)] { stack(&mut b, t + s * BEAT, d * BEAT, root, 0.34, 1100.0, 240.0, 0.006, 0.08, 0.10, 0.02, rg); }
            }
        } else if k >= 1 { stack(&mut b, t, 2.0 * bar, root, mix(0.10, 0.22, build), 130.0, 210.0 + 260.0 * build, 0.9, 1.2, 0.07, 0.10, rg); }
        // sub sine follows the root all the way through
        let mut p = 0.0;
        let f = hz(if root > 40.0 { root - 12.0 } else { root }) / SR;
        for i in 0..at(2.0 * bar) {
            let x = i as f32 / SR;
            p = fract(p + f);
            b.add(at(t) + i, sint(p) * sat(x * 3.0) * sat((2.0 * bar - x) * 6.0) * if full { 0.20 } else { 0.11 }, 0.0, 0.0);
        }
        // arpeggio, sixteenths with a 3-against-4 accent
        if (4..20).contains(&k) && k != 13 {
            let lvl = if full { 1.0 } else { smooth(3.0, 11.0, k as f32) * 0.75 + 0.12 };
            for s in 0..32usize {
                if k < 6 && s & 1 == 1 { continue; }
                let o = [1, 3, 5, 2, 4, 3, 5, 4][(s + k) & 7];
                let acc = if s % 3 == 0 { 1.0 } else { 0.55 };
                pluck(&mut b, t + s as f32 * BEAT * 0.25, c[o] as f32 + 12.0, lvl * acc, 0.4 + 0.8 * build, 0.30);
            }
        }
    }
    progress(2);

    // piano motif: alone, over the hall, doubled in octaves after the drop, alone again
    for (a, z, amp, oct) in LEAD {
        for k in a..=z {
            for (m, beat) in [0.0f32, 3.0, 4.0, 6.0].into_iter().enumerate() {
                if m == 3 && k & 1 == 1 { continue; }
                let t = (k * 8) as f32 * BEAT + beat * BEAT + 0.004 * rg.n();
                let note = PHRASE[PROG[k] as usize][m] as f32 + oct;
                let v = amp * [0.85, 0.62, 0.78, 0.6][m];
                piano(&mut b, t, note, v, 0.55, rg);
                // after the drop a string line sings along
                if oct > 0.0 { stack(&mut b, t, [2.8f32, 0.9, 1.8, 1.8][m] * BEAT, note, 0.085, 5200.0, 3800.0, 0.05, 0.5, 0.16, 0.6, rg); }
                if oct > 0.0 || m == 0 { piano(&mut b, t, note - 12.0, v * 0.8, 0.5, rg); }
            }
        }
    }
    for n in [41.0, 53.0, 60.0, 65.0, 69.0, 76.0] { piano(&mut b, 110.0 + (n - 41.0) * 0.012, n, 0.62, 0.7, rg); }
    progress(3);

    // heartbeat drums through the temple, then the real thing
    let mut t = 40.0;
    while t < 67.4 {
        let a = 0.25 + 0.55 * smooth(40.0, 66.0, t);
        hit(&mut b, t, 92.0, 46.0, 1.0, 260.0, 9.0, 5.5, a * 0.62, 0.55, -0.1, rg);
        hit(&mut b, t + 0.75 * BEAT, 84.0, 43.0, 1.0, 240.0, 9.0, 6.5, a * 0.36, 0.55, 0.15, rg);
        if t > 54.9 { hit(&mut b, t + 2.5 * BEAT, 118.0, 62.0, 1.0, 400.0, 9.0, 7.0, a * 0.42, 0.55, 0.35, rg); hit(&mut b, t + 3.0 * BEAT, 104.0, 54.0, 1.0, 400.0, 9.0, 7.0, a * 0.42, 0.55, -0.35, rg); }
        t += bar;
    }
    // accelerating roll into the drop, with a beat of silence before it
    let mut s = 0.0;
    while s < 32.0 {
        let u = s / 32.0;
        hit(&mut b, 62.5 + s * BEAT * 0.34, 230.0, 175.0, 0.5, 1800.0, 24.0, 20.0, 0.05 + 0.26 * u * u, 0.4, 0.3 * sin(s), rg);
        s += if s < 16.0 { 1.0 } else { 0.5 };
    }
    for i in 0..12i32 {
        let t = DROP + i as f32 * bar;
        kick(&mut b, t, 1.0);
        kick(&mut b, t + 1.5 * BEAT, 0.85);
        if i & 1 == 1 { kick(&mut b, t + 3.5 * BEAT, 0.8); }
        hit(&mut b, t + 2.0 * BEAT, 260.0, 182.0, 0.55, 3000.0, 9.0, 15.0, 0.80, 0.42, 0.0, rg);
        hit(&mut b, t + 2.0 * BEAT, 110.0, 62.0, 0.8, 500.0, 12.0, 7.0, 0.42, 0.5, 0.0, rg);
        if i & 3 == 3 { for q in 0..4 { hit(&mut b, t + (3.0 + q as f32 * 0.25) * BEAT, 150.0 - q as f32 * 16.0, 80.0 - q as f32 * 8.0, 1.0, 600.0, 14.0, 8.0, 0.4, 0.45, q as f32 * 0.3 - 0.45, rg); } }
        for h in 0..16 { let sw = if h & 1 == 1 { 0.02 } else { 0.0 }; hat(&mut b, t + h as f32 * BEAT * 0.25 + sw, if h % 8 == 6 { 14.0 } else { 60.0 }, [1.0, 0.35, 0.65, 0.4][h & 3], if h & 2 == 0 { -0.35 } else { 0.35 }, rg); }
    }
    for (t, a) in [(17.5, 0.34), (32.5, 0.42), (40.0, 0.36), (55.0, 0.42), (70.0, 0.85), (85.0, 0.62), (100.0, 0.5)] { boom(&mut b, t, a, rg); }
    sweep(&mut b, 60.0, 9.35, 180.0, 6500.0, 0.01, 0.30, 0.35, rg);
    sweep(&mut b, 82.5, 2.5, 300.0, 5000.0, 0.01, 0.16, 0.35, rg);
    sweep(&mut b, 30.0, 2.5, 200.0, 1600.0, 0.0, 0.10, 0.5, rg);
    // pitch riser
    let mut p = 0.0;
    for i in 0..at(7.0) { let u = i as f32 / (7.0 * SR); p = fract(p + hz(50.0 + 24.0 * u * u) / SR); b.add(at(62.4) + i, saw(p, 0.02) * u * u * 0.055 * sat((1.0 - u) * 50.0), 0.3 * sin(u * 60.0), 0.6); }
    progress(4);

    // reverb: 8-line feedback delay network with damping and slow modulation, ~5 s tail
    let len = [2473usize, 3109, 3557, 4021, 4637, 5113, 5779, 6421];
    let mut lp = [0.0f32; 8];
    let mut dc = [0.0f32; 2];
    let pre = 1700;
    for x in rev.iter_mut() { *x = 0.0; }
    let (mut gain, mut hold) = (1.0f32, 0.0f32);
    let peakrel = exp(-1.0 / (0.16 * SR));
    for i in 0..SAMPLES {
        let t = i as f32 / SR;
        let (il, ir) = if i >= pre { (b.sl[i - pre], b.sr[i - pre]) } else { (0.0, 0.0) };
        let mut d = [0.0f32; 8];
        let mut sum = 0.0;
        for k in 0..8 {
            let m = if k < 3 { 9.0 + 8.0 * sint(fract(t * (0.21 + k as f32 * 0.07))) } else { 0.0 };
            let mi = m as usize;
            let ix = i + 65536 - len[k] + mi;
            let (x0, x1) = (rev[k * 65536 + (ix & 65535)], rev[k * 65536 + ((ix + 1) & 65535)]);
            let x = x0 + (x1 - x0) * (m - mi as f32);
            lp[k] += (x - lp[k]) * 0.42;
            d[k] = lp[k];
            sum += d[k];
        }
        sum *= 0.25;
        for k in 0..8 { rev[k * 65536 + (i & 65535)] = (d[k] - sum) * 0.925 + if k & 1 == 0 { il } else { ir } * 0.5; }
        let (wl, wr) = (d[0] + d[2] - d[4] + d[6], d[1] - d[3] + d[5] + d[7]);
        // sidechain: everything breathes around the kick. The drums themselves live in the same bus,
        // so only pull back what follows the transient.
        let duck = 1.0 - 0.30 * kick_env(t - 0.09) ;
        let gap = 1.0 - smooth(69.30, 69.38, t) * (1.0 - smooth(69.99, 70.0, t)) * 0.93; // the breath before the drop
        let rv = 0.62;
        let mut xl = (b.l[i] * duck + wl * rv) * gap;
        let mut xr = (b.r[i] * duck + wr * rv) * gap;
        dc[0] += (xl - dc[0]) * 0.0022; dc[1] += (xr - dc[1]) * 0.0022;
        xl -= dc[0]; xr -= dc[1];
        // glue compressor, then soft clip
        let pk = max(abs(xl), abs(xr));
        hold = if pk > hold { hold + (pk - hold) * 0.02 } else { hold * peakrel };
        let want = if hold > 0.62 { 0.62 / hold } else { 1.0 };
        gain += (want - gain) * if want < gain { 0.012 } else { 0.0002 };
        let level = if t < DROP { mix(0.62, 0.80, smooth(5.0, 66.0, t)) } else { mix(1.22, 0.85, smooth(99.9, 103.0, t)) };
        let mg = gain * level * (1.0 - smooth(LENGTH - 4.0, LENGTH - 0.5, t));
        out[i * 2] = (soft(xl * mg) * 31000.0) as i16;
        out[i * 2 + 1] = (soft(xr * mg) * 31000.0) as i16;
    }
    progress(5);
}
