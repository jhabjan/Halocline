//! The edit: camera, light and story beats. 96 BPM, one bar = 2.5 s, cuts land on bars.
use crate::math::*;

pub const LENGTH: f32 = 117.0;
pub const DROP: f32 = 70.0;
pub type Uni = [[f32; 4]; 20];

struct Shot {
    t: f32,          // start time
    c: [V3; 2],      // camera move
    l: [V3; 2],      // look-at move
    fov: [f32; 2],   // tan(half vertical fov)
    foc: f32,        // focus distance, 0 = boat, -1 = sphere
    ap: f32,         // aperture
    ex: f32,         // exposure
    key: V3,         // direction toward key light
    kc: V3,          // key colour
    sun: [f32; 3],   // elevation start/end (radians), azimuth x offset
    sky: f32,
    sea: f32,
    fog: f32,
    cloud: f32,
    boat: [f32; 4],  // x, z0, z1, heading
    lamp: f32,
    shake: f32,
    tint: V3,
}

const MOON: V3 = [0.34, 0.47, 0.72];
const GOLD: V3 = [9.0, 4.1, 1.7];

const SHOTS: [Shot; 16] = [
    // the empty sea, a light far away
    Shot { t: 0.0, c: [[-5.0, 2.6, -345.0], [-7.0, 1.9, -338.0]], l: [[-100.0, 9.0, -265.0], [-100.0, 6.5, -262.0]], fov: [0.28, 0.25], foc: 40.0, ap: 0.0, ex: 5.0,
        key: [0.6, 0.5, 0.35], kc: MOON, sun: [-0.085, -0.07, -1.25], sky: 1.0, sea: 0.75, fog: 0.003, cloud: 0.55, boat: [-46.0, -311.0, -304.0, 0.2], lamp: 1.6, shake: 1.0, tint: [1.0, 1.0, 1.0] },
    // the boatman
    Shot { t: 10.0, c: [[4.4, 1.25, -241.5], [3.7, 1.5, -238.0]], l: [[0.1, 1.15, -246.5], [0.0, 1.2, -240.6]], fov: [0.24, 0.22], foc: 0.0, ap: 0.075, ex: 4.6,
        key: [-0.5, 0.45, -0.6], kc: MOON, sun: [-0.08, -0.075, 0.1], sky: 1.1, sea: 0.5, fog: 0.0055, cloud: 0.5, boat: [0.0, -248.0, -242.0, 0.0], lamp: 1.8, shake: 1.0, tint: [1.0, 1.0, 1.0] },
    // over his shoulder: something enormous in the mist
    Shot { t: 17.5, c: [[1.9, 2.5, -172.0], [3.4, 6.5, -168.0]], l: [[0.0, 3.0, -120.0], [0.0, 10.0, -60.0]], fov: [0.32, 0.36], foc: 0.0, ap: 0.02, ex: 5.0,
        key: [0.75, 0.5, 0.25], kc: MOON, sun: [-0.07, -0.065, 0.06], sky: 1.0, sea: 0.42, fog: 0.006, cloud: 0.5, boat: [0.0, -162.0, -153.0, 0.0], lamp: 1.8, shake: 0.8, tint: [1.0, 1.0, 1.0] },
    // passing the pylons
    Shot { t: 25.0, c: [[-44.0, 1.8, -108.0], [-40.0, 2.6, -96.0]], l: [[0.0, 7.0, -74.0], [0.0, 8.5, -62.0]], fov: [0.3, 0.3], foc: 50.0, ap: 0.0, ex: 5.0,
        key: [0.75, 0.42, 0.3], kc: MOON, sun: [-0.065, -0.06, 0.3], sky: 1.0, sea: 0.35, fog: 0.0045, cloud: 0.55, boat: [-6.0, -88.0, -78.0, 0.0], lamp: 2.4, shake: 0.6, tint: [1.0, 1.0, 1.0] },
    // the portal and its mirror image
    Shot { t: 32.5, c: [[0.0, 2.2, -72.0], [0.0, 3.4, -52.0]], l: [[0.0, 7.5, 0.0], [0.0, 8.5, 0.0]], fov: [0.3, 0.34], foc: 40.0, ap: 0.0, ex: 5.2,
        key: [0.55, 0.62, -0.55], kc: MOON, sun: [-0.06, -0.055, 0.02], sky: 1.0, sea: 0.1, fog: 0.0032, cloud: 0.5, boat: [0.0, -36.0, -26.0, 0.0], lamp: 2.0, shake: 0.5, tint: [1.0, 1.0, 1.0] },
    // inside, blades of light
    Shot { t: 40.0, c: [[-6.2, 2.4, 14.0], [-5.6, 4.2, 27.0]], l: [[2.5, 7.0, 48.0], [1.2, 7.5, 62.0]], fov: [0.44, 0.44], foc: 18.0, ap: 0.0, ex: 5.0,
        key: [0.74, 0.6, 0.05], kc: [2.1, 2.8, 3.9], sun: [-0.05, -0.05, 0.02], sky: 1.0, sea: 0.22, fog: 0.017, cloud: 0.5, boat: [0.0, 27.0, 37.0, 0.0], lamp: 1.8, shake: 0.6, tint: [1.0, 1.0, 1.0] },
    // drifting behind the colonnade
    Shot { t: 47.5, c: [[-14.2, 1.9, 43.0], [-14.2, 2.1, 53.5]], l: [[2.0, 4.6, 52.0], [2.0, 4.8, 64.5]], fov: [0.46, 0.46], foc: 0.0, ap: 0.03, ex: 6.5,
        key: [0.74, 0.6, -0.04], kc: [2.1, 2.8, 3.9], sun: [-0.05, -0.05, 0.02], sky: 1.0, sea: 0.22, fog: 0.015, cloud: 0.5, boat: [0.0, 46.0, 57.0, 0.0], lamp: 2.0, shake: 0.4, tint: [1.0, 1.0, 1.0] },
    // eclipse
    Shot { t: 55.0, c: [[0.0, 2.7, 34.0], [0.0, 3.0, 49.0]], l: [[0.0, 7.4, 96.0], [0.0, 7.7, 96.0]], fov: [0.27, 0.27], foc: -1.0, ap: 0.0, ex: 3.0,
        key: [0.0, 0.075, 1.0], kc: [0.42, 0.5, 0.64], sun: [-0.045, -0.035, 0.0], sky: 1.0, sea: 0.2, fog: 0.0028, cloud: 0.45, boat: [0.0, 56.0, 68.0, 0.0], lamp: 1.8, shake: 0.4, tint: [1.0, 1.0, 1.0] },
    // it stirs
    Shot { t: 62.5, c: [[5.6, 4.6, 83.0], [3.4, 6.2, 86.5]], l: [[0.0, 8.0, 96.0], [0.0, 8.9, 96.0]], fov: [0.42, 0.34], foc: -1.0, ap: 0.1, ex: 3.6,
        key: [0.74, 0.6, 0.04], kc: [2.1, 2.8, 3.9], sun: [-0.035, -0.03, 0.0], sky: 1.0, sea: 0.2, fog: 0.01, cloud: 0.45, boat: [0.0, 70.0, 76.0, 0.0], lamp: 1.4, shake: 0.8, tint: [1.0, 1.0, 1.0] },
    // DROP: ignition
    Shot { t: 70.0, c: [[-6.5, 1.6, 72.0], [-5.0, 2.0, 77.0]], l: [[0.0, 7.6, 96.0], [0.0, 7.8, 96.0]], fov: [0.5, 0.44], foc: -1.0, ap: 0.0, ex: 0.95,
        key: [0.74, 0.6, 0.04], kc: [4.0, 5.4, 7.6], sun: [-0.02, -0.02, 0.0], sky: 1.6, sea: 0.3, fog: 0.01, cloud: 0.45, boat: [0.0, 79.0, 82.0, 0.0], lamp: 1.4, shake: 2.0, tint: [1.0, 1.0, 1.0] },
    // the boatman in its light
    Shot { t: 75.0, c: [[2.1, 1.0, 74.4], [1.5, 1.2, 75.6]], l: [[-0.2, 2.9, 82.0], [-0.1, 3.4, 82.0]], fov: [0.46, 0.44], foc: 0.0, ap: 0.03, ex: 0.9,
        key: [0.74, 0.6, 0.04], kc: [4.0, 5.4, 7.6], sun: [-0.02, -0.02, 0.0], sky: 1.6, sea: 0.25, fog: 0.01, cloud: 0.45, boat: [0.0, 80.0, 81.4, 0.0], lamp: 1.4, shake: 1.6, tint: [1.0, 1.0, 1.0] },
    // down the length of the hall
    Shot { t: 80.0, c: [[7.0, 16.5, 114.0], [-3.0, 14.5, 111.0]], l: [[0.0, 7.0, 84.0], [0.0, 6.6, 80.0]], fov: [0.56, 0.52], foc: -1.0, ap: 0.0, ex: 0.85,
        key: [0.74, 0.6, 0.04], kc: [4.0, 5.4, 7.6], sun: [0.02, 0.02, 0.3], sky: 0.6, sea: 0.3, fog: 0.01, cloud: 0.45, boat: [0.0, 82.0, 83.0, 0.0], lamp: 1.4, shake: 1.4, tint: [1.0, 1.0, 1.0] },
    // dawn breaks through the whole building
    Shot { t: 85.0, c: [[-7.0, 3.2, -112.0], [0.0, 3.6, -84.0]], l: [[0.0, 11.5, 0.0], [0.0, 11.0, 0.0]], fov: [0.3, 0.32], foc: 80.0, ap: 0.0, ex: 0.55,
        key: [0.0, 0.031, 1.0], kc: GOLD, sun: [0.031, 0.031, 0.0], sky: 1.0, sea: 0.16, fog: 0.0022, cloud: 0.62, boat: [0.0, 300.0, 301.0, 0.0], lamp: 1.0, shake: 1.0, tint: [1.05, 0.94, 1.08] },
    // rising above it
    Shot { t: 92.5, c: [[-120.0, 16.0, -96.0], [-100.0, 40.0, -112.0]], l: [[0.0, 14.0, 30.0], [0.0, 10.0, 40.0]], fov: [0.38, 0.4], foc: 150.0, ap: 0.0, ex: 0.5,
        key: [-0.46, 0.085, 0.88], kc: [10.0, 4.8, 2.0], sun: [0.08, 0.09, -0.52], sky: 1.0, sea: 0.65, fog: 0.0014, cloud: 0.62, boat: [0.0, 300.0, 301.0, 0.0], lamp: 1.0, shake: 0.6, tint: [1.05, 0.94, 1.08] },
    // sailing into the morning
    Shot { t: 100.0, c: [[3.2, 1.7, 291.0], [2.2, 2.3, 296.0]], l: [[-1.0, 2.8, 330.0], [-0.6, 4.6, 340.0]], fov: [0.3, 0.3], foc: 0.0, ap: 0.03, ex: 0.5,
        key: [0.1, 0.1, 1.0], kc: [10.0, 5.2, 2.3], sun: [0.075, 0.1, 0.1], sky: 1.0, sea: 0.5, fog: 0.0024, cloud: 0.6, boat: [-0.3, 301.0, 312.0, 0.06], lamp: 0.8, shake: 0.8, tint: [1.05, 0.94, 1.08] },
    // end marker
    Shot { t: 999.0, c: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]], l: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]], fov: [0.3, 0.3], foc: 1.0, ap: 0.0, ex: 1.0,
        key: [0.0, 1.0, 0.0], kc: MOON, sun: [0.0, 0.0, 0.0], sky: 1.0, sea: 0.1, fog: 0.0, cloud: 0.5, boat: [0.0, 0.0, 0.0, 0.0], lamp: 0.0, shake: 0.0, tint: [1.0, 1.0, 1.0] },
];

