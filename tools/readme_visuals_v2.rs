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
    bg: &'static str,
    paper: &'static str,
    ink: &'static str,
    muted: &'static str,
    line: &'static str,
    teal: &'static str,
    blue: &'static str,
    amber: &'static str,
    red: &'static str,
    soft: &'static str,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: "#0b141c",
            paper: "#13222d",
            ink: "#f2f8fb",
            muted: "#b5c7d3",
            line: "#314c5e",
            teal: "#51e1c4",
            blue: "#81c7ff",
            amber: "#ffd17c",
            red: "#ff9c9f",
            soft: "#1c3442",
        }
    } else {
        Palette {
            bg: "#f2f7f8",
            paper: "#ffffff",
            ink: "#122a38",
            muted: "#405c6c",
            line: "#bdced6",
            teal: "#007e70",
            blue: "#116bb0",
            amber: "#8d5800",
            red: "#b92e43",
            soft: "#e3eff2",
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

fn text(s: &mut String, x: f64, y: f64, size: u32, color: &str, weight: u32, value: &str) {
    writeln!(s, "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{color}\" font-weight=\"{weight}\">{}</text>", escape(value)).unwrap();
}

fn middle(s: &mut String, x: f64, y: f64, size: u32, color: &str, weight: u32, value: &str) {
    writeln!(s, "<text x=\"{x}\" y=\"{y}\" text-anchor=\"middle\" font-size=\"{size}\" fill=\"{color}\" font-weight=\"{weight}\">{}</text>", escape(value)).unwrap();
}

fn rect(s: &mut String, x: f64, y: f64, w: f64, h: f64, fill: &str, line: &str) {
    writeln!(s, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"20\" fill=\"{fill}\" stroke=\"{line}\" stroke-width=\"2\"/>").unwrap();
}

fn route(s: &mut String, d: &str, color: &str, arrow: bool) {
    writeln!(
        s,
        "<path class=\"flow\" d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"3\"{} />",
        if arrow {
            " marker-end=\"url(#arrow)\""
        } else {
            ""
        }
    )
    .unwrap();
}

fn begin(title: &str, desc: &str, height: u32, p: Palette, motion: bool) -> String {
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"{height}\" viewBox=\"0 0 720 {height}\" role=\"img\" aria-labelledby=\"title desc\">\n<title id=\"title\">{}</title>\n<desc id=\"desc\">{}</desc>\n",
        escape(title), escape(desc)
    );
    s.push_str("<style>text{font-family:Arial,Helvetica,sans-serif}.flow{stroke-dasharray:8 12;stroke-linecap:round}.mono{font-family:ui-monospace,Consolas,monospace}");
    if motion {
        s.push_str(".flow{animation:travel 4s linear infinite}.spark{animation:glow 3s ease-in-out infinite}.orbit{transform-origin:360px 350px;animation:orbit 24s linear infinite}@keyframes travel{to{stroke-dashoffset:-80}}@keyframes glow{0%,100%{fill-opacity:.65}50%{fill-opacity:1}}@keyframes orbit{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){.flow,.spark,.orbit{animation:none!important}}");
    }
    s.push_str("</style>\n");
    writeln!(s, "<defs><marker id=\"arrow\" markerWidth=\"8\" markerHeight=\"8\" refX=\"7\" refY=\"4\" orient=\"auto\" markerUnits=\"userSpaceOnUse\"><path d=\"M0 0L8 4L0 8Z\" fill=\"{}\"/></marker><linearGradient id=\"wash\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\"><stop stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>", p.teal, p.paper, p.bg).unwrap();
    writeln!(s, "<rect x=\"1\" y=\"1\" width=\"718\" height=\"{}\" rx=\"28\" fill=\"url(#wash)\" stroke=\"{}\" stroke-width=\"2\"/><path d=\"M40 27H94\" stroke=\"{}\" stroke-width=\"5\" stroke-linecap=\"round\"/>", height - 2, p.line, p.teal).unwrap();
    s
}

fn heading(s: &mut String, label: &str, title: &str, p: Palette) {
    text(s, 40.0, 66.0, 26, p.muted, 600, label);
    text(s, 40.0, 122.0, 40, p.ink, 750, title);
}

fn finish(mut s: String) -> String {
    s.push_str("</svg>\n");
    s
}

fn hero(f: &Facts, p: Palette, motion: bool) -> String {
    let desc = format!("GEL RAM public memory tools. A {}-byte record with four exact views. Rust {}, {} local workspace packages. The orbit is an illustration, not a benchmark or a live result.", number(f.record_bytes), f.toolchain, f.packages);
    let mut s = begin("GEL RAM. Memory, made inspectable.", &desc, 670, p, motion);
    text(&mut s, 40.0, 68.0, 26, p.muted, 600, "PUBLIC MEMORY TOOLS");
    text(&mut s, 40.0, 144.0, 66, p.ink, 800, "GEL RAM");
    text(
        &mut s,
        40.0,
        196.0,
        34,
        p.muted,
        500,
        "Memory, made inspectable.",
    );
    writeln!(s, "<ellipse cx=\"360\" cy=\"363\" rx=\"223\" ry=\"100\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\"/><circle cx=\"360\" cy=\"350\" r=\"128\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-dasharray=\"2 14\"/>", p.line, p.line).unwrap();
    s.push_str("<g class=\"orbit\">");
    for (x, y) in [(360, 222), (488, 350), (360, 478), (232, 350)] {
        writeln!(
            s,
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"7\" fill=\"{}\"/>",
            p.teal
        )
        .unwrap();
    }
    s.push_str("</g>\n");
    writeln!(s, "<path d=\"M360 242L470 298L360 354L250 298Z\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\"/><path d=\"M250 298L360 354V468L250 411Z\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\"/><path d=\"M360 354L470 298V411L360 468Z\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\"/>",p.soft,p.teal,p.paper,p.teal,p.soft,p.teal).unwrap();
    for i in 0..4 {
        for j in 0..4 {
            let x = 274 + i * 23;
            let y = 328 + i * 12 + j * 22;
            writeln!(
                s,
                "<path class=\"spark\" d=\"M{x} {y}l10 5v10l-10-5Z\" fill=\"{}\"/>",
                p.teal
            )
            .unwrap();
        }
    }
    middle(
        &mut s,
        360.0,
        525.0,
        34,
        p.ink,
        700,
        "One record. Four exact views.",
    );
    middle(
        &mut s,
        360.0,
        571.0,
        30,
        p.teal,
        700,
        &format!(
            "{} bytes · {} local packages",
            number(f.record_bytes),
            f.packages
        ),
    );
    middle(
        &mut s,
        360.0,
        628.0,
        28,
        p.muted,
        500,
        &format!("Rust {} · CPU · offline after setup", f.toolchain),
    );
    finish(s)
}

fn q8(f: &Facts, p: Palette, motion: bool) -> String {
    let desc = format!("One Q8 record contains {} value bytes and {} mask bytes: {} bytes in total. Four views access the same record in fixed arrangements. They are not independent memories and do not imply a speedup.",number(f.value_bytes), number(f.mask_bytes), number(f.record_bytes));
    let mut s = begin("One record. Four equivalent views.", &desc, 900, p, motion);
    heading(&mut s, "01 / RECORD LAYOUT", "One record, four views.", p);
    rect(&mut s, 40.0, 160.0, 640.0, 224.0, p.paper, p.line);
    text(
        &mut s,
        64.0,
        215.0,
        28,
        p.muted,
        600,
        "ONE SHARED Q8 RECORD",
    );
    text(
        &mut s,
        64.0,
        276.0,
        52,
        p.ink,
        750,
        &format!("{} bytes", number(f.record_bytes)),
    );
    let vw = 592.0 * f.value_bytes as f64 / f.record_bytes.max(1) as f64;
    writeln!(s,"<rect x=\"64\" y=\"305\" width=\"{vw:.3}\" height=\"22\" rx=\"5\" fill=\"{}\"/><rect x=\"{:.3}\" y=\"305\" width=\"{:.3}\" height=\"22\" rx=\"5\" fill=\"{}\"/>",p.teal,64.0+vw,592.0-vw,p.blue).unwrap();
    text(
        &mut s,
        64.0,
        365.0,
        28,
        p.teal,
        650,
        &format!("{} values", number(f.value_bytes)),
    );
    text(
        &mut s,
        390.0,
        365.0,
        28,
        p.blue,
        650,
        &format!("{} mask bytes", number(f.mask_bytes)),
    );
    route(&mut s, "M360 384V428H195V464", p.teal, true);
    route(&mut s, "M360 428H525V464", p.teal, true);
    route(&mut s, "M360 428V648H195V684", p.teal, true);
    route(&mut s, "M360 648H525V684", p.teal, true);
    for (i, (x, y)) in [(40.0, 470.0), (380.0, 470.0), (40.0, 690.0), (380.0, 690.0)]
        .into_iter()
        .enumerate()
    {
        rect(&mut s, x, y, 300.0, 112.0, p.soft, p.line);
        middle(
            &mut s,
            x + 150.0,
            y + 44.0,
            28,
            p.muted,
            600,
            &format!("VIEW {}", i + 1),
        );
        middle(&mut s, x + 150.0, y + 86.0, 32, p.ink, 700, "Same values");
    }
    rect(&mut s, 230.0, 594.0, 260.0, 44.0, p.paper, p.line);
    middle(&mut s, 360.0, 625.0, 28, p.teal, 650, "No extra copies");
    middle(
        &mut s,
        360.0,
        860.0,
        28,
        p.muted,
        500,
        "Equivalent views do not imply a speedup.",
    );
    finish(s)
}

fn integrity(p: Palette, motion: bool) -> String {
    let mut s = begin("Keep the original pin. Check the bytes.","A retained SHA-256 pin and a snapshot feed the same verification. Matching bytes are accepted; a changed-byte copy is refused under the original pin. This is integrity, not encryption or evidence that a source is true.",790,p,motion);
    heading(&mut s, "02 / INTEGRITY", "Keep the original pin.", p);
    for (x, title, value, color) in [
        (40.0, "YOU RETAIN", "SHA-256", p.teal),
        (380.0, "YOU CHECK", "Snapshot", p.blue),
    ] {
        rect(&mut s, x, 170.0, 300.0, 145.0, p.paper, p.line);
        text(&mut s, x + 24.0, 218.0, 26, p.muted, 600, title);
        text(&mut s, x + 24.0, 274.0, 40, color, 700, value);
    }
    route(&mut s, "M190 315V350H360V388", p.teal, true);
    route(&mut s, "M530 315V350H360", p.blue, false);
    rect(&mut s, 145.0, 395.0, 430.0, 85.0, p.soft, p.teal);
    middle(&mut s, 360.0, 450.0, 34, p.ink, 700, "Check the SHA-256");
    route(&mut s, "M360 480V520H190V558", p.teal, true);
    route(&mut s, "M360 520H530V558", p.red, true);
    rect(&mut s, 40.0, 565.0, 300.0, 112.0, p.paper, p.teal);
    text(&mut s, 64.0, 610.0, 28, p.muted, 500, "Matching bytes");
    text(&mut s, 64.0, 654.0, 36, p.teal, 750, "ACCEPT");
    rect(&mut s, 380.0, 565.0, 300.0, 112.0, p.paper, p.red);
    text(&mut s, 404.0, 610.0, 28, p.muted, 500, "Changed copy");
    text(&mut s, 404.0, 654.0, 36, p.red, 750, "REFUSE");
    middle(
        &mut s,
        360.0,
        733.0,
        28,
        p.muted,
        500,
        "Integrity checks bytes, not source truth.",
    );
    middle(
        &mut s,
        360.0,
        769.0,
        28,
        p.muted,
        500,
        "Snapshots and backups are plaintext.",
    );
    finish(s)
}

fn restart(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("Recorded on Linux: {} process-kill trials, {} confirmed snapshots, {} confirmed snapshots lost. A process kill is not a power cut; power-cut durability is not established.",number(f.kills),number(f.acknowledged),number(f.lost));
    let mut s = begin(
        "When the process stops, check what it confirmed.",
        &desc,
        900,
        p,
        motion,
    );
    heading(&mut s, "03 / CRASH EVIDENCE", "Stop. Reopen. Verify.", p);
    route(&mut s, "M82 219V535", p.teal, false);
    let steps = [
        ("1", "WRITE", "Create the snapshot", p.blue),
        ("2", "CONFIRM", "Record what was acknowledged", p.teal),
        ("3", "KILL", "Stop the writer process", p.red),
        ("4", "REOPEN", "Check every confirmed record", p.teal),
    ];
    for (i, (n, label, detail, color)) in steps.into_iter().enumerate() {
        let y = 185.0 + i as f64 * 112.0;
        writeln!(s,"<circle cx=\"82\" cy=\"{}\" r=\"27\" fill=\"{}\" stroke=\"{color}\" stroke-width=\"3\"/>",y+18.0,p.paper).unwrap();
        middle(&mut s, 82.0, y + 28.0, 28, color, 700, n);
        text(&mut s, 132.0, y + 14.0, 30, color, 750, label);
        text(&mut s, 132.0, y + 54.0, 28, p.ink, 500, detail);
    }
    rect(&mut s, 40.0, 655.0, 640.0, 170.0, p.soft, p.line);
    text(
        &mut s,
        64.0,
        721.0,
        54,
        p.teal,
        750,
        &format!("{} of {}", number(f.lost), number(f.acknowledged)),
    );
    text(
        &mut s,
        64.0,
        766.0,
        30,
        p.ink,
        650,
        "confirmed snapshots lost",
    );
    text(
        &mut s,
        64.0,
        805.0,
        28,
        p.muted,
        500,
        &format!("{} process-kill trials · one Linux host", f.kills),
    );
    middle(
        &mut s,
        360.0,
        870.0,
        28,
        p.muted,
        600,
        "Power-cut durability: NOT_ESTABLISHED",
    );
    finish(s)
}

fn core_node(s: &mut String, x: f64, y: f64, name: &str, role: &str, p: Palette, color: &str) {
    rect(s, x, y, 300.0, 105.0, p.paper, p.line);
    text(s, x + 18.0, y + 44.0, 28, color, 700, name);
    text(s, x + 18.0, y + 83.0, 28, p.ink, 500, role);
}

fn architecture(f: &Facts, p: Palette, motion: bool) -> String {
    let mut desc="Seven documented memory-core parts. Arrows mean dependency to dependent, and are read from Cargo.toml. ".to_string();
    for (a, b) in &f.core_edges {
        write!(desc, "{a} to {b}. ").unwrap();
    }
    desc.push_str("Only dependencies among these seven parts are drawn. Shared gel-core and gel-kernel helpers are outside this diagram.");
    let mut s = begin("Seven parts of the memory core.", &desc, 965, p, motion);
    heading(&mut s, "04 / CORE MAP", "Seven parts, real links.", p);
    for (a, b) in &f.core_edges {
        let d = match (a.as_str(), b.as_str()) {
            ("gel-orb", "gel-store") => "M360 275V310H190V343",
            ("gel-orb", "gel-reader") => "M360 275V310H530V343",
            ("gel-orb", "gel-structural") => "M210 222H22V578H33",
            ("gel-orb", "gel-history") => "M510 222H698V578H687",
            ("gel-structural", "gel-history") => "M340 578H373",
            _ => panic!("V2 core diagram has no reviewed route for {a} -> {b}"),
        };
        route(&mut s, d, p.teal, true);
    }
    core_node(
        &mut s,
        210.0,
        170.0,
        "gel-orb",
        "128-byte bit record",
        p,
        p.teal,
    );
    core_node(
        &mut s,
        40.0,
        350.0,
        "gel-store",
        "Checked storage",
        p,
        p.blue,
    );
    core_node(
        &mut s,
        380.0,
        350.0,
        "gel-reader",
        "Exact scoring",
        p,
        p.blue,
    );
    core_node(
        &mut s,
        40.0,
        525.0,
        "gel-structural",
        "XOR reconstruction",
        p,
        p.teal,
    );
    core_node(
        &mut s,
        380.0,
        525.0,
        "gel-history",
        "Record history",
        p,
        p.teal,
    );
    middle(
        &mut s,
        360.0,
        682.0,
        28,
        p.muted,
        500,
        "Arrow: dependency → dependent",
    );
    writeln!(
        s,
        "<path d=\"M40 720H680\" stroke=\"{}\" stroke-width=\"2\"/>",
        p.line
    )
    .unwrap();
    text(
        &mut s,
        40.0,
        764.0,
        28,
        p.muted,
        600,
        "No links to the other five in this map",
    );
    core_node(
        &mut s,
        40.0,
        793.0,
        "gel-phase-quad",
        "One Q8, four views",
        p,
        p.amber,
    );
    core_node(
        &mut s,
        380.0,
        793.0,
        "gel-physics",
        "RAM measurements",
        p,
        p.amber,
    );
    middle(
        &mut s,
        360.0,
        939.0,
        26,
        p.muted,
        500,
        "Shared gel-core / gel-kernel helpers omitted.",
    );
    finish(s)
}

fn evidence(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("Recorded evidence: {} of {} exact-view checks; {} format mutants in the committed matrix; {} process-wide memory samples across {} operations, on one host. These are separate datasets, not a combined score or live status.",f.exact_runs,f.exact_runs,f.mutants,f.memory_samples,f.memory_operations);
    let mut s = begin("Evidence has a boundary.", &desc, 890, p, motion);
    heading(
        &mut s,
        "05 / EVIDENCE AT A GLANCE",
        "Evidence has a boundary.",
        p,
    );
    for (i, (n, title, line1, line2, color)) in [
        (
            format!("{}/{}", f.exact_runs, f.exact_runs),
            "Q8 RUNS",
            "Bit-for-bit equality",
            "Meaning was not measured",
            p.teal,
        ),
        (
            f.mutants.to_string(),
            "FORMAT MUTANTS",
            "Every recorded case checked",
            "A finite set of mutations",
            p.blue,
        ),
        (
            f.memory_samples.to_string(),
            "MEMORY SAMPLES",
            "Process-wide, one host",
            "Untimed measurements",
            p.amber,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 165.0 + i as f64 * 207.0;
        rect(&mut s, 40.0, y, 640.0, 180.0, p.paper, p.line);
        text(&mut s, 64.0, y + 66.0, 54, color, 750, &n);
        text(&mut s, 280.0, y + 55.0, 28, color, 700, title);
        text(&mut s, 280.0, y + 105.0, 28, p.ink, 500, line1);
        text(&mut s, 280.0, y + 146.0, 26, p.muted, 500, line2);
        writeln!(
            s,
            "<path class=\"flow\" d=\"M64 {}H230\" stroke=\"{color}\" stroke-width=\"3\"/>",
            y + 111.0
        )
        .unwrap();
    }
    middle(
        &mut s,
        360.0,
        831.0,
        30,
        p.ink,
        600,
        "Separate datasets. Explicit limits.",
    );
    middle(
        &mut s,
        360.0,
        871.0,
        28,
        p.muted,
        500,
        "Recorded evidence, not live status.",
    );
    finish(s)
}

fn speed(f: &Facts, p: Palette, motion: bool) -> String {
    let other = f
        .speed_cases
        .checked_sub(f.faster_both)
        .expect("faster cases exceed all cases");
    let desc=format!("Historical timing set against v0.6.1 on one machine. {} of {} cases were faster beyond their own A/A band in both recorded runs; {} other cases are not classified as uniformly slower. This is not a prediction of speed on another machine.",f.faster_both,f.speed_cases,other);
    let mut s = begin("Timing, with its scope attached.", &desc, 800, p, motion);
    heading(
        &mut s,
        "06 / HISTORICAL TIMINGS",
        "Timing, with its scope.",
        p,
    );
    text(
        &mut s,
        40.0,
        240.0,
        82,
        p.teal,
        800,
        &format!("{} / {}", f.faster_both, f.speed_cases),
    );
    text(&mut s, 40.0, 295.0, 34, p.ink, 700, "faster in both runs");
    text(
        &mut s,
        40.0,
        339.0,
        28,
        p.muted,
        500,
        "Each beyond its own A/A noise band.",
    );
    let w = 640.0 * f.faster_both as f64 / f.speed_cases.max(1) as f64;
    writeln!(s,"<rect x=\"40\" y=\"390\" width=\"640\" height=\"48\" rx=\"10\" fill=\"{}\"/><rect x=\"40\" y=\"390\" width=\"{w:.3}\" height=\"48\" rx=\"10\" fill=\"{}\"/><path class=\"flow\" d=\"M50 414H{:.3}\" stroke=\"{}\" stroke-width=\"3\"/>",p.line,p.teal,30.0+w,p.paper).unwrap();
    text(
        &mut s,
        40.0,
        489.0,
        28,
        p.teal,
        650,
        &format!("{} repeat gains", f.faster_both),
    );
    text(
        &mut s,
        440.0,
        489.0,
        28,
        p.muted,
        600,
        &format!("{} other cases", other),
    );
    rect(&mut s, 40.0, 540.0, 640.0, 150.0, p.paper, p.line);
    text(&mut s, 64.0, 591.0, 30, p.ink, 700, "Baseline: v0.6.1");
    text(
        &mut s,
        64.0,
        633.0,
        28,
        p.muted,
        500,
        "20 Oct + 4 Nov 2026 · one machine",
    );
    text(
        &mut s,
        64.0,
        673.0,
        28,
        p.muted,
        500,
        "No promise for different hardware.",
    );
    middle(
        &mut s,
        360.0,
        751.0,
        28,
        p.muted,
        500,
        "Some cases are neutral or regress.",
    );
    finish(s)
}

fn scope(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("Public: Q8 exact reads, integrity checks, snapshots and public tests. Private: the knowledge-printing and answering build; {} published commitments do not prove correctness. Goals not established: conversational text AI, hardware-level memory computation, power-cut durability.",f.commitments);
    let mut s = begin("Public, private, not established.", &desc, 1040, p, motion);
    heading(
        &mut s,
        "07 / PROJECT BOUNDARY",
        "Know what you can check.",
        p,
    );
    let panels = [
        (
            "PUBLIC",
            [
                "Exact records + four views",
                "Integrity + restart checks",
                "Code and evidence in this repo",
            ],
            p.teal,
        ),
        (
            "PRIVATE",
            [
                "Knowledge printing + answering",
                "Private build and inputs",
                "Commitments are not correctness",
            ],
            p.blue,
        ),
        (
            "NOT ESTABLISHED",
            [
                "Conversational text AI",
                "Hardware memory computation",
                "Durability after a power cut",
            ],
            p.amber,
        ),
    ];
    for (i, (title, lines, color)) in panels.into_iter().enumerate() {
        let y = 170.0 + i as f64 * 274.0;
        rect(&mut s, 40.0, y, 640.0, 244.0, p.paper, p.line);
        writeln!(
            s,
            "<circle class=\"spark\" cx=\"78\" cy=\"{}\" r=\"7\" fill=\"{color}\"/>",
            y + 42.0
        )
        .unwrap();
        text(&mut s, 100.0, y + 52.0, 30, color, 750, title);
        for (j, line) in lines.into_iter().enumerate() {
            text(
                &mut s,
                64.0,
                y + 111.0 + j as f64 * 45.0,
                30,
                p.ink,
                500,
                line,
            );
        }
    }
    middle(
        &mut s,
        360.0,
        1014.0,
        28,
        p.muted,
        500,
        &format!("{} commitments · private code not included", f.commitments),
    );
    finish(s)
}

fn read_path(f: &Facts, p: Palette, motion: bool) -> String {
    let desc=format!("The public literal demonstration takes up to the first {} bytes of a non-empty regular file of at most 64 MiB, puts those bytes in one Q8 record, reconstructs all four views, compares them with the input and rejects a changed-byte copy. Symlinks are refused. It does not measure semantic accuracy or perform knowledge printing.",number(f.value_bytes));
    let mut s = begin("Your file. One exact experiment.", &desc, 915, p, motion);
    heading(
        &mut s,
        "08 / THE LITERAL EXPERIMENT",
        "Your bytes, end to end.",
        p,
    );
    rect(&mut s, 130.0, 165.0, 460.0, 110.0, p.paper, p.line);
    middle(&mut s, 360.0, 210.0, 30, p.ink, 700, "Your regular file");
    middle(
        &mut s,
        360.0,
        253.0,
        28,
        p.muted,
        500,
        &format!("Up to {} bytes", number(f.value_bytes)),
    );
    route(&mut s, "M360 275V320", p.teal, true);
    rect(&mut s, 130.0, 327.0, 460.0, 110.0, p.soft, p.teal);
    middle(&mut s, 360.0, 374.0, 32, p.ink, 700, "One shared Q8 record");
    middle(
        &mut s,
        360.0,
        415.0,
        28,
        p.muted,
        500,
        "Keep input for comparison",
    );
    route(&mut s, "M360 437V480H190V515", p.teal, true);
    route(&mut s, "M360 480H530V515", p.red, true);
    rect(&mut s, 40.0, 522.0, 300.0, 180.0, p.paper, p.teal);
    text(&mut s, 64.0, 567.0, 28, p.teal, 700, "RECONSTRUCT");
    text(&mut s, 64.0, 612.0, 30, p.ink, 600, "All four views");
    text(&mut s, 64.0, 659.0, 28, p.muted, 500, "Compare every bit");
    rect(&mut s, 380.0, 522.0, 300.0, 180.0, p.paper, p.red);
    text(&mut s, 404.0, 567.0, 28, p.red, 700, "TAMPER");
    text(&mut s, 404.0, 612.0, 30, p.ink, 600, "Change one byte");
    text(&mut s, 404.0, 659.0, 28, p.muted, 500, "Check the refusal");
    middle(
        &mut s,
        360.0,
        777.0,
        32,
        p.ink,
        700,
        "Literal bytes, not semantic knowledge.",
    );
    middle(
        &mut s,
        360.0,
        823.0,
        28,
        p.muted,
        500,
        "No model or private input is involved.",
    );
    middle(
        &mut s,
        360.0,
        879.0,
        28,
        p.teal,
        650,
        &format!("{} · check the printed result markers", f.release),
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
