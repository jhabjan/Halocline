//! OpenGL side. Works with any `get_proc(name)`, so the preview tool runs exactly the same code as the exe.
use crate::math::max;
use crate::timeline::{frame, shot_at};
use core::ffi::c_void;
use core::mem::transmute;
use core::ptr::{addr_of, addr_of_mut};

type P = *const c_void;
macro_rules! gl {
    ($($n:ident($($a:ty),*) $(-> $r:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Gl { $(pub $n: unsafe extern "system" fn($($a),*) $(-> $r)?,)* }
        impl Gl {
            pub unsafe fn load(get: unsafe fn(*const u8) -> P) -> Gl { unsafe {
                Gl { $($n: transmute::<P, unsafe extern "system" fn($($a),*) $(-> $r)?>(get(concat!("gl", stringify!($n), "\0").as_ptr())),)* }
            } }
        }
    };
}
gl! {
    CreateShader(u32) -> u32;
    ShaderSource(u32, i32, *const *const u8, *const i32);
    CompileShader(u32);
    GetShaderiv(u32, u32, *mut i32);
    GetShaderInfoLog(u32, i32, *mut i32, *mut u8);
    CreateProgram() -> u32;
    AttachShader(u32, u32);
    LinkProgram(u32);
    GetProgramiv(u32, u32, *mut i32);
    GetProgramInfoLog(u32, i32, *mut i32, *mut u8);
    UseProgram(u32);
    GetUniformLocation(u32, *const u8) -> i32;
    Uniform4fv(i32, i32, *const f32);
    Uniform1i(i32, i32);
    GenTextures(i32, *mut u32);
    BindTexture(u32, u32);
    ActiveTexture(u32);
    TexImage2D(u32, i32, i32, i32, i32, i32, u32, u32, P);
    TexParameteri(u32, u32, i32);
    GenerateMipmap(u32);
    GenFramebuffers(i32, *mut u32);
    BindFramebuffer(u32, u32);
    FramebufferTexture2D(u32, u32, u32, u32, i32);
    GenVertexArrays(i32, *mut u32);
    BindVertexArray(u32);
    Viewport(i32, i32, i32, i32);
    Scissor(i32, i32, i32, i32);
    Enable(u32);
    Disable(u32);
    ClearColor(f32, f32, f32, f32);
    Clear(u32);
    DrawArrays(u32, i32, i32);
    Finish();
}

const T2D: u32 = 0x0DE1;
const FBO: u32 = 0x8D40;
static PACKED: &[u8] = include_bytes!(env!("SHADER_LZ"));
const LEN: usize = parse(env!("SHADER_LEN"));
static mut FRAG: [u8; LEN + 1] = [0; LEN + 1];

const fn parse(s: &str) -> usize {
    let (b, mut i, mut v) = (s.as_bytes(), 0, 0);
    while i < b.len() { v = v * 10 + (b[i] - b'0') as usize; i += 1; }
    v
}
/// reverse of `pack` in build.rs
unsafe fn unpack(mut src: *const u8, dst: *mut u8) { unsafe {
    let mut left = 0;
    let mut cur = 0u8;
    let mut bits = |n: u32| { // n = 0 reads an Elias gamma number
        let mut bit = || { if left == 0 { cur = *src; src = src.add(1); left = 8; } left -= 1; (cur >> left & 1) as usize };
        let (mut v, mut n) = (0, n);
        if n == 0 { while bit() == 0 { n += 1; } v = 1; }
        while n > 0 { v = v * 2 + bit(); n -= 1; }
        v
    };
    let mut i = 0;
    while i < LEN {
        if bits(1) == 0 { *dst.add(i) = bits(7) as u8; i += 1; continue; }
        let l = bits(0) + 2;
        let o = (bits(0) - 1) * 32 + bits(5);
        for _ in 0..l { *dst.add(i) = *dst.add(i - o); i += 1; }
    }
} }
static VERT: &[u8] = b"#version 330\nvoid main(){gl_Position=vec4(vec2(gl_VertexID%2,gl_VertexID/2)*4.-1.,0,1);}\0";
const NAMES: [&[u8]; 7] = [b"TN\0", b"TW\0", b"TS\0", b"TL\0", b"TA\0", b"TB\0", b"TT\0"];

pub struct Engine {
    pub gl: Gl,
    prog: [u32; 7],
    loc: [i32; 7],
    /// noise, waves, sky, light map, scene, history A, history B, titles
    tex: [u32; 8],
    fbo: u32,
    out: [i32; 2],
    pic: [i32; 2],
    off: [i32; 2],
    key: [f32; 3],
    shot: usize,
    since: i32,
    no: i32,
    pub scale: f32,
}

impl Engine {
    /// `text` is a 2048x1024 8-bit mask, `log` receives driver messages if a shader fails.
    pub unsafe fn new(gl: Gl, w: i32, h: i32, text: *const u8, log: &mut [u8; 2048], step: &mut dyn FnMut(&Gl, i32)) -> Option<Engine> { unsafe {
        // 2.39:1 picture inside whatever screen we got
        let ph = ((w as f32 / 2.39) as i32 & !1).min(h);
        let pw = w.min((h as f32 * 2.39) as i32);
        let mut e = Engine { gl, prog: [0; 7], loc: [0; 7], tex: [0; 8], fbo: 0, out: [w, h], pic: [pw, ph], off: [(w - pw) / 2, (h - ph) / 2], key: [9.0; 3], shot: 99, since: 0, no: 0, scale: 0.6 };
        unpack(PACKED.as_ptr(), addr_of_mut!(FRAG) as *mut u8);
        let g = &e.gl;
        let mut vao = 0;
        (g.GenVertexArrays)(1, &mut vao);
        (g.BindVertexArray)(vao);
        for i in 0..7 {
            step(g, i as i32);
            let p = (g.CreateProgram)();
            let mut def = *b"#version 330\n#define P 0\n\0";
            def[23] = b'0' + i as u8;
            let fs = [def.as_ptr(), addr_of!(FRAG) as *const u8];
            let vs = [VERT.as_ptr()];
            for (kind, n, src) in [(0x8B31u32, 1, vs.as_ptr()), (0x8B30, 2, fs.as_ptr())] {
                let s = (g.CreateShader)(kind);
                (g.ShaderSource)(s, n, src, core::ptr::null());
                (g.CompileShader)(s);
                let mut ok = 0;
                (g.GetShaderiv)(s, 0x8B81, &mut ok);
                if ok == 0 { (g.GetShaderInfoLog)(s, 2047, core::ptr::null_mut(), log.as_mut_ptr()); return None; }
                (g.AttachShader)(p, s);
            }
            (g.LinkProgram)(p);
            let mut ok = 0;
            (g.GetProgramiv)(p, 0x8B82, &mut ok);
            if ok == 0 { (g.GetProgramInfoLog)(p, 2047, core::ptr::null_mut(), log.as_mut_ptr()); return None; }
            (g.UseProgram)(p);
            for k in 0..7 { (g.Uniform1i)((g.GetUniformLocation)(p, NAMES[k].as_ptr()), k as i32); }
            e.loc[i] = (g.GetUniformLocation)(p, b"U\0".as_ptr());
            e.prog[i] = p;
        }
        (g.GenFramebuffers)(1, &mut e.fbo);
        (g.GenTextures)(8, e.tex.as_mut_ptr());
        // size, repeat, filter (0 nearest, 1 linear, 2 mipmapped)
        let sz = [[512, 512, 1, 2], [512, 512, 1, 2], [384, 192, 2, 2], [1024, 1024, 0, 0], [pw, ph, 0, 0], [pw, ph, 0, 2], [pw, ph, 0, 2], [2048, 1024, 0, 2]];
        for i in 0..8 {
            let s = sz[i];
            (g.BindTexture)(T2D, e.tex[i]);
            let (fi, fo, ty, px) = if i == 7 { (0x8229, 0x1903, 0x1401, text as P) } else if i == 3 { (0x8814, 0x1908, 0x1406, core::ptr::null()) } else { (0x881A, 0x1908, 0x1406, core::ptr::null()) };
            (g.TexImage2D)(T2D, 0, fi, s[0], s[1], 0, fo, ty, px);
            (g.TexParameteri)(T2D, 0x2801, [0x2600, 0x2601, 0x2703][s[3] as usize]);
            (g.TexParameteri)(T2D, 0x2800, if s[3] == 0 { 0x2600 } else { 0x2601 });
            (g.TexParameteri)(T2D, 0x2802, if s[2] > 0 { 0x2901 } else { 0x812F });
            (g.TexParameteri)(T2D, 0x2803, if s[2] == 1 { 0x2901 } else { 0x812F });
            if s[3] == 2 { (g.GenerateMipmap)(T2D); }
        }
        let u = frame(0.0, 0.0, [1.0, 1.0], 0, 0, 1.0);
        e.pass(0, 0, 512, 512, &u);
        Some(e)
    } }

    unsafe fn pass(&self, prog: usize, target: usize, w: i32, h: i32, u: &[[f32; 4]; 20]) { unsafe {
        let g = &self.gl;
        let hist = 5 + (self.no & 1) as usize; // written this frame
        // which texture sits on which unit
        let units = [0, 1, 2, 3, if prog == 6 { hist } else { 4 }, 11 - hist, 7];
        for (k, &t) in units.iter().enumerate() {
            (g.ActiveTexture)(0x84C0 + k as u32);
            (g.BindTexture)(T2D, if t == target { 0 } else { self.tex[t] });
        }
        if target < 8 {
            (g.BindFramebuffer)(FBO, self.fbo);
            (g.FramebufferTexture2D)(FBO, 0x8CE0, T2D, self.tex[target], 0);
        } else { (g.BindFramebuffer)(FBO, 0); }
        (g.Viewport)(0, 0, w, h);
        (g.UseProgram)(self.prog[prog]);
        (g.Uniform4fv)(self.loc[prog], 20, u.as_ptr() as *const f32);
        (g.DrawArrays)(4, 0, 3);
        if target != 3 && target != 4 && target < 8 {
            (g.ActiveTexture)(0x84C0);
            (g.BindTexture)(T2D, self.tex[target]);
            (g.GenerateMipmap)(T2D);
        }
    } }

    pub unsafe fn draw(&mut self, t: f32, dt: f32) { unsafe {
        let s = shot_at(t);
        if s != self.shot { self.shot = s; self.since = 0; }
        let [pw, ph] = self.pic;
        // a cut has no history to lean on, so give its first picture a few extra samples
        let extra = if self.since == 0 { 5 } else { 1 };
        for n in 0..extra {
            let mut u = frame(t, dt, [pw as f32, ph as f32], self.since, self.no, self.scale);
            u[18][0] = self.off[0] as f32;
            u[18][1] = self.off[1] as f32;
            if n == 0 {
                self.pass(1, 1, 512, 512, &u);
                self.pass(2, 2, 384, 192, &u);
                let k = [u[5][0], u[5][1], u[5][2]];
                if k != self.key { self.key = k; self.pass(3, 3, 1024, 1024, &u); }
            }
            self.pass(4, 4, max(pw as f32 * self.scale, 1.0) as i32, max(ph as f32 * self.scale, 1.0) as i32, &u);
            self.pass(5, 5 + (self.no & 1) as usize, pw, ph, &u);
            if n == extra - 1 { self.pass(6, 99, self.out[0], self.out[1], &u); }
            self.no += 1;
            self.since += 1;
        }
    } }
}
