//! Shrinks the shader (comments, whitespace) and sets linker flags for a tiny exe.
use std::{env, fs, path::Path};

fn minify(src: &str) -> String {
    let mut out = String::new();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    for line in src.lines() {
        let line = line.split("//").next().unwrap().trim();
        if line.is_empty() { continue; }
        if line.starts_with('#') {
            if !out.is_empty() && !out.ends_with('\n') { out.push('\n'); }
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let mut prev = out.chars().last().unwrap_or('\n');
        let mut gap = word(prev);
        for c in line.chars() {
            if c.is_whitespace() { gap = true; continue; }
            if gap && ((word(prev) && word(c)) || (prev == c && (c == '+' || c == '-'))) { out.push(' '); }
            gap = false;
            out.push(c);
            prev = c;
        }
    }
    out
}

struct Bits { out: Vec<u8>, n: u32 }
impl Bits {
    fn put(&mut self, v: u32, bits: u32) {
        for i in (0..bits).rev() {
            if self.n % 8 == 0 { self.out.push(0); }
            *self.out.last_mut().unwrap() |= ((v >> i & 1) as u8) << (7 - self.n % 8);
            self.n += 1;
        }
    }
    /// Elias gamma, v >= 1
    fn gamma(&mut self, v: u32) { let b = 31 - v.leading_zeros(); self.put(0, b); self.put(v, b + 1); }
}
fn gamma_len(v: u32) -> u32 { 2 * (31 - v.leading_zeros()) + 1 }

/// LZ77 with an optimal parse. Token: 0 + 7-bit literal, or 1 + gamma(len-2) + gamma(high offset) + 5 low bits.
/// The unpacker is a dozen lines in engine.rs.
fn pack(s: &[u8]) -> Vec<u8> {
    let n = s.len();
    let mut cost = vec![u32::MAX; n + 1];
    let mut best = vec![(0usize, 0usize); n];
    cost[n] = 0;
    for i in (0..n).rev() {
        cost[i] = cost[i + 1] + 8;
        let mut seen = 2;
        for o in 1..=i {
            let mut l = 0;
            while i + l < n && s[i + l] == s[i + l - o] { l += 1; }
            if l <= seen { continue; }
            for k in seen + 1..=l {
                let c = 1 + gamma_len(k as u32 - 2) + gamma_len((o as u32 >> 5) + 1) + 5 + cost[i + k];
                if c < cost[i] { cost[i] = c; best[i] = (k, o); }
            }
            seen = l;
        }
    }
    let mut b = Bits { out: vec![], n: 0 };
    let mut i = 0;
    while i < n {
        let (l, o) = best[i];
        if l == 0 { b.put(0, 1); b.put(s[i] as u32, 7); i += 1; } else {
            b.put(1, 1); b.gamma(l as u32 - 2); b.gamma((o as u32 >> 5) + 1); b.put(o as u32 & 31, 5); i += l;
        }
    }
    b.out
}

fn main() {
    println!("cargo:rerun-if-changed=src/shader.glsl");
    println!("cargo:rerun-if-changed=build.rs");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("shader.min.glsl");
    let text = minify(&fs::read_to_string("src/shader.glsl").unwrap());
    assert!(text.is_ascii());
    fs::write(&out, &text).unwrap();
    let packed = out.with_extension("lz");
    fs::write(&packed, pack(text.as_bytes())).unwrap();
    println!("cargo:rustc-env=SHADER_LZ={}", packed.display());
    println!("cargo:rustc-env=SHADER_LEN={}", text.len());

    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let args: &[&str] = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
            &["/ENTRY:entry", "/SUBSYSTEM:WINDOWS", "/NODEFAULTLIB", "/MANIFEST:NO", "/DEBUG:NONE", "/OPT:REF", "/OPT:ICF"]
        } else {
            &["-nostartfiles", "-nostdlib", "-Wl,-e,entry", "-Wl,--subsystem,windows", "-Wl,--gc-sections", "-Wl,--build-id=none", "-s"]
        };
        for a in args { println!("cargo:rustc-link-arg-bins={a}"); }
    }
}
