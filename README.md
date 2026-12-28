<div align="center">

# HALOCLINE

**A two-minute real-time film in a 64,000-byte Windows program, written in Rust by HABJAN with the help of AI (Opus 5.6, Medium).**

<a href="http://beegoesmoo.co.uk/halocline/intro.html"><img src="docs/cover.jpg" width="100%" alt="A hooded boatman before a glowing spiked sphere in a flooded concrete hall"></a>

[![Watch in your browser](https://img.shields.io/badge/Watch-in_your_browser-ffb066?style=for-the-badge&labelColor=1f1b33)](http://beegoesmoo.co.uk/halocline/intro.html)
[![Download the .exe, 64 KB](https://img.shields.io/badge/Download-.exe_(64_KB)-ffb066?style=for-the-badge&labelColor=1f1b33)](https://github.com/jhabjan/Halocline/releases/latest/download/halocline.exe)
[![How it works](https://img.shields.io/badge/Read-how_it_works-ffb066?style=for-the-badge&labelColor=1f1b33)](http://beegoesmoo.co.uk/halocline/how-it-works.html)

*Before dawn, a boatman with a lantern crosses the sea to a drowned concrete temple and wakes the sun.*

</div>

Halocline is modelled on the 64 KB intros of the [demoscene](https://en.wikipedia.org/wiki/Demoscene), where a whole audiovisual show has to fit in 65,536 bytes. There is no video, 3D model, photo or recording inside. **Every picture and every note is calculated on your machine.**

<table>
  <tr>
    <td width="50%"><img src="docs/boatman.jpg" width="100%" alt="The boatman"></td>
    <td width="50%"><img src="docs/portal.jpg" width="100%" alt="The portal"></td>
  </tr>
  <tr>
    <td><img src="docs/eclipse.jpg" width="100%" alt="Eclipse"></td>
    <td><img src="docs/sphere.jpg" width="100%" alt="The sphere stirs"></td>
  </tr>
  <tr>
    <td><img src="docs/dawn.jpg" width="100%" alt="Dawn through the temple"></td>
    <td><img src="docs/temple.jpg" width="100%" alt="The temple from above"></td>
  </tr>
</table>

## Run it

### Windows

Download [halocline.exe](https://github.com/jhabjan/Halocline/releases/latest/download/halocline.exe) and start it, then choose Yes for fullscreen or No for a window. <kbd>Esc</kbd> quits. You need 64-bit Windows and a graphics driver with OpenGL 3.3 or newer.

> [!NOTE]
> The file isn't signed, so Windows may ask you to confirm: *More info*, then *Run anyway*.

### Browser

Open the [web version](http://beegoesmoo.co.uk/halocline/intro.html). You need WebGL 2, and a computer with a real graphics card is best. The first start can take a minute while your graphics driver compiles the shaders.

<kbd>Space</kbd> pauses, <kbd>M</kbd> mutes, <kbd>F</kbd> is fullscreen.

Both versions adjust their resolution to your graphics card to stay smooth.

## What's inside

| | |
|---|---|
| **Picture** | Seven shader passes. The temple, boat and sphere are distance functions drawn by ray marching, with a 60-wave sea, a scattering atmosphere, volumetric fog, shadows, one bounce of indirect light, reflections, temporal anti-aliasing, depth of field and film grading. |
| **Sound** | A synthesiser and score, rendered to memory at start-up. 96 BPM, with every cut on a bar line. |
| **Size** | No standard library, no C runtime, no dependencies and no executable packer. The shader is minified and LZ-packed at build time, from 25,567 to 11,697 bytes. |

The [illustrated explanation](http://beegoesmoo.co.uk/halocline/how-it-works.html) goes through each part, with things to try.

## Build it

<details>
<summary><b>Windows .exe</b></summary>

Install [Rust](https://rustup.rs), then on Windows:

```sh
cargo build --release
```

The result is `target/release/halocline.exe`. The exact size depends on the compiler: with Rust 1.91, the GNU target gives 64,000 bytes. Use the release profile, because debug builds aren't supported.

</details>

<details>
<summary><b>Web version</b></summary>

You need [Rust](https://rustup.rs) and Python 3.

```sh
rustup target add wasm32-unknown-unknown
rustc --edition 2021 --crate-type cdylib --target wasm32-unknown-unknown -C opt-level=s -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols web/lib.rs -o halocline_web.wasm
python web/build.py halocline_web.wasm web/intro.html
```

`intro.html` is one self-contained file that you can put on any web server.

</details>

## Files

| File | What it does |
|---|---|
| [`src/shader.glsl`](src/shader.glsl) | Everything you see: noise, sea, sky, light map, scene, smoothing, film look |
| [`src/timeline.rs`](src/timeline.rs) | The edit: camera moves, light, fog and story for each shot |
| [`src/synth.rs`](src/synth.rs) | The score and the synthesiser |
| [`src/engine.rs`](src/engine.rs) | OpenGL passes and the shader unpacker |
| [`src/math.rs`](src/math.rs) | Small maths library |
| [`src/main.rs`](src/main.rs) | Window, sound output, loading bar and titles |
| [`build.rs`](build.rs) | Minifies and packs the shader, sets linker options |
| [`web/lib.rs`](web/lib.rs), [`web/page.html`](web/page.html), [`web/build.py`](web/build.py) | The browser version |
| [`web/how-it-works.html`](web/how-it-works.html) | The illustrated explanation |
| [`examples/preview.rs`](examples/preview.rs) | Renders stills, frames and a WAV without a window (Linux, EGL) |

<div align="center">
<br>

**Halocline by HABJAN**

![Number of visits to this page](https://hits.sh/github.com/jhabjan/Halocline.svg?label=visits&color=ffb066&labelColor=1f1b33&style=flat-square)

</div>