pub fn shot_at(t: f32) -> usize {
    let mut i = 0;
    while SHOTS[i + 1].t <= t { i += 1; }
    i
}

/// envelope of the kick drum, shared by picture and sidechain
pub fn kick_env(t: f32) -> f32 {
    if t < DROP || t > 100.0 { return 0.0; }
    let b = (t - DROP) / 0.625;
    let bar = floor(b / 4.0);
    let x = b - bar * 4.0;
    // half-time pattern: 1, the "and" of 2, a pick-up every other bar
    let mut last = x;
    if x >= 1.5 { last = x - 1.5; }
    if x >= 3.5 && (bar as i32) & 1 == 1 { last = x - 3.5; }
    exp(-last * 0.625 * 5.5)
}

fn camera(t: f32, i: usize) -> ([V3; 4], f32) {
    let s = &SHOTS[i];
    let end = min(SHOTS[i + 1].t, LENGTH);
    let u = (t - s.t) / (end - s.t);
    // mostly linear dolly with softened ends, so cuts happen in motion
    let e = mix(u, u * u * (3.0 - 2.0 * u), 0.55);
    let mut c = mix3(s.c[0], s.c[1], e);
    let mut l = mix3(s.l[0], s.l[1], e);
    let hit = kick_env(t);
    let k = s.shake * 0.004 * sqrt(dot(sub(l, c), sub(l, c)));
    l[0] += k * (sin(t * 0.9) + 0.5 * sin(t * 2.3 + 1.0) + hit * 0.8 * sin(t * 41.0));
    l[1] += k * (sin(t * 1.1 + 2.0) * 0.8 + 0.4 * sin(t * 2.9) + hit * 0.8 * sin(t * 37.0));
    c[1] += 0.03 * s.shake * sin(t * 1.3);
    let f = norm(sub(l, c));
    let roll = 0.006 * s.shake * sin(t * 0.7 + 0.5);
    let r = norm(cross(f, [roll, 1.0, 0.0]));
    ([c, r, cross(r, f), f], mix(s.fov[0], s.fov[1], e))
}

