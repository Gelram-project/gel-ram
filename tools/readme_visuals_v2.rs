// GEL RAM — GEL RAM Noncommercial Reciprocal License 1.0; see LICENSE and NOTICE.
// Required Notice: Copyright (C) 2026 RR — GEL RAM Project (gelram.licensing@gmail.com)
//! The second README's diagrams. All facts come from the parent builder.
//! Animation is illustrative; labels, values and outcomes are always visible.

use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct Facts {
    pub packages: usize,
    pub commitments: usize,
    pub mutants: usize,
    pub exact_runs: usize,
    pub record_bytes: usize,
    pub value_bytes: usize,
    pub mask_bytes: usize,
    pub acknowledged: usize,
    pub kills: usize,
    pub lost: usize,
    pub memory_samples: usize,
    pub memory_operations: usize,
    pub faster_both: usize,
    pub speed_cases: usize,
    /// Dependency → dependent, restricted to the seven documented core parts.
    pub core_edges: Vec<(String, String)>,
    pub toolchain: String,
    pub release: String,
}

pub const NAMES: [&str; 9] = [
    "hero",
    "q8",
    "integrity",
    "restart",
    "architecture",
    "evidence",
    "speed",
    "scope",
    "read-path",
];

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    bg: &'static str,
    paper: &'static str,
    ink: &'static str,
    muted: &'static str,
    line: &'static str,
    blue: &'static str,
    cyan: &'static str,
    silver: &'static str,
    amber: &'static str,
    red: &'static str,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            dark,
            bg: "#06152b",
            paper: "#102947",
            ink: "#edf7ff",
            muted: "#a5bdd8",
            line: "#294d76",
            blue: "#2197ff",
            cyan: "#83d9ff",
            silver: "#c2d2e2",
            amber: "#ffce85",
            red: "#ff8198",
        }
    } else {
        Palette {
            dark,
            bg: "#f0f6ff",
            paper: "#ffffff",
            ink: "#102b4b",
            muted: "#456180",
            line: "#bdd0e9",
            blue: "#0867c5",
            cyan: "#1478a7",
            silver: "#738aa8",
            amber: "#956008",
            red: "#ba244b",
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn number(n: usize) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, c) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as u32;
        let b = chunk.get(1).copied().unwrap_or(0) as u32;
        let c = chunk.get(2).copied().unwrap_or(0) as u32;
        let v = (a << 16) | (b << 8) | c;
        out.push(ALPHABET[((v >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((v >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((v >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(v & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn text(s: &mut String, x: f64, y: f64, size: u32, color: &str, weight: u32, value: &str) {
    writeln!(s, "<text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"{size}\" fill=\"{color}\" font-weight=\"{weight}\">{}</text>", escape(value)).unwrap();
}

fn middle(s: &mut String, x: f64, y: f64, size: u32, color: &str, weight: u32, value: &str) {
    writeln!(s, "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"middle\" font-size=\"{size}\" fill=\"{color}\" font-weight=\"{weight}\">{}</text>", escape(value)).unwrap();
}

fn polygon(s: &mut String, points: &[(f64, f64)], fill: &str, stroke: &str) {
    let points = points
        .iter()
        .map(|(x, y)| format!("{x:.2},{y:.2}"))
        .collect::<Vec<_>>()
        .join(" ");
    writeln!(s, "<polygon points=\"{points}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/>").unwrap();
}

fn begin(title: &str, desc: &str, height: u32, p: Palette, motion: bool) -> String {
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"720\" height=\"{height}\" viewBox=\"0 0 720 {height}\" role=\"img\" aria-labelledby=\"title desc\">\n<title id=\"title\">{}</title>\n<desc id=\"desc\">{} Animation and geometry are illustrative, not execution time or physical memory layout.</desc>\n", escape(title), escape(desc));
    s.push_str("<style>text{font-family:Arial,Helvetica,sans-serif}.flow{stroke-dasharray:9 15;stroke-linecap:round}.thin{stroke-linecap:round}.grid{stroke-linecap:round;fill:none}.spark{fill-opacity:.8}");
    if motion {
        s.push_str(".float-a,.float-b,.float-c{transform-box:fill-box;transform-origin:center}.float-a{animation:floatA 6s ease-in-out infinite}.float-b{animation:floatB 7s ease-in-out infinite}.float-c{animation:floatA 8s ease-in-out -3s infinite}.flow{animation:flow 3.2s linear infinite}.shine{stroke-dasharray:65 700;animation:shine 5s linear infinite}.spark{animation:spark 3.8s ease-in-out infinite}.ring{stroke-dasharray:140 32 18 32;animation:ring 14s linear infinite}.ring-back{stroke-dasharray:80 24 8 24;animation:ring 20s linear reverse infinite}.beam{animation:beam 5s ease-in-out infinite}@keyframes floatA{0%,100%{transform:translateY(0) rotate(0deg)}50%{transform:translateY(-9px) rotate(-2deg)}}@keyframes floatB{0%,100%{transform:translateY(-5px) rotate(1.5deg)}50%{transform:translateY(5px) rotate(-1.5deg)}}@keyframes flow{to{stroke-dashoffset:-96}}@keyframes shine{to{stroke-dashoffset:-765}}@keyframes ring{to{stroke-dashoffset:-888}}@keyframes spark{0%,100%{fill-opacity:.35}50%{fill-opacity:1}}@keyframes beam{0%,100%{opacity:.18}50%{opacity:.52}}@media(prefers-reduced-motion:reduce){.float-a,.float-b,.float-c,.flow,.shine,.spark,.ring,.ring-back,.beam{animation:none!important}.particle{display:none!important}}");
    }
    s.push_str("</style>\n<defs>");
    writeln!(s,"<linearGradient id=\"background\" x1=\"0\" y1=\"0\" x2=\".9\" y2=\"1\"><stop stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient>", p.paper,p.bg).unwrap();
    s.push_str("<linearGradient id=\"blue-top\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop stop-color=\"#b0e9ff\"/><stop offset=\".34\" stop-color=\"#55baff\"/><stop offset=\"1\" stop-color=\"#0755b2\"/></linearGradient><linearGradient id=\"blue-left\"><stop stop-color=\"#0c356b\"/><stop offset=\".6\" stop-color=\"#187bd2\"/><stop offset=\"1\" stop-color=\"#2aa9f7\"/></linearGradient><linearGradient id=\"blue-right\"><stop stop-color=\"#0c62b4\"/><stop offset=\"1\" stop-color=\"#031f4a\"/></linearGradient><linearGradient id=\"silver-top\" x1=\"0\" y1=\"0\" x2=\".8\" y2=\"1\"><stop stop-color=\"#ffffff\"/><stop offset=\".3\" stop-color=\"#ccd9eb\"/><stop offset=\".57\" stop-color=\"#f5faff\"/><stop offset=\"1\" stop-color=\"#647d9d\"/></linearGradient><linearGradient id=\"silver-left\"><stop stop-color=\"#415a77\"/><stop offset=\".7\" stop-color=\"#aabed6\"/><stop offset=\"1\" stop-color=\"#e1eaf4\"/></linearGradient><linearGradient id=\"silver-right\"><stop stop-color=\"#8099b8\"/><stop offset=\"1\" stop-color=\"#344c6b\"/></linearGradient><linearGradient id=\"red-top\"><stop stop-color=\"#ffd1de\"/><stop offset=\"1\" stop-color=\"#d52c60\"/></linearGradient><linearGradient id=\"red-left\"><stop stop-color=\"#701737\"/><stop offset=\"1\" stop-color=\"#de527b\"/></linearGradient><linearGradient id=\"red-right\"><stop stop-color=\"#b32951\"/><stop offset=\"1\" stop-color=\"#55112e\"/></linearGradient><radialGradient id=\"light\"><stop stop-color=\"#52bfff\" stop-opacity=\".6\"/><stop offset=\"1\" stop-color=\"#208fff\" stop-opacity=\"0\"/></radialGradient><linearGradient id=\"beam\" x1=\"0\" y1=\"1\" x2=\"0\" y2=\"0\"><stop stop-color=\"#43baff\" stop-opacity=\".4\"/><stop offset=\"1\" stop-color=\"#43baff\" stop-opacity=\"0\"/></linearGradient>");
    writeln!(s,"<marker id=\"arrow\" markerWidth=\"10\" markerHeight=\"10\" refX=\"8\" refY=\"5\" orient=\"auto\" markerUnits=\"userSpaceOnUse\"><path d=\"M0 0L10 5L0 10Z\" fill=\"{}\"/></marker><clipPath id=\"canvas\"><rect x=\"1\" y=\"1\" width=\"718\" height=\"{}\" rx=\"28\"/></clipPath></defs>",p.cyan,height-2).unwrap();
    writeln!(s,"<rect x=\"1\" y=\"1\" width=\"718\" height=\"{}\" rx=\"28\" fill=\"url(#background)\" stroke=\"{}\"/><g clip-path=\"url(#canvas)\">",height-2,p.line).unwrap();
    let base = height as f64 - 90.0;
    writeln!(s,"<ellipse class=\"beam\" cx=\"360\" cy=\"{base}\" rx=\"340\" ry=\"145\" fill=\"url(#light)\" opacity=\".22\"/>").unwrap();
    for i in -5..=5 {
        let x = 360.0 + i as f64 * 65.0;
        writeln!(
            s,
            "<path class=\"grid\" d=\"M{x:.1} {:.1}L{:.1} {:.1}\" stroke=\"{}\" opacity=\".24\"/>",
            base - 150.0,
            360.0 + i as f64 * 170.0,
            base + 90.0,
            p.line
        )
        .unwrap();
    }
    for i in 0..5 {
        let y = base - 100.0 + i as f64 * 39.0;
        writeln!(
            s,
            "<path class=\"grid\" d=\"M30 {y:.1}H690\" stroke=\"{}\" opacity=\".18\"/>",
            p.line
        )
        .unwrap();
    }
    s
}

fn finish(mut s: String) -> String {
    s.push_str("</g></svg>\n");
    s
}

fn heading(s: &mut String, title: &str, label: &str, p: Palette) {
    text(s, 38.0, 61.0, 38, p.ink, 750, title);
    text(s, 40.0, 99.0, 22, p.muted, 600, label);
}

fn shadow(s: &mut String, x: f64, y: f64, w: f64) {
    writeln!(s,"<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{:.1}\" ry=\"20\" fill=\"#00112a\" opacity=\".16\"/>",w*0.48).unwrap();
}

/// A shaded solid in an oblique projection, not a measured hardware volume.
fn block(s: &mut String, x: f64, y: f64, w: f64, d: f64, h: f64, kind: &str, p: Palette) {
    shadow(s, x, y + d + h + 10.0, w);
    polygon(
        s,
        &[
            (x - w / 2.0, y),
            (x, y + d),
            (x, y + d + h),
            (x - w / 2.0, y + h),
        ],
        &format!("url(#{kind}-left)"),
        p.line,
    );
    polygon(
        s,
        &[
            (x, y + d),
            (x + w / 2.0, y),
            (x + w / 2.0, y + h),
            (x, y + d + h),
        ],
        &format!("url(#{kind}-right)"),
        p.line,
    );
    polygon(
        s,
        &[(x, y - d), (x + w / 2.0, y), (x, y + d), (x - w / 2.0, y)],
        &format!("url(#{kind}-top)"),
        if p.dark { "#b7e8ff" } else { "#8bbde6" },
    );
    writeln!(s,"<path class=\"shine\" d=\"M{:.2} {y:.2}L{x:.2} {:.2}L{:.2} {y:.2}\" fill=\"none\" stroke=\"#fff\" stroke-width=\"3\" opacity=\".8\"/>",x-w/2.0,y-d,x+w/2.0).unwrap();
}

fn cells(s: &mut String, x: f64, y: f64, w: f64, d: f64, n: usize) {
    for row in 0..n {
        for col in 0..n {
            let u = (col as f64 + 0.18) / n as f64;
            let v = (row as f64 + 0.18) / n as f64;
            let z = 0.56 / n as f64;
            let map = |a: f64, b: f64| (x + w / 2.0 * (a - b), y - d + d * (a + b));
            let points = [map(u, v), map(u + z, v), map(u + z, v + z), map(u, v + z)];
            let points = points
                .iter()
                .map(|(a, b)| format!("{a:.2},{b:.2}"))
                .collect::<Vec<_>>()
                .join(" ");
            writeln!(s,"<polygon class=\"spark\" style=\"animation-delay:-{:.2}s\" points=\"{points}\" fill=\"#dff8ff\" stroke=\"#2787c4\" stroke-width=\".5\"/>",(row+col)as f64*0.23).unwrap();
        }
    }
}

fn route(s: &mut String, d: &str, color: &str, motion: bool, arrow: bool) {
    writeln!(s,"<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"9\" opacity=\".1\"/><path class=\"flow\" d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.5\"{}/>",if arrow{" marker-end=\"url(#arrow)\""}else{""}).unwrap();
    if motion {
        for delay in [0.0, -1.4, -2.8] {
            writeln!(s,"<circle class=\"particle\" r=\"4.5\" fill=\"{color}\"><animateMotion dur=\"4.2s\" begin=\"{delay}s\" repeatCount=\"indefinite\" path=\"{d}\"/></circle>").unwrap();
        }
    }
}

fn ring(s: &mut String, x: f64, y: f64, rx: f64, ry: f64, tilt: f64, color: &str, back: bool) {
    writeln!(s,"<ellipse class=\"{}\" cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" transform=\"rotate({tilt} {x} {y})\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" opacity=\"{}\"/>",if back{"ring-back"}else{"ring"},if back{"1.5"}else{"3"},if back{".42"}else{".85"}).unwrap();
}

fn hero(f: &Facts, _p: Palette, motion: bool) -> String {
    // The original project mark is embedded byte-for-byte. Its geometry is never redrawn.
    let p = palette(true);
    let desc=format!("The official blue-and-silver GEL RAM mark from the Gelram-project GitHub profile, reproduced without alteration, floats above an illustrative illuminated plinth. Public memory tools: {}-byte Q8 record, four exact views, {} local packages, Rust {}, release {}. Knowledge encoding and answering remain private. Decorative motion is not a benchmark.",number(f.record_bytes),f.packages,f.toolchain,f.release);
    let mut s = begin("GEL RAM", &desc, 620, p, motion);
    s.push_str("<rect width=\"720\" height=\"620\" fill=\"#04132b\"/><ellipse cx=\"360\" cy=\"360\" rx=\"340\" ry=\"230\" fill=\"url(#light)\" opacity=\".28\"/>");
    middle(&mut s, 360.0, 70.0, 54, p.ink, 800, "GEL RAM");
    middle(
        &mut s,
        360.0,
        106.0,
        23,
        p.muted,
        500,
        "MEMORY · MADE INSPECTABLE",
    );
    ring(&mut s, 360.0, 322.0, 285.0, 105.0, -14.0, p.blue, true);
    ring(&mut s, 360.0, 328.0, 282.0, 95.0, 17.0, p.silver, true);
    s.push_str("<path class=\"beam\" d=\"M220 476L130 174H590L500 476Z\" fill=\"url(#beam)\" opacity=\".24\"/>");
    block(&mut s, 360.0, 484.0, 386.0, 55.0, 23.0, "silver", p);
    block(&mut s, 360.0, 473.0, 358.0, 49.0, 15.0, "blue", p);
    let image = base64(include_bytes!("../media/brand/gel-ram-logo.jpg"));
    // A circular viewport removes only the uniform avatar corners, never the mark.
    s.push_str("<defs><clipPath id=\"brand-viewport\"><circle cx=\"360\" cy=\"302\" r=\"173\"/></clipPath></defs><g class=\"float-a\">");
    writeln!(s,"<image x=\"186\" y=\"128\" width=\"348\" height=\"348\" clip-path=\"url(#brand-viewport)\" xlink:href=\"data:image/jpeg;base64,{image}\"/></g>").unwrap();
    ring(&mut s, 360.0, 380.0, 250.0, 70.0, -9.0, p.cyan, false);
    ring(&mut s, 360.0, 433.0, 211.0, 43.0, 0.0, p.blue, false);
    route(
        &mut s,
        "M114 398C185 450 535 450 606 366",
        p.cyan,
        motion,
        false,
    );
    middle(
        &mut s,
        360.0,
        582.0,
        28,
        p.ink,
        650,
        "One record. Four exact views.",
    );
    finish(s)
}

fn q8(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("One shared Q8 record holds {} value bytes and {} mask bytes, totaling {} bytes. Four lenses illustrate equivalent read views, not four stored memories or parallel processors. The illustration does not demonstrate a speedup.",f.value_bytes,f.mask_bytes,f.record_bytes);
    let mut s = begin("One record. Four views.", &desc, 560, p, motion);
    heading(
        &mut s,
        "One record. Four views.",
        &format!(
            "{} values + {} mask bytes",
            number(f.value_bytes),
            f.mask_bytes
        ),
        p,
    );
    for (x, y) in [
        (148.0, 225.0),
        (572.0, 225.0),
        (148.0, 405.0),
        (572.0, 405.0),
    ] {
        route(
            &mut s,
            &format!("M360 300Q{x} 310 {x} {y}"),
            p.cyan,
            motion,
            true,
        );
    }
    s.push_str("<g class=\"float-a\">");
    block(&mut s, 360.0, 265.0, 245.0, 68.0, 55.0, "blue", p);
    cells(&mut s, 360.0, 265.0, 235.0, 65.0, 6);
    s.push_str("</g>");
    for (i, (x, y)) in [
        (148.0, 225.0),
        (572.0, 225.0),
        (148.0, 405.0),
        (572.0, 405.0),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            s,
            "<g class=\"{}\">",
            if i % 2 == 0 { "float-b" } else { "float-c" }
        )
        .unwrap();
        block(&mut s, x, y, 144.0, 37.0, 11.0, "silver", p);
        ring(&mut s, x, y, 48.0, 23.0, 0.0, p.blue, false);
        s.push_str("</g>");
        middle(
            &mut s,
            x,
            y + 78.0,
            27,
            p.ink,
            700,
            &format!("VIEW {}", i + 1),
        );
    }
    middle(
        &mut s,
        360.0,
        172.0,
        42,
        p.blue,
        750,
        &format!("{} B", number(f.record_bytes)),
    );
    middle(
        &mut s,
        360.0,
        530.0,
        26,
        p.muted,
        500,
        "Shared bytes. No four copies.",
    );
    finish(s)
}

fn integrity(p: Palette, motion: bool) -> String {
    let mut s=begin("Keep the pin. Check the bytes.","A retained SHA-256 pin is used to verify a snapshot and a changed-byte copy. Matching bytes can be accepted; the changed copy is refused under the original pin. This proves integrity, not encryption or source truth. Snapshots and backups are plaintext.",560,p,motion);
    heading(
        &mut s,
        "Keep the pin. Check the bytes.",
        "SHA-256 · ORIGINAL PIN",
        p,
    );
    route(
        &mut s,
        "M165 280C220 200 260 200 315 245",
        p.cyan,
        motion,
        true,
    );
    route(
        &mut s,
        "M555 280C500 200 460 200 405 245",
        p.red,
        motion,
        true,
    );
    for (x, kind) in [(145.0, "blue"), (575.0, "red")] {
        s.push_str("<g class=\"float-b\">");
        block(&mut s, x, 310.0, 165.0, 48.0, 32.0, kind, p);
        cells(&mut s, x, 310.0, 150.0, 42.0, 3);
        s.push_str("</g>");
    }
    block(&mut s, 360.0, 410.0, 214.0, 55.0, 15.0, "silver", p);
    s.push_str("<g class=\"float-a\"><path d=\"M360 166L435 193V270Q435 326 360 370Q285 326 285 270V193Z\" fill=\"url(#blue-right)\" stroke=\"#65c6ff\" stroke-width=\"2\"/><path d=\"M350 156L425 183V260Q425 316 350 360Q275 316 275 260V183Z\" fill=\"url(#silver-top)\" stroke=\"#e9f8ff\" stroke-width=\"2\"/><path d=\"M350 177L406 196V260Q406 301 350 335Q294 301 294 260V196Z\" fill=\"url(#blue-top)\" stroke=\"#b1eaff\"/><path class=\"shine\" d=\"M315 250L340 276L386 222\" fill=\"none\" stroke=\"#f2fcff\" stroke-width=\"12\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></g>");
    middle(&mut s, 145.0, 395.0, 27, p.ink, 600, "MATCH");
    middle(&mut s, 575.0, 395.0, 27, p.ink, 600, "CHANGED");
    middle(&mut s, 145.0, 440.0, 31, p.blue, 800, "ACCEPT");
    middle(&mut s, 575.0, 440.0, 31, p.red, 800, "REFUSE");
    middle(
        &mut s,
        360.0,
        528.0,
        26,
        p.muted,
        500,
        "Integrity ≠ encryption or source truth",
    );
    finish(s)
}

fn restart(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("The recorded Linux process-kill experiment performed {} trials. {} snapshots were acknowledged; {} of them were lost. The four illustrated stages are write, acknowledge, kill the process and reopen. A process kill is not a power cut. Power-cut durability is not established.",f.kills,f.acknowledged,f.lost);
    let mut s = begin("Stop. Reopen. Verify.", &desc, 620, p, motion);
    heading(
        &mut s,
        "Stop. Reopen. Verify.",
        "RECORDED PROCESS-KILL EXPERIMENT",
        p,
    );
    route(&mut s, "M260 213H440", p.cyan, motion, true);
    route(
        &mut s,
        "M590 230C680 230 680 360 590 360",
        p.cyan,
        motion,
        true,
    );
    route(&mut s, "M440 385H260", p.cyan, motion, true);
    for (i, (x, y, label)) in [
        (170.0, 205.0, "WRITE"),
        (540.0, 205.0, "CONFIRM"),
        (540.0, 365.0, "KILL"),
        (170.0, 365.0, "REOPEN"),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            s,
            "<g class=\"{}\">",
            if i % 2 == 0 { "float-a" } else { "float-b" }
        )
        .unwrap();
        block(
            &mut s,
            x,
            y,
            165.0,
            42.0,
            24.0,
            if i == 2 { "red" } else { "blue" },
            p,
        );
        if i == 2 {
            writeln!(s,"<path d=\"M{} {}l28 28m0-28l-28 28\" stroke=\"#fff\" stroke-width=\"6\" stroke-linecap=\"round\"/>",x-14.0,y-14.0).unwrap();
        } else {
            cells(&mut s, x, y, 155.0, 39.0, 3);
        }
        s.push_str("</g>");
        middle(&mut s, x, y + 96.0, 28, p.ink, 700, label);
    }
    middle(
        &mut s,
        360.0,
        535.0,
        46,
        p.blue,
        800,
        &format!("{} / {} lost", f.lost, number(f.acknowledged)),
    );
    middle(
        &mut s,
        360.0,
        585.0,
        25,
        p.muted,
        500,
        &format!("{} process kills · power cut untested", f.kills),
    );
    finish(s)
}

fn architecture(f: &Facts, p: Palette, motion: bool) -> String {
    let mut desc="Seven public memory-core components. Each arrow means dependency to dependent and is read from Cargo.toml: ".to_string();
    for (a, b) in &f.core_edges {
        write!(desc, "{a} to {b}. ").unwrap();
    }
    desc.push_str("gel-phase-quad and gel-physics have no dependencies to the other five within this subset. Shared gel-core and gel-kernel helpers are omitted. Motion is conceptual, not measured data traffic.");
    let mut s = begin("Inside the memory core.", &desc, 620, p, motion);
    heading(
        &mut s,
        "Inside the memory core.",
        "7 PARTS · REAL CARGO DEPENDENCIES",
        p,
    );
    for (a, b) in &f.core_edges {
        let d = match (a.as_str(), b.as_str()) {
            ("gel-orb", "gel-store") => "M310 195Q220 195 145 257",
            ("gel-orb", "gel-reader") => "M410 195Q500 195 575 257",
            ("gel-orb", "gel-structural") => "M338 218Q338 310 232 354",
            ("gel-orb", "gel-history") => "M382 218Q382 310 488 354",
            ("gel-structural", "gel-history") => "M290 382H430",
            _ => panic!("V2 core diagram has no reviewed route for {a} -> {b}"),
        };
        route(&mut s, d, p.cyan, motion, true);
    }
    for (i, (x, y, label, kind)) in [
        (360.0, 170.0, "ORB", "blue"),
        (145.0, 270.0, "Store", "silver"),
        (575.0, 270.0, "Reader", "silver"),
        (215.0, 370.0, "Rebuild", "blue"),
        (505.0, 370.0, "History", "blue"),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            s,
            "<g class=\"{}\">",
            if i % 2 == 0 { "float-a" } else { "float-b" }
        )
        .unwrap();
        block(&mut s, x, y, 156.0, 35.0, 17.0, kind, p);
        cells(&mut s, x, y, 140.0, 31.0, 3);
        s.push_str("</g>");
        middle(&mut s, x, y + 83.0, 29, p.ink, 700, label);
    }
    writeln!(
        s,
        "<path d=\"M40 474H680\" stroke=\"{}\" stroke-dasharray=\"4 9\"/>",
        p.line
    )
    .unwrap();
    for (x, label) in [(185.0, "Q8 quad"), (535.0, "RAM physics")] {
        block(&mut s, x, 519.0, 170.0, 26.0, 11.0, "silver", p);
        middle(&mut s, x, 575.0, 27, p.ink, 650, label);
    }
    middle(
        &mut s,
        360.0,
        604.0,
        21,
        p.muted,
        500,
        "Dependency → dependent · independent parts below",
    );
    finish(s)
}

fn evidence(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("Separate recorded datasets: {} of {} Q8 exact-view runs, {} format mutants, and {} process-wide RAM samples of {} operations on one host. Counts use different units and are not a common score. The equal-height display plinths do not compare magnitudes. These figures are recorded evidence, not live CI status or a semantic-accuracy measurement.",f.exact_runs,f.exact_runs,f.mutants,f.memory_samples,f.memory_operations);
    let mut s = begin("Evidence you can inspect.", &desc, 540, p, motion);
    heading(
        &mut s,
        "Evidence you can inspect.",
        "RECORDED SETS · SEPARATE UNITS",
        p,
    );
    for (i, (x, value, label, detail)) in [
        (
            138.0,
            format!("{}/{}", f.exact_runs, f.exact_runs),
            "Q8 RUNS",
            "exact views",
        ),
        (360.0, f.mutants.to_string(), "MUTANTS", "format checks"),
        (
            582.0,
            f.memory_samples.to_string(),
            "RAM SAMPLES",
            "one host",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        block(&mut s, x, 395.0, 181.0, 42.0, 24.0, "silver", p);
        writeln!(
            s,
            "<g class=\"{}\">",
            if i % 2 == 0 { "float-a" } else { "float-b" }
        )
        .unwrap();
        block(&mut s, x, 292.0, 139.0, 35.0, 66.0, "blue", p);
        cells(&mut s, x, 292.0, 130.0, 32.0, 4);
        ring(&mut s, x, 310.0, 88.0, 28.0, -17.0, p.cyan, false);
        s.push_str("</g>");
        middle(&mut s, x, 185.0, 47, p.blue, 800, &value);
        middle(&mut s, x, 228.0, 23, p.ink, 750, label);
        middle(&mut s, x, 467.0, 24, p.muted, 500, detail);
    }
    middle(
        &mut s,
        360.0,
        515.0,
        24,
        p.muted,
        500,
        &format!(
            "RAM: {} operations · recordings, not live status",
            f.memory_operations
        ),
    );
    finish(s)
}

fn speed(f: &Facts, p: Palette, motion: bool) -> String {
    let other = f
        .speed_cases
        .checked_sub(f.faster_both)
        .expect("faster cases exceed all cases");
    let desc=format!("Historical comparison against v0.6.1, on one machine: {} of {} cases were faster beyond their own A/A noise bands in both retained runs, dated 20 October and 4 November 2026. The {} remaining cases are not uniformly slower. The spatial bar's horizontal lengths encode counts; its depth is decorative. No speed on different hardware is promised.",f.faster_both,f.speed_cases,other);
    let mut s = begin("Timing, with its scope.", &desc, 540, p, motion);
    heading(
        &mut s,
        "Timing, with its scope.",
        "BASELINE v0.6.1 · BOTH RUNS · ONE HOST",
        p,
    );
    middle(
        &mut s,
        360.0,
        133.0,
        26,
        p.muted,
        600,
        "20 Oct + 4 Nov 2026",
    );
    middle(
        &mut s,
        360.0,
        194.0,
        66,
        p.blue,
        800,
        &format!("{} / {}", f.faster_both, f.speed_cases),
    );
    middle(
        &mut s,
        360.0,
        237.0,
        27,
        p.ink,
        600,
        "faster beyond their own noise band",
    );
    let cut = 64.0 + 552.0 * f.faster_both as f64 / f.speed_cases.max(1) as f64;
    shadow(&mut s, 360.0, 411.0, 610.0);
    polygon(
        &mut s,
        &[
            (64.0, 317.0),
            (616.0, 317.0),
            (660.0, 266.0),
            (108.0, 266.0),
        ],
        "url(#silver-top)",
        p.line,
    );
    polygon(
        &mut s,
        &[
            (64.0, 317.0),
            (cut, 317.0),
            (cut + 44.0, 266.0),
            (108.0, 266.0),
        ],
        "url(#blue-top)",
        p.cyan,
    );
    polygon(
        &mut s,
        &[(64.0, 317.0), (cut, 317.0), (cut, 388.0), (64.0, 388.0)],
        "url(#blue-left)",
        p.blue,
    );
    polygon(
        &mut s,
        &[(cut, 317.0), (616.0, 317.0), (616.0, 388.0), (cut, 388.0)],
        "url(#silver-left)",
        p.line,
    );
    polygon(
        &mut s,
        &[
            (616.0, 317.0),
            (660.0, 266.0),
            (660.0, 337.0),
            (616.0, 388.0),
        ],
        "url(#silver-right)",
        p.line,
    );
    s.push_str("<path class=\"shine\" d=\"M64 317H616L660 266\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"3\" opacity=\".8\"/>");
    route(
        &mut s,
        &format!("M85 349H{:.2}", cut - 15.0),
        "#e7f8ff",
        motion,
        false,
    );
    text(
        &mut s,
        64.0,
        452.0,
        30,
        p.blue,
        750,
        &format!("{} faster", f.faster_both),
    );
    text(
        &mut s,
        451.0,
        452.0,
        30,
        p.muted,
        650,
        &format!("{} other", other),
    );
    middle(
        &mut s,
        360.0,
        510.0,
        24,
        p.muted,
        500,
        "Some cases are neutral or regress.",
    );
    finish(s)
}

fn scope(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("Public: exact record reads, integrity checks, snapshots and tests. Private: knowledge encoding and the answering build. Goal, not established: conversational text AI, hardware-level memory computation and power-cut durability. The {} published private commitments prove no correctness.",f.commitments);
    let mut s = begin("What is public. What is next.", &desc, 540, p, motion);
    heading(
        &mut s,
        "What is public. What is next.",
        "THREE DIFFERENT BOUNDARIES",
        p,
    );
    for (i, x) in [138.0, 360.0, 582.0].into_iter().enumerate() {
        block(&mut s, x, 367.0, 184.0, 42.0, 22.0, "silver", p);
        writeln!(
            s,
            "<g class=\"{}\">",
            if i == 1 { "float-b" } else { "float-a" }
        )
        .unwrap();
        match i {
            0 => {
                block(&mut s, x, 273.0, 132.0, 38.0, 32.0, "blue", p);
                cells(&mut s, x, 273.0, 124.0, 35.0, 4);
            }
            1 => {
                writeln!(s,"<path d=\"M{} 253V220a34 34 0 0 1 68 0v33\" fill=\"none\" stroke=\"url(#silver-top)\" stroke-width=\"15\"/><rect x=\"{}\" y=\"247\" width=\"100\" height=\"76\" rx=\"15\" fill=\"url(#blue-right)\" stroke=\"#94d9ff\" stroke-width=\"2\"/><circle cx=\"{x}\" cy=\"277\" r=\"9\" fill=\"#d9f1ff\"/><path d=\"M{x} 283V300\" stroke=\"#d9f1ff\" stroke-width=\"6\"/>",x-34.0,x-50.0).unwrap();
            }
            _ => {
                ring(&mut s, x, 267.0, 60.0, 60.0, 0.0, p.amber, true);
                ring(&mut s, x, 267.0, 60.0, 25.0, 32.0, p.amber, false);
                ring(&mut s, x, 267.0, 27.0, 60.0, 20.0, p.silver, true);
            }
        }
        s.push_str("</g>");
    }
    for (x, label, color) in [
        (138.0, "PUBLIC", p.blue),
        (360.0, "PRIVATE", p.ink),
        (582.0, "GOAL", p.amber),
    ] {
        middle(&mut s, x, 440.0, 30, color, 750, label);
    }
    middle(
        &mut s,
        360.0,
        491.0,
        27,
        p.muted,
        550,
        "Text AI is not established.",
    );
    middle(
        &mut s,
        360.0,
        524.0,
        22,
        p.muted,
        500,
        &format!("{} private commitments ≠ correctness", f.commitments),
    );
    finish(s)
}

fn read_path(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("The literal example accepts a non-empty regular file of at most 64 MiB and places up to its first {} bytes in one Q8 record. Symlinks are refused. Four views reconstruct those bytes and compare every bit with the retained input; a changed-byte copy is refused. This is not semantic accuracy or knowledge printing. No model or private input is involved. Public release {}.",f.value_bytes,f.release);
    let mut s = begin("Your bytes, end to end.", &desc, 560, p, motion);
    heading(
        &mut s,
        "Your bytes, end to end.",
        "THE LITERAL ROUNDTRIP",
        p,
    );
    route(&mut s, "M206 270Q250 235 287 269", p.cyan, motion, true);
    route(&mut s, "M433 269Q475 235 516 270", p.cyan, motion, true);
    route(&mut s, "M380 354Q410 425 526 425", p.red, motion, true);
    shadow(&mut s, 137.0, 341.0, 154.0);
    s.push_str("<g class=\"float-a\">");
    polygon(
        &mut s,
        &[
            (75.0, 211.0),
            (166.0, 170.0),
            (201.0, 199.0),
            (201.0, 313.0),
            (75.0, 354.0),
        ],
        "url(#silver-right)",
        p.line,
    );
    polygon(
        &mut s,
        &[
            (65.0, 201.0),
            (156.0, 160.0),
            (191.0, 189.0),
            (191.0, 303.0),
            (65.0, 344.0),
        ],
        "url(#silver-top)",
        "#dff4ff",
    );
    polygon(
        &mut s,
        &[(156.0, 160.0), (156.0, 201.0), (191.0, 189.0)],
        "url(#blue-top)",
        p.line,
    );
    for i in 0..4 {
        writeln!(s,"<path d=\"M85 {}l84-29\" stroke=\"#277bc0\" stroke-width=\"5\" stroke-linecap=\"round\"/>",242+i*22).unwrap();
    }
    s.push_str("</g><g class=\"float-b\">");
    block(&mut s, 360.0, 285.0, 174.0, 48.0, 35.0, "blue", p);
    cells(&mut s, 360.0, 285.0, 160.0, 44.0, 5);
    s.push_str("</g>");
    for (i, (x, y)) in [
        (557.0, 217.0),
        (623.0, 254.0),
        (557.0, 291.0),
        (623.0, 328.0),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            s,
            "<g class=\"{}\">",
            if i % 2 == 0 { "float-a" } else { "float-c" }
        )
        .unwrap();
        block(&mut s, x, y, 92.0, 24.0, 10.0, "silver", p);
        ring(&mut s, x, y, 26.0, 14.0, 0.0, p.blue, false);
        s.push_str("</g>");
    }
    middle(&mut s, 133.0, 393.0, 29, p.ink, 700, "FILE");
    middle(&mut s, 360.0, 393.0, 29, p.ink, 700, "Q8");
    middle(&mut s, 590.0, 393.0, 29, p.ink, 700, "4 VIEWS");
    middle(&mut s, 587.0, 449.0, 25, p.red, 750, "TAMPER: REFUSE");
    middle(
        &mut s,
        360.0,
        508.0,
        27,
        p.muted,
        500,
        &format!("Up to {} bytes · literal input", number(f.value_bytes)),
    );
    middle(
        &mut s,
        360.0,
        542.0,
        22,
        p.muted,
        500,
        "Not semantic knowledge.",
    );
    finish(s)
}

/// Return deterministic SVGs. The parent builder owns all file I/O and validation.
pub fn assets(f: &Facts) -> Vec<(String, String)> {
    assert_eq!(
        f.value_bytes + f.mask_bytes,
        f.record_bytes,
        "Q8 byte counts must add up"
    );
    let mut out = Vec::new();
    for dark in [false, true] {
        let p = palette(dark);
        let theme = if dark { "dark" } else { "light" };
        for motion in [true, false] {
            let mode = if motion { "" } else { "-still" };
            for name in NAMES {
                let svg = match name {
                    "hero" => hero(f, p, motion),
                    "q8" => q8(f, p, motion),
                    "integrity" => integrity(p, motion),
                    "restart" => restart(f, p, motion),
                    "architecture" => architecture(f, p, motion),
                    "evidence" => evidence(f, p, motion),
                    "speed" => speed(f, p, motion),
                    "scope" => scope(f, p, motion),
                    "read-path" => read_path(f, p, motion),
                    _ => unreachable!(),
                };
                out.push((
                    format!("media/presentation/v2/{name}{mode}-{theme}.svg"),
                    svg,
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;
    #[test]
    fn embedded_brand_encoding_matches_rfc4648_vectors() {
        for (raw, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(raw.as_bytes()), encoded);
        }
    }
}
