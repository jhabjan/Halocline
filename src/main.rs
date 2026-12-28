//! HALOCLINE, a 64k intro in Rust by HABJAN. No std, no C runtime, no assets: only what is in these files.
#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![allow(clippy::missing_safety_doc)]

mod engine;
mod math;
mod synth;
mod timeline;

use core::arch::{asm, global_asm};
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null, null_mut};
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
use engine::{Engine, Gl};
use math::*;

type H = *mut c_void;
type P = *const c_void;

#[repr(C)]
struct WndClass { style: u32, proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize, cls: i32, wnd: i32, inst: H, icon: H, cursor: H, brush: H, menu: P, name: *const u8 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Msg { hwnd: H, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32 }
#[repr(C)]
struct Rect { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)]
struct Pfd { size: u16, ver: u16, flags: u32, kind: u8, color: u8, z: [u8; 14], depth: u8, stencil: u8, aux: u8, layer: u8, res: u8, m: [u32; 3] }
#[repr(C)]
struct Bmi { size: u32, w: i32, h: i32, planes: u16, bits: u16, comp: u32, z: [u32; 5], pal: u32 }
#[repr(C)]
struct WaveFmt { tag: u16, ch: u16, rate: u32, bps: u32, align: u16, bits: u16, extra: u16 }
#[repr(C)]
struct WaveHdr { data: *mut i16, len: u32, rec: u32, user: usize, flags: u32, loops: u32, next: usize, res: usize }
#[repr(C)]
struct MmTime { kind: u32, v: u32, pad: u32 }

#[link(name = "kernel32")]
extern "system" {
    fn ExitProcess(c: u32) -> !;
    fn VirtualAlloc(a: P, n: usize, t: u32, p: u32) -> H;
    fn CreateThread(a: P, s: usize, f: unsafe extern "system" fn(H) -> u32, p: H, fl: u32, id: *mut u32) -> H;
    fn QueryPerformanceCounter(v: *mut i64) -> i32;
    fn QueryPerformanceFrequency(v: *mut i64) -> i32;
    fn GetProcAddress(m: H, n: *const u8) -> P;
    fn GetModuleHandleA(n: *const u8) -> H;
    fn SetThreadExecutionState(f: u32) -> u32;
    fn Sleep(ms: u32);
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxA(h: H, t: *const u8, c: *const u8, f: u32) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn RegisterClassA(c: *const WndClass) -> u16;
    fn CreateWindowExA(ex: u32, c: *const u8, n: *const u8, s: u32, x: i32, y: i32, w: i32, h: i32, p: H, m: H, i: H, l: P) -> H;
    fn DefWindowProcA(h: H, m: u32, w: usize, l: isize) -> isize;
    fn PeekMessageA(m: *mut Msg, h: H, a: u32, b: u32, r: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageA(m: *const Msg) -> isize;
    fn AdjustWindowRect(r: *mut Rect, s: u32, m: i32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn GetDC(h: H) -> H;
    fn SetCursor(c: H) -> H;
    fn SetForegroundWindow(h: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(d: H, p: *const Pfd) -> i32;
    fn SetPixelFormat(d: H, f: i32, p: *const Pfd) -> i32;
    fn SwapBuffers(d: H) -> i32;
    fn CreateCompatibleDC(d: H) -> H;
    fn CreateDIBSection(d: H, b: *const Bmi, u: u32, bits: *mut *mut u8, s: H, o: u32) -> H;
    fn SelectObject(d: H, o: H) -> H;
    fn CreateFontA(h: i32, w: i32, e: i32, o: i32, wt: i32, i: u32, u: u32, s: u32, c: u32, op: u32, cp: u32, q: u32, pf: u32, n: *const u8) -> H;
    fn SetTextColor(d: H, c: u32) -> u32;
    fn SetBkMode(d: H, m: i32) -> i32;
    fn SetTextAlign(d: H, a: u32) -> u32;
    fn SetTextCharacterExtra(d: H, e: i32) -> i32;
    fn TextOutA(d: H, x: i32, y: i32, s: *const u8, n: i32) -> i32;
    fn GdiFlush() -> i32;
}
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(d: H) -> H;
    fn wglMakeCurrent(d: H, c: H) -> i32;
    fn wglGetProcAddress(n: *const u8) -> P;
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(h: *mut H, d: u32, f: *const WaveFmt, c: usize, i: usize, fl: u32) -> u32;
    fn waveOutPrepareHeader(h: H, w: *mut WaveHdr, n: u32) -> u32;
    fn waveOutWrite(h: H, w: *mut WaveHdr, n: u32) -> u32;
    fn waveOutGetPosition(h: H, t: *mut MmTime, n: u32) -> u32;
}

// ask laptops with two GPUs for the fast one
#[no_mangle]
#[used]
pub static NvOptimusEnablement: u32 = 1;
#[no_mangle]
#[used]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;
global_asm!(".section .drectve,\"yn\"", ".ascii \" -export:NvOptimusEnablement,data -export:AmdPowerXpressRequestHighPerformance,data\"", ".text");

#[no_mangle]
#[used]
pub static _fltused: i32 = 0;
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    asm!("rep movsb", inout("rcx") n => _, inout("rdi") d => _, inout("rsi") s => _, options(nostack, preserves_flags));
    d
}
#[no_mangle]
pub unsafe extern "C" fn memmove(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    if (d as usize) <= s as usize || d as usize >= s as usize + n { return memcpy(d, s, n); }
    asm!("std", "rep movsb", "cld", inout("rcx") n => _, inout("rdi") d.wrapping_add(n).wrapping_sub(1) => _, inout("rsi") s.wrapping_add(n).wrapping_sub(1) => _, options(nostack));
    d
}
#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut u8, c: i32, n: usize) -> *mut u8 {
    asm!("rep stosb", inout("rcx") n => _, inout("rdi") d => _, in("al") c as u8, options(nostack, preserves_flags));
    d
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { ExitProcess(3) } }