/// Fill the uniform block for time `t`. `res` is the picture size without the black bars.
pub fn frame(t: f32, dt: f32, res: [f32; 2], n_since_cut: i32, frame_no: i32, scale: f32) -> Uni {
    let i = shot_at(t);
    let s = &SHOTS[i];
    let end = min(SHOTS[i + 1].t, LENGTH);
    let u = sat((t - s.t) / (end - s.t));
    let (cam, fov) = camera(t, i);
    let (pc, pf) = camera(max(t - dt, s.t), i);
    let mut o: Uni = [[0.0; 4]; 20];
    let boat = [s.boat[0] + (s.boat[3] * 12.0) * u, 0.0, mix(s.boat[1], s.boat[2], u)];
    // from the first sunrise shot on, the sphere has become the sun
    let gone = t >= 85.0;
    let sph = if gone { [0.0, -60.0, 96.0] } else { [0.0, 9.0 + 0.25 * sin(t * 0.8), 96.0] };
    let awake = 0.30 * smooth(64.0, 69.9, t) + 0.70 * smooth(DROP - 0.02, DROP + 0.12, t);
    let awake = if gone { 0.0 } else { awake };
    let pulse = kick_env(t);
    let fd = |p: V3| dot(sub(p, cam[0]), cam[3]);
    let foc = if s.foc == 0.0 { fd([boat[0], 1.2, boat[2] - if i == 1 { 0.9 } else { 0.0 }]) } else if s.foc < 0.0 { fd(sph) - 3.0 } else { s.foc };
    let put = |o: &mut Uni, k: usize, v: V3, w: f32| o[k] = [v[0], v[1], v[2], w];
    o[0] = [t, t / 0.625, res[0], res[1]];
    put(&mut o, 1, cam[0], fov);
    put(&mut o, 2, cam[1], foc);
    put(&mut o, 3, cam[2], s.ap);
    put(&mut o, 4, cam[3], s.ex);
    put(&mut o, 5, norm(s.key), s.sea);
    put(&mut o, 6, pc[0], pf);
    put(&mut o, 7, pc[1], 0.0);
    put(&mut o, 8, pc[2], 0.0);
    put(&mut o, 9, pc[3], 0.0);
    // R2 sequence sub-pixel jitter
    let k = (frame_no & 63) as f32;
    o[10] = [scale, fract(k * 0.754_877_7 + 0.5) - 0.5, fract(k * 0.569_840_3 + 0.5) - 0.5, (frame_no & 0xffff) as f32];
    o[11] = [awake, pulse, smooth(63.0, 72.0, t) * if gone { 0.0 } else { 1.0 }, s.fog];
    o[12] = [boat[0], boat[2], s.boat[3], s.lamp * (0.90 + 0.06 * sin(t * 9.0) + 0.04 * sin(t * 23.0))];
    let white = t > DROP - 1.0 && t < DROP + 3.0;
    let fade = smooth(0.0, 4.0, t) * (1.0 - smooth(LENGTH - 4.5, LENGTH - 0.7, t)) * if white { smooth(0.0, 0.9, t - DROP + if t < DROP { 9.0 } else { 0.1 }) } else { 1.0 };
    o[13] = [fade, smooth(4.2, 6.0, t) * (1.0 - smooth(8.2, 9.6, t)), smooth(105.0, 107.0, t) * (1.0 - smooth(112.0, 114.0, t)), 0.0];
    put(&mut o, 14, sph, 3.1);
    o[15] = [s.cloud, 0.0, 1.0 / (n_since_cut as f32 + 1.0), if dt > 0.0 { min(0.5 / 24.0 / dt, 1.5) } else { 0.0 }];
    put(&mut o, 16, s.kc, 0.0);
    let el = mix(s.sun[0], s.sun[1], u);
    let d = norm([s.sun[2], 0.0, 1.0]);
    put(&mut o, 17, [d[0] * cos(el), sin(el), d[2] * cos(el)], s.sky);
    put(&mut o, 19, s.tint, 0.0);
    o[18][2] = if white { 1.0 } else { 0.0 };
    o
}
