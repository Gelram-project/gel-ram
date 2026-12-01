# Multimedia README presentation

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
