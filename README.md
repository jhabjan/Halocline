# Halocline

**A two-minute real-time film in a 64,000-byte Windows program, written in Rust by HABJAN.**

![A hooded boatman before a glowing spiked sphere in a flooded concrete hall](docs/cover.jpg)

**[Watch it in your browser](http://beegoesmoo.co.uk/halocline/intro.html)** · **[How it works](http://beegoesmoo.co.uk/halocline/how-it-works.html)** · **[Download the .exe](https://github.com/jhabjan/Halocline/releases/latest/download/halocline.exe)** (64 KB)

Before dawn, a boatman with a lantern crosses the sea to a drowned concrete temple and wakes the sun.

Halocline is modelled on the 64 KB intros of the [demoscene](https://en.wikipedia.org/wiki/Demoscene), where a whole audiovisual show has to fit in 65,536 bytes. There is no video, 3D model, photo or recording inside. Every picture and every note is calculated on your machine.

| | |
|---|---|
| ![The boatman](docs/boatman.jpg) | ![The portal](docs/portal.jpg) |
| ![Eclipse](docs/eclipse.jpg) | ![The sphere stirs](docs/sphere.jpg) |
| ![Dawn through the temple](docs/dawn.jpg) | ![The temple from above](docs/temple.jpg) |

## Run it

**Windows:** download [halocline.exe](https://github.com/jhabjan/Halocline/releases/latest/download/halocline.exe) and start it, then choose Yes for fullscreen or No for a window. Esc quits. You need 64-bit Windows and a graphics driver with OpenGL 3.3 or newer. The file isn't signed, so Windows may ask you to confirm: *More info*, then *Run anyway*.

**Browser:** open the [web version](http://beegoesmoo.co.uk/halocline/intro.html). You need WebGL 2, and a computer with a real graphics card is best. The first start can take a minute while your graphics driver compiles the shaders. Keys: Space pauses, M mutes, F is fullscreen.

Both versions adjust their resolution to your graphics card to stay smooth.

## What's inside

- **Picture:** seven shader passes. The temple, boat and sphere are distance functions drawn by ray marching, with a 60-wave sea, a scattering atmosphere, volumetric fog, shadows, one bounce of indirect light, reflections, temporal anti-aliasing, depth of field and film grading.
- **Sound:** a synthesiser and score, rendered to memory at start-up. 96 BPM, with every cut on a bar line.
- **Size:** no standard library, no C runtime, no dependencies and no executable packer. The shader is minified and LZ-packed at build time, from 25,567 to 11,697 bytes.

The [illustrated explanation](http://beegoesmoo.co.uk/halocline/how-it-works.html) goes through each part, with things to try.

## Build the .exe

Install [Rust](https://rustup.rs), then on Windows:

```
cargo build --release
```

The result is `target/release/halocline.exe`. The exact size depends on the compiler: with Rust 1.91, the GNU target gives 64,000 bytes. Use the release profile, because debug builds aren't supported.

## Build the web version

You also need Python 3.

```
rustup target add wasm32-unknown-unknown
rustc --edition 2021 --crate-type cdylib --target wasm32-unknown-unknown -C opt-level=s -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols web/lib.rs -o halocline_web.wasm
python web/build.py halocline_web.wasm web/intro.html
```

`intro.html` is one self-contained file that you can put on any web server.

## Files

| File | What it does |
|---|---|
| `src/shader.glsl` | Everything you see: noise, sea, sky, light map, scene, smoothing, film look |
| `src/timeline.rs` | The edit: camera moves, light, fog and story for each shot |
| `src/synth.rs` | The score and the synthesiser |
| `src/engine.rs` | OpenGL passes and the shader unpacker |
| `src/math.rs` | Small maths library |
| `src/main.rs` | Window, sound output, loading bar and titles |
| `build.rs` | Minifies and packs the shader, sets linker options |
| `web/lib.rs`, `web/page.html`, `web/build.py` | The browser version |
| `web/how-it-works.html` | The illustrated explanation |
| `examples/preview.rs` | Renders stills, frames and a WAV without a window (Linux, EGL) |

## Credits

Halocline by HABJAN.