static PROGRESS: AtomicI32 = AtomicI32::new(0);
static mut PCM: *mut i16 = null_mut();
static mut LOG: [u8; 2048] = [0; 2048];
static mut HDR: WaveHdr = WaveHdr { data: null_mut(), len: 0, rec: 0, user: 0, flags: 0, loops: 0, next: 0, res: 0 };
static mut FULL: bool = true;

unsafe extern "system" fn composer(_: H) -> u32 {
    let work = VirtualAlloc(null(), synth::WORK * 4, 0x3000, 4) as *mut f32;
    if work.is_null() { ExitProcess(2) }
    synth::render(core::slice::from_raw_parts_mut(PCM, synth::SAMPLES * 2), core::slice::from_raw_parts_mut(work, synth::WORK), &mut |p| PROGRESS.store(p, Relaxed));
    0
}

unsafe extern "system" fn wndproc(h: H, m: u32, w: usize, l: isize) -> isize {
    match m {
        0x0010 | 0x0002 => ExitProcess(0),                                  // close, destroy
        0x0100 if w == 0x1B => ExitProcess(0),                              // Esc
        0x0112 if w & 0xFFF0 == 0xF140 || w & 0xFFF0 == 0xF170 => 0,        // screensaver, monitor sleep
        0x0020 if FULL || l & 0xFFFF != 1 => { if FULL { SetCursor(null_mut()); 1 } else { DefWindowProcA(h, m, w, l) } }
        _ => DefWindowProcA(h, m, w, l),
    }
}
unsafe fn pump() {
    let mut m = Msg { hwnd: null_mut(), msg: 0, w: 0, l: 0, time: 0, x: 0, y: 0 };
    while PeekMessageA(&mut m, null_mut(), 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageA(&m); }
}
unsafe fn get_proc(n: *const u8) -> P {
    let p = wglGetProcAddress(n);
    if (p as usize).wrapping_add(1) > 4 { return p; }
    GetProcAddress(GetModuleHandleA(b"opengl32\0".as_ptr()), n)
}
unsafe fn seconds() -> f64 {
    let (mut a, mut f) = (0i64, 1i64);
    QueryPerformanceCounter(&mut a);
    QueryPerformanceFrequency(&mut f);
    a as f64 / f as f64
}
unsafe fn titles() -> *const u8 {
    const W: usize = 2048;
    const N: usize = 1024;
    let dc = CreateCompatibleDC(null_mut());
    let b = Bmi { size: 40, w: W as i32, h: -(N as i32), planes: 1, bits: 32, comp: 0, z: [0; 5], pal: 0 };
    let mut bits: *mut u8 = null_mut();
    SelectObject(dc, CreateDIBSection(dc, &b, 0, &mut bits, null_mut(), 0));
    let out = VirtualAlloc(null(), W * N, 0x3000, 4) as *mut u8;
    if bits.is_null() || out.is_null() { return out; }
    SetTextColor(dc, 0xFFFFFF);
    SetBkMode(dc, 1);
    SetTextAlign(dc, 6);
    for (h, y, gap, s) in [(150, 180, 62, &b"HALOCLINE"[..]), (76, 720, 14, &b"64 kilobytes of rust by HABJAN"[..])] {
        SelectObject(dc, CreateFontA(-h, 0, 0, 0, 300, 0, 0, 0, 0, 0, 0, 4, 0, b"Segoe UI Light\0".as_ptr()));
        SetTextCharacterExtra(dc, gap);
        TextOutA(dc, W as i32 / 2 + gap / 2, y, s.as_ptr(), s.len() as i32);
    }
    GdiFlush();
    for i in 0..W * N { *out.add(i) = *bits.add(i * 4 + 1); }
    out
}
/// a hairline progress bar on black
unsafe fn bar(g: &Gl, dc: H, w: i32, h: i32, k: f32) {
    pump();
    (g.BindFramebuffer)(0x8D40, 0);
    (g.Viewport)(0, 0, w, h);
    (g.ClearColor)(0.0, 0.0, 0.0, 1.0);
    (g.Clear)(0x4000);
    (g.Enable)(0x0C11);
    let (bw, y) = (w / 5, h / 2);
    for (x, c) in [(bw, 0.07), ((bw as f32 * k) as i32, 0.75)] {
        (g.Scissor)((w - bw) / 2, y, x, if h > 1400 { 3 } else { 2 });
        (g.ClearColor)(c, c, c, 1.0);
        (g.Clear)(0x4000);
    }
    (g.Disable)(0x0C11);
    SwapBuffers(dc);
}
fn fail(msg: *const u8) -> ! {
    unsafe {
        MessageBoxA(null_mut(), msg, b"HALOCLINE\0".as_ptr(), 0x10);
        ExitProcess(1)
    }
}

