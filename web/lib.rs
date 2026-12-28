//! WebAssembly build: the same score, synth and camera code as the exe. The page does WebGL and sound output.
#![no_std]
#[path = "../src/math.rs"] mod math;
#[path = "../src/synth.rs"] mod synth;
#[path = "../src/timeline.rs"] mod timeline;
use core::ptr::addr_of_mut;

#[link(wasm_import_module = "e")]
extern "C" { fn progress(p: i32); }
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { core::arch::wasm32::unreachable() }

static mut UNI: timeline::Uni = [[0.0; 4]; 20];

/// Fills the uniform block for a moment in time, returns its address.
#[no_mangle]
pub unsafe extern "C" fn frame(t: f32, dt: f32, w: f32, h: f32, since: i32, no: i32, scale: f32) -> *const f32 {
    *addr_of_mut!(UNI) = timeline::frame(t, dt, [w, h], since, no, scale);
    addr_of_mut!(UNI) as *const f32
}
#[no_mangle]
pub extern "C" fn shot(t: f32) -> i32 { timeline::shot_at(t) as i32 }
#[no_mangle]
pub extern "C" fn samples() -> i32 { synth::SAMPLES as i32 }

/// Renders the soundtrack, returns the address of interleaved 16-bit stereo (0 = out of memory).
#[no_mangle]
pub unsafe extern "C" fn compose() -> *const i16 {
    let bytes = synth::SAMPLES * 4 + synth::WORK * 4;
    let page = core::arch::wasm32::memory_grow(0, bytes / 65536 + 1);
    if page == usize::MAX { return core::ptr::null(); }
    let pcm = (page * 65536) as *mut i16;
    let work = pcm.add(synth::SAMPLES * 2) as *mut f32;
    synth::render(core::slice::from_raw_parts_mut(pcm, synth::SAMPLES * 2), core::slice::from_raw_parts_mut(work, synth::WORK), &mut |p| progress(p));
    pcm
}
