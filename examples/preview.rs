//! Headless renderer (Linux, EGL). `preview W H SCALE WARM out_dir t0 t1 ...` writes PNG-ready PPM stills,
//! `preview wav out.wav` writes the soundtrack, `preview seq W H SCALE FPS t0 t1` streams rgb24 to stdout.
#![allow(dead_code)]
#[path = "../src/engine.rs"] mod engine;
#[path = "../src/math.rs"] mod math;
#[path = "../src/synth.rs"] mod synth;
#[path = "../src/timeline.rs"] mod timeline;
use std::{ffi::c_void, io::Write};

#[link(name = "EGL")]
extern "C" {
    fn eglGetProcAddress(n: *const u8) -> *const c_void;
    fn eglInitialize(d: *mut c_void, a: *mut i32, b: *mut i32) -> u32;
    fn eglBindAPI(a: u32) -> u32;
    fn eglChooseConfig(d: *mut c_void, a: *const i32, c: *mut *mut c_void, n: i32, m: *mut i32) -> u32;
    fn eglCreateContext(d: *mut c_void, c: *mut c_void, s: *mut c_void, a: *const i32) -> *mut c_void;
    fn eglCreatePbufferSurface(d: *mut c_void, c: *mut c_void, a: *const i32) -> *mut c_void;
    fn eglMakeCurrent(d: *mut c_void, a: *mut c_void, b: *mut c_void, c: *mut c_void) -> u32;
}
unsafe fn get(n: *const u8) -> *const c_void { eglGetProcAddress(n) }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "wav" {
        let mut b = vec![0i16; synth::SAMPLES * 2];
        let t = std::time::Instant::now();
        let mut work = vec![0f32; synth::WORK];
        synth::render(&mut b, &mut work, &mut |_| {});
        eprintln!("synth {:?}", t.elapsed());
        let n = b.len() as u32 * 2;
        let mut f = std::fs::File::create(&a[1]).unwrap();
        f.write_all(b"RIFF").unwrap();
        for v in [n + 36, 0x45564157, 0x20746d66, 16, 0x0002_0001, synth::RATE as u32, synth::RATE as u32 * 4, 0x0010_0004, 0x61746164, n] { f.write_all(&v.to_le_bytes()).unwrap(); }
        f.write_all(unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u8, n as usize) }).unwrap();
        return;
    }
    let seq = a[0] == "seq";
    let a = if seq { &a[1..] } else { &a[..] };
    let n = |i: usize| a[i].parse::<f32>().unwrap();
    let (w, h) = (n(0) as i32, n(1) as i32);
    unsafe {
        let gpd: unsafe extern "C" fn(u32, *mut c_void, *const i32) -> *mut c_void = std::mem::transmute(eglGetProcAddress(b"eglGetPlatformDisplayEXT\0".as_ptr()));
        let nul = std::ptr::null_mut();
        let d = gpd(0x31DD, nul, std::ptr::null());
        eglInitialize(d, nul as _, nul as _);
        eglBindAPI(0x30A2);
        let (mut c, mut m) = (nul, 0);
        eglChooseConfig(d, [0x3033, 1, 0x3040, 8, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3038].as_ptr(), &mut c, 1, &mut m);
        let ctx = eglCreateContext(d, c, nul, [0x3098, 3, 0x30FB, 3, 0x3038].as_ptr());
        let s = eglCreatePbufferSurface(d, c, [0x3057, w, 0x3056, h, 0x3038].as_ptr());
        assert!(eglMakeCurrent(d, s, s, ctx) != 0, "no EGL context");
        let gl = engine::Gl::load(get);
        let rp: unsafe extern "system" fn(i32, i32, i32, i32, u32, u32, *mut u8) = std::mem::transmute(get(b"glReadPixels\0".as_ptr()));
        let text = std::fs::read("/tmp/text.raw").unwrap_or(vec![0; 2048 * 1024]);
        let mut log = [0u8; 2048];
        let mut e = match engine::Engine::new(gl, w, h, text.as_ptr(), &mut log, &mut |_, _| {}) { Some(e) => e, None => panic!("{}", String::from_utf8_lossy(&log)) };
        e.scale = n(2);
        let mut px = vec![0u8; (w * h * 3) as usize];
        let mut grab = |e: &engine::Engine| {
            (e.gl.Finish)();
            rp(0, 0, w, h, 0x1907, 0x1401, px.as_mut_ptr());
            let r = (w * 3) as usize;
            let mut o = Vec::with_capacity(px.len());
            for y in (0..h as usize).rev() { o.extend_from_slice(&px[y * r..(y + 1) * r]); }
            o
        };
        if seq {
            let (fps, t0, t1) = (n(3), n(4), n(5));
            let mut so = std::io::stdout().lock();
            let mut i = 0;
            while t0 + i as f32 / fps < t1 { e.draw(t0 + i as f32 / fps, 1.0 / fps); so.write_all(&grab(&e)).unwrap(); i += 1; }
        } else {
            for t in &a[5..] {
                let t: f32 = t.parse().unwrap();
                let clock = std::time::Instant::now();
                let warm = n(3) as i32;
                for k in 0..warm { e.draw(t - (warm - 1 - k) as f32 / 60.0, 1.0 / 60.0); (e.gl.Finish)(); }
                let o = grab(&e);
                let mut f = std::fs::File::create(format!("{}/{:06.2}.ppm", a[4], t)).unwrap();
                write!(f, "P6 {w} {h} 255\n").unwrap();
                f.write_all(&o).unwrap();
                eprintln!("t={t} {:?}", clock.elapsed());
            }
        }
    }
}