#[no_mangle]
pub unsafe extern "C" fn entry() -> ! {
    SetProcessDPIAware();
    let pick = MessageBoxA(null_mut(), b"Run fullscreen?\n\nYes = fullscreen     No = window     Esc quits at any time\n\nBest in the dark, with headphones.\0".as_ptr(), b"HALOCLINE\0".as_ptr(), 0x23);
    if pick == 2 { ExitProcess(0) }
    FULL = pick == 6;
    let (sw, sh) = (GetSystemMetrics(0), GetSystemMetrics(1));
    let (mut w, mut h) = (sw, sh);
    let cls = WndClass { style: 0x23, proc_: wndproc, cls: 0, wnd: 0, inst: GetModuleHandleA(null()), icon: null_mut(), cursor: null_mut(), brush: null_mut(), menu: null(), name: b"halocline\0".as_ptr() };
    RegisterClassA(&cls);
    let hwnd = if FULL {
        CreateWindowExA(8, cls.name, cls.name, 0x9000_0000, 0, 0, w, h, null_mut(), null_mut(), cls.inst, null())
    } else {
        w = min(1280.0, sw as f32 * 0.8) as i32;
        h = (w as f32 / 2.39) as i32;
        let mut r = Rect { l: 0, t: 0, r: w, b: h };
        AdjustWindowRect(&mut r, 0x10CA_0000, 0);
        CreateWindowExA(0, cls.name, cls.name, 0x10CA_0000, (sw - w) / 2, (sh - h) / 2, r.r - r.l, r.b - r.t, null_mut(), null_mut(), cls.inst, null())
    };
    SetForegroundWindow(hwnd);
    SetThreadExecutionState(0x8000_0003);

    let dc = GetDC(hwnd);
    let pfd = Pfd { size: 40, ver: 1, flags: 0x25, kind: 0, color: 32, z: [0; 14], depth: 0, stencil: 0, aux: 0, layer: 0, res: 0, m: [0; 3] };
    SetPixelFormat(dc, ChoosePixelFormat(dc, &pfd), &pfd);
    if wglMakeCurrent(dc, wglCreateContext(dc)) == 0 || get_proc(b"glGenVertexArrays\0".as_ptr()).is_null() {
        fail(b"This needs a graphics driver with OpenGL 3.3 or newer.\0".as_ptr())
    }
    let swap = wglGetProcAddress(b"wglSwapIntervalEXT\0".as_ptr());
    if !swap.is_null() { core::mem::transmute::<P, unsafe extern "system" fn(i32) -> i32>(swap)(1); }

    // compose on one core while the driver chews on the shaders
    PCM = VirtualAlloc(null(), synth::SAMPLES * 4, 0x3000, 4) as *mut i16;
    if PCM.is_null() { fail(b"Out of memory.\0".as_ptr()) }
    CreateThread(null(), 1 << 20, composer, null_mut(), 0, null_mut());
    let load = |g: &Gl, i: i32| unsafe { bar(g, dc, w, h, (i + PROGRESS.load(Relaxed) * 2) as f32 / 18.0) };
    let mut e = match Engine::new(Gl::load(get_proc), w, h, titles(), &mut *addr_of_mut!(LOG), &mut |g, i| load(g, i)) {
        Some(e) => e,
        None => fail(addr_of!(LOG) as *const u8),
    };
    // find a comfortable internal resolution on one of the heavier shots
    for i in 0..10 {
        load(&e.gl, 7);
        let a = seconds();
        e.draw(44.0, 0.016);
        (e.gl.Finish)();
        let ms = (seconds() - a) as f32 * 1000.0;
        if i > 2 { e.scale = min(max(e.scale * min(max(sqrt(12.0 / max(ms, 0.5)), 0.6), 1.25), 0.3), 1.0); }
    }
    while PROGRESS.load(Relaxed) < 5 { load(&e.gl, 8); Sleep(10); }

    let mut wo = null_mut();
    let fmt = WaveFmt { tag: 1, ch: 2, rate: synth::RATE as u32, bps: synth::RATE as u32 * 4, align: 4, bits: 16, extra: 0 };
    let hdr = addr_of_mut!(HDR);
    (*hdr).data = PCM;
    (*hdr).len = synth::SAMPLES as u32 * 4;
    let hs = core::mem::size_of::<WaveHdr>() as u32;
    let sound = waveOutOpen(&mut wo, u32::MAX, &fmt, 0, 0, 0) == 0 && waveOutPrepareHeader(wo, hdr, hs) == 0 && waveOutWrite(wo, hdr, hs) == 0;

    let start = seconds();
    let (mut t, mut last, mut off) = (0.0f32, 0.0f32, 0.0f32);
    while t < timeline::LENGTH {
        pump();
        // picture follows the sound card, smoothed by the system timer
        let now = (seconds() - start) as f32;
        if sound {
            let mut mt = MmTime { kind: 2, v: 0, pad: 0 };
            if waveOutGetPosition(wo, &mut mt, 12) == 0 && mt.kind == 2 {
                let err = mt.v as f32 / synth::RATE as f32 - (now + off);
                off += if abs(err) > 0.15 { err } else { err * 0.05 };
            }
        }
        t = max(now + off, last);
        let a = seconds();
        e.draw(t, max(t - last, 0.001));
        (e.gl.Finish)();
        let ms = (seconds() - a) as f32 * 1000.0;
        if ms > 14.5 { e.scale = max(e.scale * 0.96, 0.3); } else if ms < 10.0 { e.scale = min(e.scale * 1.01, 1.0); }
        SwapBuffers(dc);
        last = t;
    }
    ExitProcess(0)
}
