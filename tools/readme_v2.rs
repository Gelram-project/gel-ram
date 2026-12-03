// GEL RAM — GEL RAM Noncommercial Reciprocal License 1.0; see LICENSE and NOTICE.
// Required Notice: Copyright (C) 2026 RR — GEL RAM Project (gelram.licensing@gmail.com)
//! V2 presentation integration. Facts use the original checked readers; classic files stay frozen.

use super::{fs, hash, Path, Result};
use crate::readme_visuals_v2::{self, Facts};
use std::collections::BTreeSet;

const README: &str = include_str!("readme_v2.md.txt");
const HTML: &str = include_str!("readme_v2.html.txt");
const MARKER: &str = "<!-- GEL_MULTIMEDIA_PRESENTATION_V2 -->";
const BRAND_PATH: &str = "media/brand/gel-ram-logo.jpg";
const BRAND_SHA256: &str = "7dfec0de9178ab5a94ef4c3cfa0681445a4102a86de2154babdc093e0f2dede3";
const ARCHIVES: &[(&str, &str)] = &[
    (
        "README-CLASSIC.md",
        "eca0030317fb544ed201598bcaf403ea6ff94b36cc07c1d82c95ceb5206578ee",
    ),
    (
        "README-MULTIMEDIA-CLASSIC.html",
        "01325ae30f09523695ffeae3629b609eba888bfe94966dc999f775ed1ef85df1",
    ),
    (
        "docs/README-PRESENTATION-CLASSIC.md",
        "cc6d3215fc956b78bc0e4e1b6bdaebd725494dea6132401e527a87e3eaf6b0f6",
    ),
];
const SCENES: &[&str] = &[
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
const GUIDE: &str = r#"# Multimedia README presentation

## Current and classic editions

The main [README](../README.md) is the compact V2 edition. Its four sections put
the quick start, six recording previews and nine animated spatial diagrams first.
Technical contracts, source citations and detailed limitations remain in
expandable sections. The diagrams are illustrations; their motion is not measured
work, application state, runtime, a new benchmark or a live CI result.

The blue-and-silver project mark is the exact JPEG published by the
[project's GitHub account](https://github.com/Gelram-project), retained at
[media/brand/gel-ram-logo.jpg](../media/brand/gel-ram-logo.jpg). Its original bytes
and source are documented in the [brand record](../media/brand/README.md).
The generator checks its exact SHA-256 before generating the presentation.
The mark is not redrawn as a cube. Spatial record shapes elsewhere illustrate
the memory examples and do not replace the project mark.

The [classic README](../README-CLASSIC.md), [classic local page](../README-MULTIMEDIA-CLASSIC.html)
and [classic presentation guide](README-PRESENTATION-CLASSIC.md) are exact copies
of the previous edition at commit cca82e16b294e87231019339ceb52f678ccc8a26.
Their SHA-256 pins are checked before and after generation. They are never
regenerated from newer facts. The existing SVGs and the six historical GIF
recordings remain in place with their original source labels and hashes.

## One generator and checked sources

The Rust-only builder remains tools/readme_presentation.rs. Its V2 integration
is tools/readme_v2.rs and its new diagram renderer is tools/readme_visuals_v2.rs.
The text templates are tools/readme_v2.md.txt and tools/readme_v2.html.txt.
The whole current README and local HTML page are generated; edit those templates
or the renderer and rebuild, rather than editing generated outputs by hand.

The V2 diagrams reuse the existing checked readers. Q8 byte counts and exact runs
come from the committed Q8 comparison logs. Mutants come from the mutation matrix.
The recorded crash series supplies trials, acknowledged snapshots and losses.
The timing campaign and its rerun supply cases faster in both runs. The memory
record supplies operations and samples. Cargo.lock supplies the local package
count, Cargo.toml and rust-toolchain.toml supply the version and toolchain, and
Cargo.toml files supply the architecture's dependency edges. The goal sentence
comes directly from docs/GOAL.md. No animation supplies any of these facts.

The original generated SVGs are also checked against their original builder,
read-only. A change to a property-map row or another input cannot silently leave
an old figure stale, even when a total count stays the same. The V2 write mode
never updates those figures: a future source change needs an explicit reviewed
figure migration while preserving the classic edition.

## Accessibility and viewing

All nine new diagrams have light and dark versions, readable permanent labels,
title and description text, and separate still files without active animation.
The README selects still sources for prefers-reduced-motion before selecting
the ordinary theme source. SVG animation also respects reduced motion itself.
Existing recording previews retain PNG alternatives and transcript links.
The [local full-page edition](../README-MULTIMEDIA.html) uses only adjacent images,
system fonts and CSS. It does not load scripts, tracking or remote fonts.
GitHub displays HTML files as source; open the local HTML file in a browser.

New diagrams distinguish public checks, private work and research goals.
Four views are not four independent memories or a demonstrated speedup.
A process kill is not a power cut. A hash is not encryption or source truth.
The historical scope of recordings and benchmarks remains attached to them.

## Regeneration and checks

From the repository root, compile and run the existing builder:

```sh
rustc --edition=2021 -D warnings tools/readme_presentation.rs -o /tmp/gel-presentation
/tmp/gel-presentation --write-v2
/tmp/gel-presentation
```

Use the toolchain pinned by rust-toolchain.toml. The write mode changes only
README.md, README-MULTIMEDIA.html, this guide and the exact 36 V2 SVG paths.
It refuses a changed classic archive or historical media file. It does not
write asset pins, the source manifest, license files, recordings or history.
Review the generated changes, update their exact reviewed-asset SHA-256 pins,
and regenerate the source manifest before running the complete public gates.

With no arguments the builder is read-only: it compares the entire README,
HTML page, guide and every V2 SVG byte for byte. Appended text is a mismatch.
The readme-presentation workflow checks formatting, runs generator tests and
executes this read-only verification. No workflow publishes or deploys files.

## Review

Inspect desktop and phone widths, both themes, reduced motion and all six
historical recording previews. Check labels, clipping, links and keyboard
accessibility in the local page; inspect GitHub rendering separately. A local
render cannot establish GitHub's surrounding layout. Record the checks actually
performed; generation alone does not establish a visual or CI result.

[LICENSE](../LICENSE), [NOTICE](../NOTICE), the [licensing guide](../LICENSING.md)
and [media rights](../media/RIGHTS.md) remain authoritative.
"#;

fn facts() -> Result<Facts> {
    let badges = super::BadgeFacts::read()?;
    let q8 = super::Q8Runs::read()?;
    let memory = super::GlanceFacts::read()?;
    let core = super::CoreMap::read()?;
    let toolchain = fs::read_to_string("rust-toolchain.toml")?
        .lines()
        .find_map(|line| line.trim().strip_prefix("channel = \"")?.strip_suffix('"'))
        .ok_or("rust-toolchain.toml has no pinned channel")?
        .to_owned();
    if toolchain.is_empty() || !toolchain.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err("the README requires an exact numeric Rust toolchain".into());
    }
    Ok(Facts {
        packages: badges.packages,
        commitments: badges.commitments,
        mutants: badges.mutants,
        exact_runs: badges.q8_runs,
        record_bytes: q8.record,
        value_bytes: super::RECORD_VALUES,
        mask_bytes: super::RECORD_MASK,
        acknowledged: badges.acknowledged,
        kills: badges.kills,
        lost: badges.lost,
        memory_samples: memory.samples,
        memory_operations: memory.operations,
        faster_both: badges.faster_twice,
        speed_cases: badges.cases,
        core_edges: core
            .links
            .iter()
            .map(|&(a, b)| (core.parts[a].krate.clone(), core.parts[b].krate.clone()))
            .collect(),
        toolchain,
        release: super::RELEASE.to_owned(),
    })
}

fn goal() -> Result<String> {
    let source = fs::read_to_string("docs/GOAL.md")?;
    let mut paragraphs = source.split("\n\n");
    if paragraphs.next() != Some("# Goal") {
        return Err("docs/GOAL.md has an unexpected heading".into());
    }
    let sentence = paragraphs
        .next()
        .ok_or("docs/GOAL.md has no goal sentence")?;
    if !sentence.starts_with("The goal is a text AI ") || !sentence.ends_with('.') {
        return Err("docs/GOAL.md has an unexpected goal sentence".into());
    }
    Ok(sentence.to_owned())
}

fn substitute(template: &str, f: &Facts, goal: &str) -> Result<String> {
    let mut text = template.to_owned();
    for (token, value) in [
        ("__PACKAGES__", f.packages),
        ("__COMMITMENTS__", f.commitments),
        ("__MUTANTS__", f.mutants),
        ("__EXACT_RUNS__", f.exact_runs),
        ("__RECORD_BYTES__", f.record_bytes),
        ("__VALUE_BYTES__", f.value_bytes),
        ("__MASK_BYTES__", f.mask_bytes),
        ("__ACKNOWLEDGED__", f.acknowledged),
        ("__KILLS__", f.kills),
        ("__LOST__", f.lost),
        ("__MEMORY_SAMPLES__", f.memory_samples),
        ("__MEMORY_OPERATIONS__", f.memory_operations),
        ("__FASTER_BOTH__", f.faster_both),
        ("__SPEED_CASES__", f.speed_cases),
    ] {
        text = text.replace(token, &value.to_string());
    }
    text = text
        .replace("__RELEASE__", &f.release)
        .replace("__TOOLCHAIN__", &f.toolchain)
        .replace("__GOAL__", goal);
    if text.contains("__") {
        return Err("an unresolved placeholder remains in a V2 template".into());
    }
    Ok(text)
}

fn allowed_paths() -> BTreeSet<String> {
    let mut allowed = BTreeSet::from([
        "README.md".to_owned(),
        "README-MULTIMEDIA.html".to_owned(),
        "docs/README-PRESENTATION.md".to_owned(),
    ]);
    for scene in SCENES {
        for suffix in ["light", "dark", "still-light", "still-dark"] {
            allowed.insert(format!("media/presentation/v2/{scene}-{suffix}.svg"));
        }
    }
    allowed
}

fn validate_inventory(outputs: &[(String, String)]) -> Result<()> {
    let found: BTreeSet<String> = outputs.iter().map(|(path, _)| path.clone()).collect();
    if found.len() != outputs.len() || found != allowed_paths() {
        return Err("V2 output inventory differs from its exact allowlist".into());
    }
    Ok(())
}

fn check_markup(name: &str, text: &str) -> Result<()> {
    let lower = text.to_ascii_lowercase();
    for bad in [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "<form",
        "<foreignobject",
        "javascript:",
        "onerror=",
        "onload=",
        "onclick=",
        "@import",
        "src=\"http",
        "src='http",
        "srcset=\"http",
        "srcset='http",
        "url(http",
    ] {
        if lower.contains(bad) {
            return Err(format!("{name}: active or remote markup {bad}").into());
        }
    }
    if text.contains("__") {
        return Err(format!("{name}: unresolved placeholder").into());
    }
    if name.ends_with(".svg") && (!text.contains("<title") || !text.contains("<desc")) {
        return Err(format!("{name}: missing accessible title or description").into());
    }
    if name.contains("-still-") && (lower.contains("@keyframes") || lower.contains("<animate")) {
        return Err(format!("{name}: a still file contains active animation").into());
    }
    Ok(())
}

fn outputs() -> Result<Vec<(String, String)>> {
    check_brand()?;
    let f = facts()?;
    let goal = goal()?;
    let readme = substitute(README, &f, &goal)?;
    let html = substitute(HTML, &f, &goal)?;
    if !readme.starts_with("# GEL RAM\n")
        || !readme.contains(MARKER)
        || !readme.contains("README-CLASSIC.md")
        || !readme.contains(&goal)
    {
        return Err("V2 README lacks its title, marker, archive link or canonical goal".into());
    }
    let mut out = vec![
        ("README.md".to_owned(), readme),
        ("README-MULTIMEDIA.html".to_owned(), html),
        ("docs/README-PRESENTATION.md".to_owned(), GUIDE.to_owned()),
    ];
    out.extend(readme_visuals_v2::assets(&f));
    validate_inventory(&out)?;
    for (name, text) in &out {
        check_markup(name, text)?;
    }
    Ok(out)
}

fn check_archives() -> Result<()> {
    for (path, expected) in ARCHIVES {
        if hash(path)? != *expected {
            return Err(format!("classic archive changed: {path}").into());
        }
    }
    Ok(())
}

fn check_brand() -> Result<()> {
    if hash(BRAND_PATH)? != BRAND_SHA256 {
        return Err("the original project brand image changed".into());
    }
    Ok(())
}

fn check_exact(name: &str, found: &str, expected: &str) -> Result<()> {
    if found != expected {
        return Err(format!("generated file differs: {name}").into());
    }
    Ok(())
}

fn check_legacy_assets() -> Result<()> {
    // V2 still links the detailed V1 figures. Preserve their original
    // source-to-picture gate as well as the frozen historical-media hashes.
    // This is intentionally read-only; a changed input needs a reviewed
    // migration, never an implicit rewrite of the classic edition.
    for (name, expected) in super::assets()? {
        let found = fs::read_to_string(&name)?;
        check_exact(&name, &found, &expected)?;
    }
    Ok(())
}

pub(super) fn run(write: bool) -> Result<()> {
    check_archives()?;
    check_legacy_assets()?;
    let media = super::check_media()?;
    let outputs = outputs()?;
    if write {
        // The entire inventory and all facts are validated before any write.
        // No caller can supply a path, and existing symlink outputs are refused.
        for (name, _) in &outputs {
            if fs::symlink_metadata(name).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!("refuse a symlink output: {name}").into());
            }
        }
        for (name, text) in &outputs {
            if let Some(parent) = Path::new(name)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(name, text)?;
        }
    }
    let mut different = Vec::new();
    for (name, expected) in &outputs {
        match fs::read_to_string(name) {
            Ok(found) if check_exact(name, &found, expected).is_ok() => {}
            _ => different.push(name.as_str()),
        }
    }
    if !different.is_empty() {
        return Err(format!("V2 presentation differs ({})", different.join(", ")).into());
    }
    check_archives()?;
    check_legacy_assets()?;
    if super::check_media()? != media {
        return Err("historical media changed during V2 generation".into());
    }
    check_brand()?;
    if write {
        println!(
            "README_PRESENTATION=BUILT_V2 exact classic archives and historical media preserved"
        );
    } else {
        println!("README_PRESENTATION=UNCHANGED V2 exact files, classic archives and historical media verified");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_the_registry_cites_occurs_once() {
        // `xtask claims` refuses a cited sentence that occurs twice; an
        // alternative text that repeats one would fail there, so it fails here first.
        let claims = fs::read_to_string("xtask/src/claims.rs").unwrap();
        let fold = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let readme = fold(&substitute(README, &facts().unwrap(), &goal().unwrap()).unwrap());
        let mut cited = 0;
        for entry in claims.split("Citation {").skip(1) {
            if !entry.contains("file: \"README.md\"") {
                continue;
            }
            let words = entry
                .split_once("words: \"")
                .and_then(|(_, rest)| rest.split_once("\",\n"))
                .map(|(w, _)| w.replace("\\\"", "\""))
                .unwrap();
            assert_eq!(readme.matches(&fold(&words)).count(), 1, "{words}");
            cited += 1;
        }
        assert!(cited >= 10, "{cited} cited README sentences found");
    }
    #[test]
    fn an_appended_suffix_cannot_pass_full_file_validation() {
        let expected = substitute(README, &facts().unwrap(), &goal().unwrap()).unwrap();
        check_exact("README.md", &expected, &expected).unwrap();
        let changed = format!("{expected}\n## Handwritten tail\nnot generated\n");
        assert!(check_exact("README.md", &changed, &expected).is_err());
        assert!(check_exact("README.md", &expected[1..], &expected).is_err());
    }

    #[test]
    fn exact_output_allowlist_rejects_extra_and_duplicate_paths() {
        let good = outputs().unwrap();
        validate_inventory(&good).unwrap();
        let mut extra = good.clone();
        extra.push(("LICENSE".to_owned(), "replacement".to_owned()));
        assert!(validate_inventory(&extra).is_err());
        let mut duplicate = good;
        duplicate.push(duplicate[0].clone());
        assert!(validate_inventory(&duplicate).is_err());
    }

    #[test]
    fn classic_archives_retain_their_exact_original_bytes() {
        check_archives().unwrap();
        check_legacy_assets().unwrap();
        assert_eq!(ARCHIVES.len(), 3);
        for (path, _) in ARCHIVES {
            assert!(!allowed_paths().contains(*path));
        }
    }

    #[test]
    fn v2_sources_and_outputs_are_complete_and_script_free() {
        let out = outputs().unwrap();
        assert_eq!(out.len(), 39);
        for (name, text) in out {
            check_markup(&name, &text).unwrap();
        }
        assert!(check_markup("README.md", "<script>alert(1)</script>").is_err());
        assert!(check_markup("README.md", "<img src=\"https://example.test/x\">").is_err());
        assert!(check_markup("README.md", "__MISSING__").is_err());
    }
}
