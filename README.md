# GEL RAM

<!-- GEL_MULTIMEDIA_PRESENTATION_V2 -->

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/hero-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/hero-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/hero-dark.svg">
  <img src="media/presentation/v2/hero-light.svg" width="720" alt="Original GEL RAM logo with an illustrative 3D scene.">
</picture>

**Public memory tools in Rust. One record, four exact views.**

[Run](#check-it-yourself) · [Explore](#explore) · [Watch](#see-it-in-action) · [Docs](#documentation) · [Classic](README-CLASSIC.md) · [HTML](README-MULTIMEDIA.html)

The author reports private encoding and answering. Animation speed is not measured runtime.

<a id="check-it-yourself"></a>

## Run

```sh
git clone https://github.com/Gelram-project/gel-ram.git
cd gel-ram
rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy
cargo fetch --locked
cargo run --locked --offline --release -p gel-live-lab -- --literal README.md
```

Expected: `ROUNDTRIP=4/4 DIFFERENT_BITS=0` · `TAMPER=REJECTED`.

<details><summary>Setup, commands and limits</summary>

With [Git](https://git-scm.com/) and [rustup](https://rustup.rs) installed, run each line separately. Setup downloads the repository and toolchain; the examples then run offline.
No independent run on a second machine has been reported yet: [post yours in issue #20](https://github.com/Gelram-project/gel-ram/issues/20).

Look for `ROUNDTRIP=4/4 DIFFERENT_BITS=0` and `TAMPER=REJECTED`. This first example checks literal bytes.

<details><summary>Run the comparison, mutation, crash and complete verification checks</summary>

```sh
cargo run --locked --offline --release -p gel-phase-quad --example quad_compare
cargo run --locked --offline -p xtask -- mutation-matrix
cargo run --locked --offline -p xtask -- crash-series 20
cargo run --locked --offline -p xtask -- verify
```

</details>

<details><summary>What each line shows, and its limit</summary>

No model and no private data are involved.

| Command | Line to look for | What it shows | Its limit |
|:---|:---|:---|:---|
| `--literal` | `ROUNDTRIP=4/4 DIFFERENT_BITS=0`, `TAMPER=REJECTED` | The first 1,024 bytes of any file you name, placed in one record; all four views give them back bit for bit, and a copy with one changed byte is refused | Your bytes as they are, not knowledge printing: no meaning and no search |
| `quad_compare` | `Q8_QUAD_EXACT=PASS SEMANTIC_ACCURACY=NOT_MEASURED` | 512 synthetic records; each view's score equals the score of a separate reference copy, bit for bit | Meaning is not measured; one plain copy can still be read faster than the shared record |
| `mutation-matrix` | `MUTATION_MATRIX=PASS mutants=179` | Each changed copy in the matrix, over the three public file formats, is refused under the original SHA-256 | A finite set of changes, not every possible one |
| `crash-series 20` | `CRASH_SERIES=PASS` with `acknowledged_lost=0` | Evidence Lab is killed 20 times at random while it writes; nothing it confirmed is lost | Recorded on Linux; `verify` runs it on Unix hosts only; a process kill, not a power cut |
| `verify` | `GEL_VERIFY_ALL=PASS` | The workspace tests and public gates, with short forms of the runs above | Crash series on Unix hosts only; the private build is not in this checkout |

</details>

The literal input must be a non-empty regular file of at most 64 MiB; symlinks are refused. The record holds up to its first 1,024 bytes.

<details><summary>Visual command reference</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/terminal-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/terminal-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/terminal-dark.svg"><img alt="Drawn, what to look for: --literal: ROUNDTRIP=4/4 DIFFERENT_BITS=0, TAMPER=REJECTED; quad_compare: Q8_QUAD_EXACT=PASS SEMANTIC_ACCURACY=NOT_MEASURED; mutation-matrix: MUTATION_MATRIX=PASS mutants=179; crash-series 20: CRASH_SERIES=PASS with acknowledged_lost=0; verify: GEL_VERIFY_ALL=PASS." src="media/presentation/terminal-light.svg" width="1200"></picture>

</details>

</details>

## Explore

<a id="one-record-four-exact-views"></a>

### Q8

<a href="docs/evidence-q8-current/README.md" aria-label="Open the recorded Q8 evidence">
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/q8-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/q8-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/q8-dark.svg">
  <img src="media/presentation/v2/q8-light.svg" width="720" alt="Diagram of the Q8 payload and mask, with four equivalent read views sharing a stored record.">
</picture>
</a>

[Still](media/presentation/v2/q8-still-light.svg)

<a id="follow-the-read-path"></a>

### Read path

<a href="media/gifs/07-literal.txt" aria-label="Open the literal-byte transcript">
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/read-path-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/read-path-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/read-path-dark.svg">
  <img src="media/presentation/v2/read-path-light.svg" width="720" alt="The literal example follows a file through one Q8 record, four byte reconstructions and a changed-copy refusal. This is not language generation.">
</picture>
</a>

[Still](media/presentation/v2/read-path-still-light.svg)

<a id="exact-bytes-or-a-refusal"></a>

### Integrity

<a href="media/gifs/05-integrity.txt" aria-label="Open the integrity-rejection transcript">
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/integrity-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/integrity-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/integrity-dark.svg">
  <img src="media/presentation/v2/integrity-light.svg" width="720" alt="The SHA-256 computed from the bytes is compared with the retained pin. Matching bytes can be accepted; a changed copy is refused.">
</picture>
</a>

[Still](media/presentation/v2/integrity-still-light.svg)

<a id="a-killed-process-loses-nothing-it-confirmed"></a>

### Restart

<a href="docs/evidence-crash/crash-series-linux.txt" aria-label="Open the recorded process-kill results">
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/restart-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/restart-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/restart-dark.svg">
  <img src="media/presentation/v2/restart-light.svg" width="720" alt="Recorded process-kill experiment, separating acknowledged snapshots from unfinished work. Power interruption was not tested.">
</picture>
</a>

[Still](media/presentation/v2/restart-still-light.svg)

<a id="the-public-checks-drawn-from-their-files"></a>

### Evidence

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/evidence-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/evidence-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/evidence-dark.svg">
  <img src="media/presentation/v2/evidence-light.svg" width="720" alt="Separate recorded evidence sets for Q8 comparisons, format mutations and memory samples. Their counts describe different checks.">
</picture>

[Still](media/presentation/v2/evidence-still-light.svg)

<a id="speed-timed-against-v061"></a>

### Performance

<a href="docs/speed-results/2026-11-04-reruns/README.md" aria-label="Open the recorded speed reruns">
<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/speed-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/speed-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/speed-dark.svg">
  <img src="media/presentation/v2/speed-light.svg" width="720" alt="Cases faster beyond their own baseline noise bands in both retained runs. Other cases are not all regressions. Measurements came from one host.">
</picture>
</a>

[Still](media/presentation/v2/speed-still-light.svg)

<a id="the-memory-core"></a>

### Architecture

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/architecture-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/architecture-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/architecture-dark.svg">
  <img src="media/presentation/v2/architecture-light.svg" width="720" alt="Seven memory-core components and the Cargo dependencies among them, with the independent components shown separately.">
</picture>

[Still](media/presentation/v2/architecture-still-light.svg)

<a id="public-tools-and-the-research-goal"></a>

### Scope

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/presentation/v2/scope-still-dark.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="media/presentation/v2/scope-still-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="media/presentation/v2/scope-dark.svg">
  <img src="media/presentation/v2/scope-light.svg" width="720" alt="Three boundaries: public verifiable memory tools, author-reported private encoding and answering, and the text AI research goal.">
</picture>

[Still](media/presentation/v2/scope-still-light.svg)

<a id="see-it-in-action"></a>

## Watch

Six edited 12-second replays; playback speed is not runtime.

<a id="01--your-bytes-one-record-four-views-back"></a>

### 01 · Literal bytes

<a href="media/gifs/07-literal-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/07-literal-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/07-literal-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/07-literal-dark.gif"><img alt="Your bytes. One record. Four views back." src="media/gifs/07-literal-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/07-literal.txt)

<a id="02--exact-quotes-a-verifiable-restart"></a>

### 02 · Quotes and restart

<a href="media/gifs/01-evidence-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/01-evidence-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/01-evidence-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/01-evidence-dark.gif"><img alt="Exact quotes. A verifiable restart." src="media/gifs/01-evidence-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/01-evidence.txt)

<a id="03--changed-source-old-citation-refused"></a>

### 03 · Stale citation

<a href="media/gifs/02-stale-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/02-stale-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/02-stale-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/02-stale-dark.gif"><img alt="Changed source. Old citation refused." src="media/gifs/02-stale-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/02-stale.txt)

<a id="04--backup-inspect-restore"></a>

### 04 · Backup and restore

<a href="media/gifs/03-backup-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/03-backup-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/03-backup-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/03-backup-dark.gif"><img alt="Backup. Inspect. Restore." src="media/gifs/03-backup-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/03-backup.txt)

<a id="05--one-command-inspect-every-result"></a>

### 05 · Reproduce

<a href="media/gifs/04-reproduce-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/04-reproduce-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/04-reproduce-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/04-reproduce-dark.gif"><img alt="One command. Inspect every result." src="media/gifs/04-reproduce-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/04-reproduce.txt)

<a id="06--changed-bytes-retained-pin-refusal"></a>

### 06 · Integrity

<a href="media/gifs/05-integrity-light.gif"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="media/gifs/05-integrity-dark.png"><source media="(prefers-reduced-motion: reduce)" srcset="media/gifs/05-integrity-light.png"><source media="(prefers-color-scheme: dark)" srcset="media/gifs/05-integrity-dark.gif"><img alt="Changed bytes. Retained pin. Refusal." src="media/gifs/05-integrity-light.gif" width="1000" loading="lazy"></picture></a>

[Transcript](media/gifs/05-integrity.txt)

<details><summary>Replay sources and stills</summary>

Six edited 12-second replays of recorded public-tool runs; the pacing is not execution time. Each preview now uses the full available column. Open a replay to inspect its original terminal output.

[Static view](media/gifs/STATIC.md) · [Original source and hashes](media/gifs/MANIFEST.txt)

**01 · Literal bytes.** [Transcript](media/gifs/07-literal.txt) · [Light full size](media/gifs/07-literal-light.gif) · [Dark full size](media/gifs/07-literal-dark.gif) · [Still frame](media/gifs/07-literal-light.png)

**02 · Quotes and restart.** [Transcript](media/gifs/01-evidence.txt) · [Light full size](media/gifs/01-evidence-light.gif) · [Dark full size](media/gifs/01-evidence-dark.gif) · [Still frame](media/gifs/01-evidence-light.png)

**03 · Stale citation.** [Transcript](media/gifs/02-stale.txt) · [Light full size](media/gifs/02-stale-light.gif) · [Dark full size](media/gifs/02-stale-dark.gif) · [Still frame](media/gifs/02-stale-light.png)

**04 · Backup and restore.** [Transcript](media/gifs/03-backup.txt) · [Light full size](media/gifs/03-backup-light.gif) · [Dark full size](media/gifs/03-backup-dark.gif) · [Still frame](media/gifs/03-backup-light.png)

**05 · Reproduce.** [Transcript](media/gifs/04-reproduce.txt) · [Light full size](media/gifs/04-reproduce-light.gif) · [Dark full size](media/gifs/04-reproduce-dark.gif) · [Still frame](media/gifs/04-reproduce-light.png)

**06 · Integrity.** [Transcript](media/gifs/05-integrity.txt) · [Light full size](media/gifs/05-integrity-light.gif) · [Dark full size](media/gifs/05-integrity-dark.gif) · [Still frame](media/gifs/05-integrity-light.png)

</details>

<a id="documentation"></a>

## Docs

<details><summary>Mechanisms, evidence and limits</summary>

**An inspectable memory core in Rust. Store a record once, read it through four exact views, and verify the bytes you get back.**

This public repository contains the memory formats, readers, integrity checks and reproduction tools. The author reports private knowledge encoding and an answering build. The public command examples use your bytes or synthetic records.

*The diagrams illustrate mechanisms. Animation speed is not measured runtime. Reduced-motion preferences select still diagrams; each new diagram also has a direct still-image link.*

[Still header](media/presentation/v2/hero-still-light.svg)

### Public scope and research goal

[Still scope diagram](media/presentation/v2/scope-still-light.svg)

The goal is a text AI that holds a free conversation in Polish and English: it answers in sentences of its own, not pasted excerpts, from what it holds, shows the source it relied on, and says it does not know when it holds nothing on the question.

The text AI is a goal, not a result ([the goal](docs/GOAL.md)). Hardware-level memory computation and power-cut durability of snapshots and of the record history are `NOT_ESTABLISHED` ([claim registry](docs/CLAIMS.md)).

<details><summary>What is public and what is private, in words</summary>

| Status | What it covers |
|:---|:---|
| **You can check it here** | One record read back exactly through four views; a changed byte refused; a killed process losing nothing it confirmed. One command each, [below](#check-it-yourself). |
| **Private** | The author reports retaining text encoding and an answering build privately. [9 published commitments](docs/COMMITMENTS.md) list digests described by the author as covering private source trees, data sets, a sealed sample and the target Q8 Quad quantizer as of their dates; only their labels say what each holds. The matching manifests and files are not public, so those descriptions and functions are not independently verified here. |
| **Not established** | The text AI, hardware-level memory computation and power-cut durability of snapshots and of the record history; see the line above. |

</details>

### Q8 contract

The moving paths show alternative ways to read the same stored values. They do not represent parallel processors or extra stored knowledge.

[Still diagram](media/presentation/v2/q8-still-light.svg)

One record, 1,152 bytes, read four ways, each bit for bit. [Contract](docs/Q8-QUAD.md) · [the recorded runs](docs/evidence-q8-current/README.md)

<details><summary>What the four views are, and what they are not</summary>

A record is held once, in 1,152 bytes of memory on the tested ABI. A view reads
the same values in another fixed arrangement; each of the four views scores exactly as a separate, fully
written-out copy would, bit for bit, and four such copies would take 4,608 bytes.
Four views are not four independent memories, four votes or a speedup.

</details>

<details><summary>Original Q8 diagrams and full recorded comparison</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/q8-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/q8-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/q8-dark.svg"><img alt="What a Q8 record holds: 1,024 values of one byte each plus a 128-byte mask, one bit per value, make 1,152 bytes in memory, held once. Four views read that same record, each exactly as its own full copy would; four copies would take 4,608 bytes. Not four memories, votes or a speedup." src="media/presentation/q8-light.svg" width="1200"></picture>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/record-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/record-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/record-dark.svg"><img alt="One stored Q8 record: 1,024 one-byte values and a 128-byte activity mask, 1,152 bytes, read through four equivalent views without four copies. Four packed copies would take 4,608 bytes; the reference layout used for checking takes 8,192 bytes. 48 of 48 recorded runs end with Q8_QUAD_EXACT=PASS; semantic accuracy is not measured. Record payload only, not process memory; not four independent memories." src="media/presentation/record-light.svg" width="1200"></picture>

</details>

### Literal readout

Follow a file through the literal example: up to its first 1,024 bytes enter one Q8 record, four views reconstruct those bytes, and a changed copy is checked for refusal. The diagram explains the command shown above.

[Literal example and its limits](docs/LIVE-LAB.md) · [Q8 contract](docs/Q8-QUAD.md) · [Still diagram](media/presentation/v2/read-path-still-light.svg)

### Integrity contract

[Still diagram](media/presentation/v2/integrity-still-light.svg)

Your quote comes back byte for byte; a changed byte is refused. [Evidence Lab guide](docs/EVIDENCE-LAB.md) · [as text](media/gifs/05-integrity.txt)

<details><summary>What Evidence Lab checks, and what a hash does not show</summary>

Evidence Lab (`gel-evidence`), the public collection tool, works on your own
UTF-8 files: each quotation comes back byte for byte with its byte range, a
replaced document's old citation is refused, and a saved snapshot with one
changed byte fails to load under the SHA-256 you kept. A matching hash shows
these are your bytes, not that the source is true or private: snapshots and
backups hold plain text ([backup contract](docs/BACKUP.md)). It is phrase lookup,
not question answering. Its demo,
`cargo run --locked --offline --release -p gel-live-lab --bin gel-evidence -- --demo`,
ends with `GEL_EVIDENCE_DEMO=PASS`.

</details>

<details><summary>Original citation and snapshot diagram</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/flow-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/flow-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/flow-dark.svg"><img alt="What happens to a citation, drawn in 3D: your document with an exact quote, a snapshot pinned by the SHA-256 you keep, a new process that reopens it with the same pin and passes, and a copy with one changed byte that is refused." src="media/presentation/flow-light.svg" width="1200"></picture>

</details>

### Recorded process kills

[Still diagram](media/presentation/v2/restart-still-light.svg)

200 random process kills in one recorded run: 0 of 2,683 confirmed snapshots lost. [Crash series](docs/CRASH-SERIES.md)

<details><summary>The recorded series in words</summary>

In the recorded series Evidence Lab was killed at random moments in 200 trials:
0 of 2,683 acknowledged snapshots were lost, none was partial, and every trial
resumed to the uninterrupted result ([crash series](docs/CRASH-SERIES.md)).
Write failures, denied permissions and a full disk leave the previous snapshot
intact ([fault tests](docs/PUBLICATION-FAULT-TESTS.md)).

</details>

<details><summary>Full crash experiment and recorded scope</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/crash-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/crash-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/crash-dark.svg"><img alt="One recorded crash series on the author's Linux machine (ext4, 2026-09-29): in each of 200 trials a collection growing to 24 snapshots was killed with SIGKILL at a random moment within 344 ms. 2,683 snapshots were acknowledged before the kills; 0 were lost and 0 were partial, and 200 of 200 trials resumed to the uninterrupted result. 153 kills came in the middle of a publication. A process kill, not a power cut: power-loss durability is not established." src="media/presentation/crash-light.svg" width="1200"></picture>

</details>

### Evidence sources

Read these as separate evidence sets. A successful record comparison, a format mutation and a memory sample answer different questions.

[Still diagram](media/presentation/v2/evidence-still-light.svg)

Every changed copy refused under its original SHA-256; CI requires every mapped property on three platforms, Unix-only tests exempt on Windows. [CI evidence](docs/CI-EVIDENCE.md)

<details><summary>Where these images come from</summary>

Both images are drawn from the committed mutation report and the property map when the README is built; the presentation check fails if either file changes without a rebuild. The map shows the rule CI enforces, not the outcome of one run ([CI evidence](docs/CI-EVIDENCE.md)).

</details>

<details><summary>Detailed mutation chart and CI property map</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/bars-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/bars-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/bars-dark.svg"><img alt="Format mutation matrix: rejected and accepted rows per public format in the committed report, and how many rows matched their expected verdict." src="media/presentation/bars-light.svg" width="1200"></picture>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/wall-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/wall-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/wall-dark.svg"><img alt="Property map across CI platforms: one cell per documented property on Linux, macOS and Windows. Every mapped test must run and pass exactly once on each platform; declared Unix-only tests are exempt on Windows." src="media/presentation/wall-light.svg" width="1200"></picture>

</details>

### Timing scope

**100 of 133 cases** were faster beyond their own A/A noise bands in both retained runs. This comparison is from one machine, with the baseline and conditions documented below.

[Still diagram](media/presentation/v2/speed-still-light.svg)

Each case timed against two copies of the baseline, then once more with no other work running; most are faster, some slower. [Re-runs](docs/speed-results/2026-11-04-reruns/README.md)

<details><summary>What came in 0.7, in words</summary>

- **No third-party packages:** every one of the 14 packages in `Cargo.lock` is a crate of this checkout. SHA-256 and Unicode normalization are written here; SHA-256 alone runs at 0.28 and 0.39 of the speed of v0.6.1, which used the processor's SHA instructions.
- **One Unicode version:** normalization followed Unicode 16.0.0, the version the then pinned Rust 1.85.0 standard library used for lowercasing and word splitting, and passed every line of the Unicode normalization test file.
- **The same output bits, faster:** each speed change was timed against two copies of the baseline, and every run printed the same output digest, apart from the whole-tree gates, which count the files of their own tree ([v0.7.0 in the roadmap](docs/ROADMAP.md#v070)).

</details>

<details><summary>Detailed per-program chart and second timing run</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/speed-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/speed-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/speed-dark.svg"><img alt="Timing set 2026-10-20-against-v0.6.1: v0.6.1 against main at 876247f, the first v0.7 speed package. 133 timed cases in 23 of 24 timing programs, one row per program in name order: the range from the lowest to the highest v0.6.1 median time divided by the new one over the cases of the program, and their median, on a log scale centred at 1 over the widest A/A noise band of those cases. Cases are grouped by timing program; per-case results are in docs/speed-results/2026-10-20-against-v0.6.1. 103 cases are faster beyond their A/A band, 18 slower beyond it (SHA-256 alone at 0.28 and 0.39) and 12 inside it. 22 of 23 timed programs printed the same output digest in all three trees. speed_top1_many has only a manifest: its API does not exist in v0.6.1, so the example does not build there. speed_tree_gates prints DIFFERENT_OUTPUT because it counts the files of the tree it runs in, and the two trees differ. Machine: AMD Ryzen AI 9 HX 370, 24 hardware threads, 94 GiB RAM, Linux 6.17; load average 2.7 at the start, 12.6 to 19.4 at the end, from other work on the machine; not pinned to cores. Ratios of different programs are not comparable with each other; the output digests, not the timings, are the claim." src="media/presentation/speed-light.svg" width="1200"></picture>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/rerun-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/rerun-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/rerun-dark.svg"><img alt="The same 133 cases, timed twice against v0.6.1, each against its own A/A band: 103 faster, 12 inside, 18 slower on 2026-10-20; 105 faster, 4 inside, 24 slower on 2026-11-04; 100 of the 103 faster again (102 with a ratio above 1). A/A noise 0.04 → 0.004. One machine, not pinned to cores." src="media/presentation/rerun-light.svg" width="1200"></picture>

</details>

</details>

<a id="new-in-09-and-in-08"></a>

<details><summary>Components and changes</summary>

Seven core parts, with the actual Cargo relationships among them. This view is a subset of the 14 local packages. The author reports further private work.

[Still diagram](media/presentation/v2/architecture-still-light.svg)

<details><summary>Each part, and the test that checks it</summary>

| Part | What it does | Check it |
|:---|:---|:---|
| Bit record (`gel-orb`) | One fixed 128-byte record of 1,024 bits, 64-byte aligned; its bytes round-trip exactly | `exact_byte_roundtrip` · [format](docs/FORMAT.md) |
| Store (`gel-store`) | `.gel` v2 files carry a CRC64 over the header and over the payload; in the tests every single header bit flip, every payload byte flip and every truncation is rejected, and so is an older or equal save counter | `every_payload_byte_flip_is_rejected` · `generation_rollback_and_equal_generation_are_rejected` |
| Reader (`gel-reader`) | One comparison of two records returns 16 judgments at once, not 16 independent measurements; a search that stops early returns exactly the same top-K matches as a full scan | `progressive_top_k_is_exactly_equal_to_full_top_k` · [Reader16](docs/READER16.md) |
| Rebuild (`gel-structural`) | With its stored parent record, the XOR of the differing bits gives back the exact record; a missing parent or an invalid depth is refused, a wrong parent is not detected | `exact_xor_roundtrip_is_bit_identical` · [contract](docs/STRUCTURAL-CODEC.md) |
| History (`gel-history`) | Each state of one record is stored as a copy or as the XOR difference from the state before, at most two differences from a copy, and is rebuilt bit for bit | `long_history_is_exact_and_residual_depth_never_exceeds_two` · [contract](docs/RECORD-HISTORY.md) |
| Q8 record (`gel-phase-quad`) | One 1,152-byte record read through four equivalent views, each score equal to the reference bit for bit | `storage_is_1152_bytes_and_every_bit_survives` · [contract](docs/Q8-QUAD.md) |
| Memory cost (`gel-physics`) | Pointer-chase latency and read bandwidth of your own RAM from 48 KiB to 256 MiB; nanoseconds and GiB/s only, compared within one machine | `cargo run --locked --offline --release -p gel-physics -- 5` · [method](docs/PERFORMANCE.md) |

`cargo test --locked --offline -p CRATE` runs the tests named here; `cargo run --locked --offline --release -p gel-cli -- selftest` checks the first four parts in one run (`GEL_SELFTEST_V2=PASS`).

</details>

<details><summary>Original dependency drawing</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/core-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/core-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/core-dark.svg"><img alt="The 7 parts of the memory core and the 5 dependencies their Cargo.toml files declare among them: Store, Reader and Rebuild build on Bit record; History builds on Bit record and Rebuild. Q8 record and Memory cost stand alone." src="media/presentation/core-light.svg" width="1200"></picture>

</details>

### Release details

<details><summary>What changed, in words</summary>

- **New in 0.9, a filtered witness block and faults of saved files:** `xtask witness NEW_DIR` has run the six short public checks since 0.7 (the two kill series only on Unix; elsewhere they are SKIPPED). It now writes one block with the facts of the host, a filter replaces six kinds of value in the step lines (this host's names, the user's names, absolute paths, IP and MAC addresses, serial numbers), and a separate check refuses the block if this host's names, the user's names or the directories of the run remain anywhere in it, except a host or user named like the system itself in the fact lines. The step logs beside the block are not filtered, paths and addresses of other machines are removed only as far as the filter recognises them, and no block is retained yet, from the author's host or any other ([check on your hardware](docs/CHECK-ON-YOUR-HARDWARE.md)). 20 tests in three new files (four of them Unix-only) cut the saved files of gel-history, gel-store and gel-source at every byte (a store of version 1 past its header; a collection over 1 MiB at 12 chosen lengths), damage them without changing their length, race two child processes on one path, stop or kill a save and restart, and read beside a writer; none is a power-loss test ([faults of saved files](docs/PUBLICATION-FAULT-TESTS.md#faults-of-saved-files-on-disk-and-between-processes)).
- **New in 0.9, memory and CI reports on record:** `xtask memory-run`, on Linux, starts each of eight operations, the control among them, as a child process and records payload, peak mapped and resident memory, page faults and threads; one record of a public revision is kept, nine processes of each of eight operations, 72 samples, on one machine, process-wide, with no time recorded ([memory record](docs/memory-results/2026-11-08/README.md)). Sanitized CI reports of a third revision are kept and checked by `xtask ci-evidence-recorded`; they are hosted CI runs of one revision each, not an independent second host, and their strict comparison found 11 undeclared platform-only tests, declared since ([recorded reports](docs/evidence-ci/README.md), [release notes](RELEASE-NOTES-v0.9.0.md)).
- **New in 0.8, programs and files name their license:** the eight tool programs answer `--version` and `--license` (the `xtask` runner does not); every GEL RAM-owned Rust source file begins with a two-line license header (the generated Unicode tables are third-party data with their own notice); `gel-license check DIR` reports whether a copy kept the license, the Required Notice (the attribution line in NOTICE), those headers and the Unicode notice, not that every notice was kept. The license guides now follow the words of the LICENSE ([v0.8.0 in the roadmap](docs/ROADMAP.md#v080)).

</details>

<details><summary>Detailed visual reference</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/glance-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/glance-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/glance-dark.svg"><img alt="Versions 0.8 and 0.9 at a glance. New in 0.9: 20 fault tests of saved files, 4 Unix-only, no power-loss test; 72 memory samples of 8 operations, one machine, process-wide, untimed; 6 kinds of value replaced in witness step lines. Since 0.8: 8 tool programs answer --version and --license." src="media/presentation/glance-light.svg" width="1200"></picture>

</details>

</details>

<a id="private-work-fixed-in-time"></a>
<a id="using-gel-ram"></a>
<a id="about"></a>

<details><summary>License and project</summary>

### Private commitments

Author-reported private files; published SHA-256 commitments await matching manifests and files. [Commitments](docs/COMMITMENTS.md)

<details><summary>What a commitment shows, and what it does not</summary>

A [commitment](docs/COMMITMENTS.md) publishes the SHA-256 of an author-reported private manifest.
Verification requires a manifest matching the published SHA-256 and its files to pass `xtask commitment-check`. The digest alone does not verify the files' existence, functionality or correctness. The author's own measurements are in [measured progress](docs/MEASURED-PROGRESS.md); nobody else has re-run them.

</details>

<details><summary>Detailed visual reference</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/pledges-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/pledges-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/pledges-dark.svg"><img alt="9 published commitments, 2026-10-20 to 2026-11-05: author-reported private manifests, displayed by the first 8 hex characters of each SHA-256 with author-supplied directory and file counts. Verification needs matching manifests and files; digests alone do not verify existence, functionality or correctness." src="media/presentation/pledges-light.svg" width="1200"></picture>

</details>

### License terms

Source-available: noncommercial use and evaluation are allowed; Monetized Use needs a written Commercial Agreement first; the [LICENSE](LICENSE) controls.

<details><summary>The license in words</summary>

GEL RAM uses the GEL RAM Noncommercial Reciprocal License 1.0: source-available,
not an OSI-approved open-source license. You may reproduce, run, study, modify
and share it for Noncommercial Purposes, keeping the LICENSE, all copyright
notices and every `Required Notice:` line with each copy; private noncommercial
changes may stay private. Anyone, including a company, may evaluate it in a
non-production environment solely to assess, learn about, validate, or decide
whether to obtain commercial rights, with no fixed time limit. Monetized Use is
use that "directly or indirectly receives, earns, enables, supports, protects, or
is intended to produce money or other material financial benefit for You or
another person", including donations, tips, crowdfunding or sponsorships received
because of a GEL RAM-based activity; it needs a written Commercial Agreement
signed by the Licensor and by you before it begins: `gelram.licensing@gmail.com`.
`gel-license use ANSWERS_FILE` shows which LICENSE sentences apply to your
answers about one use; it is not legal advice. Code contributions for merge need
a [CLA 2.0](CLA.md) accepted by both sides.
This README adds no rights; the [LICENSE](LICENSE) controls
([licensing guide](LICENSING.md) · [license decision guide](docs/LICENSE-DECISION.md) · [commercial terms](COMMERCIAL-LICENSE.md) · [license pins](docs/LICENSE-PINS.md)).

</details>

<details><summary>Detailed visual reference</summary>

<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="media/presentation/phone/license-dark.svg"><source media="(max-width: 600px)" srcset="media/presentation/phone/license-light.svg"><source media="(prefers-color-scheme: dark)" srcset="media/presentation/license-dark.svg"><img alt="GEL RAM Noncommercial Reciprocal License 1.0 at a glance, quoted from LICENSE. Noncommercial use (section 3): 'a worldwide, non-exclusive, non-transferable, non-sublicensable, royalty-free copyright license to reproduce, run, study, modify, and share the Software for Noncommercial Purposes.' 'You may keep Noncommercial Modifications private without a time limit.' Evaluation, by anyone (sections 4 and 2): 'Any person or organization may evaluate the Software and may create Evaluation Modifications without payment and without a fixed evaluation deadline.' 'in a non-production environment solely to assess, learn about, validate, or decide whether to obtain commercial rights.' Money needs an agreement (section 5): 'No Monetized Use is licensed by these public terms.' 'Before beginning a Monetized Use, You must obtain a Commercial Agreement from the Licensor.' Every copy (section 8): 'each recipient receives this license, all copyright notices, and all plain-text lines beginning with `Required Notice:` supplied by the Licensor.' Commercial Agreements: gelram.licensing@gmail.com. A summary adds no rights; LICENSE controls (section 17)." src="media/presentation/license-light.svg" width="1200"></picture>

</details>

### Project and attribution

GEL RAM is an independent hobby and research project by **RR — GEL RAM Project**, developed with AI assistance; the author reports further private work outside this repository.
Third-party material keeps its own terms: the Rust Book fixture (MIT), the Unicode data files and the tables derived from them (Unicode License v3) and the quoted Wikipedia passages (CC BY-SA 4.0) ([third-party notices](THIRD-PARTY-NOTICES.md)).
[Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md) · [CLA privacy](CLA-PRIVACY.md) · [Media rights](media/RIGHTS.md)

</details>

<a id="previous-presentation"></a>

<details><summary>Documentation and archives</summary>

[Release notes v0.9.0](RELEASE-NOTES-v0.9.0.md)

| Start and use | Inspect and reproduce | Project |
|:---|:---|:---|
| [Project map](docs/START-HERE.md) | [Claim registry](docs/CLAIMS.md) | [Roadmap](docs/ROADMAP.md) |
| [Evidence Lab](docs/EVIDENCE-LAB.md) · [batch mode](docs/EVIDENCE-BATCH.md) | [Reproduction guide](docs/REPRODUCE.md) · [check on your hardware](docs/CHECK-ON-YOUR-HARDWARE.md) | [Release notes v0.9.0](RELEASE-NOTES-v0.9.0.md) |
| [Backup and restore](docs/BACKUP.md) | [Per-platform CI evidence](docs/CI-EVIDENCE.md) | [Publication status](CANDIDATE-STATUS.md) |
| [Your bytes in one record](docs/LIVE-LAB.md) | [Mutation matrix](docs/MUTATION-MATRIX.md) · [crash series](docs/CRASH-SERIES.md) | [Measured progress](docs/MEASURED-PROGRESS.md) |
| [License decision guide](docs/LICENSE-DECISION.md) | [External checks](docs/EXTERNAL-CHECKS.md) | [All media and their scope](media/INDEX.md) |

The [full-page edition](README-MULTIMEDIA.html) opens from your checkout in a browser; GitHub shows HTML files as source ([presentation guide](docs/README-PRESENTATION.md)).

### Preserved editions

The previous [README](README-CLASSIC.md), [full-page edition](README-MULTIMEDIA-CLASSIC.html) and [presentation guide](docs/README-PRESENTATION-CLASSIC.md) are preserved byte for byte. They describe their archived revision. Their original images and recordings remain in place.

</details>
