// GEL RAM — GEL RAM Noncommercial Reciprocal License 1.0; see LICENSE and NOTICE.
// Required Notice: Copyright (C) 2026 RR — GEL RAM Project (gelram.licensing@gmail.com)
//! Fail-closed policy for the repository's deliberately restricted YAML profile.
//! This is not a general YAML parser: aliases, tags, quoted keys, flow-style
//! jobs/permissions, multiline keys and duplicate mappings require review.
//! Literal/folded script bodies are data, not permission or action declarations.
use std::collections::BTreeSet;

#[derive(Debug)]
struct Row {
    path: Vec<String>,
    value: String,
    line: usize,
}

fn uncomment(text: &str) -> Result<String, String> {
    let (mut single, mut double, mut escaped) = (false, false, false);
    let mut out = String::new();
    let mut previous_space = true;
    for c in text.chars() {
        if escaped {
            out.push(c);
            escaped = false;
            continue;
        }
        if double && c == '\\' {
            escaped = true;
        } else if c == '\'' && !double {
            single = !single;
        } else if c == '"' && !single {
            double = !double;
        } else if c == '#' && !single && !double && previous_space {
            break;
        }
        out.push(c);
        previous_space = c.is_whitespace();
    }
    if single || double || escaped {
        return Err("multiline or unbalanced quoted YAML is outside the policy profile".into());
    }
    Ok(out.trim_end().to_string())
}

fn rows(text: &str) -> Result<Vec<Row>, String> {
    if text.len() > 128 * 1024 || text.contains('\0') || text.lines().count() > 4096 {
        return Err("workflow size or encoding limit".into());
    }
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut block = None;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let indent = raw.bytes().take_while(|b| *b == b' ').count();
        if block.is_some_and(|at| raw.trim().is_empty() || indent > at) {
            continue;
        }
        block = None;
        let line = uncomment(raw)?;
        let body = line.trim();
        if body.is_empty() {
            continue;
        }
        if raw[..raw.len() - raw.trim_start().len()].contains('\t') || indent % 2 != 0 {
            return Err(format!(
                "line {}: use spaces and even indentation",
                index + 1
            ));
        }
        while stack.last().is_some_and(|(at, _)| *at >= indent) {
            stack.pop();
        }
        let (body, key_indent) = if let Some(body) = body.strip_prefix("- ") {
            stack.push((indent, format!("[{}]", index + 1)));
            if !body.contains(':') {
                // A sequence scalar cannot introduce a mapping. Anchored or
                // aliased sequence nodes are intentionally unsupported.
                if body.starts_with(['&', '*', '!', '{']) {
                    return Err("noncanonical sequence node".into());
                }
                continue;
            }
            (body, indent + 2)
        } else {
            (body, indent)
        };
        let (key, value) = body
            .split_once(':')
            .ok_or_else(|| format!("line {}: expected canonical YAML mapping", index + 1))?;
        let key = key.trim();
        if key.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        {
            return Err(format!("line {}: noncanonical YAML key", index + 1));
        }
        let value = value.trim();
        if value.starts_with(['&', '*', '!']) {
            return Err(format!(
                "line {}: YAML anchors, aliases and tags are not supported",
                index + 1
            ));
        }
        let mut path: Vec<String> = stack.iter().map(|(_, k)| k.clone()).collect();
        path.push(key.to_string());
        if path.len() > 32 || !seen.insert(path.clone()) {
            return Err(format!(
                "line {}: duplicate mapping or excessive nesting",
                index + 1
            ));
        }
        if (path == ["jobs"] || path.len() == 2 && path[0] == "jobs" || key == "steps")
            && !value.is_empty()
        {
            return Err(format!(
                "line {}: jobs and steps require block structure",
                index + 1
            ));
        }
        if key == "permissions" && !matches!(value, "" | "{}") {
            return Err(format!(
                "line {}: permissions require a block map or empty map",
                index + 1
            ));
        }
        out.push(Row {
            path,
            value: value.to_string(),
            line: index + 1,
        });
        if matches!(value, "|" | "|-" | "|+" | ">" | ">-" | ">+") {
            block = Some(key_indent);
        } else if value.starts_with(['|', '>']) {
            return Err(format!("line {}: unsupported scalar indicator", index + 1));
        }
        stack.push((key_indent, key.to_string()));
    }
    Ok(out)
}

fn scalar(value: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(v) = value
            .strip_prefix(quote)
            .and_then(|v| v.strip_suffix(quote))
        {
            return v;
        }
    }
    value
}

pub fn check(text: &str, file: &str) -> Result<(), String> {
    let rows = rows(text).map_err(|e| format!("{file}: {e}"))?;
    if !rows.iter().any(|r| r.path == ["permissions"]) || !rows.iter().any(|r| r.path == ["jobs"]) {
        return Err(format!(
            "{file}: explicit root permissions and jobs are required"
        ));
    }
    for row in &rows {
        let key = row.path.last().map(String::as_str).unwrap_or("");
        if key == "permissions" {
            let root = row.path.len() == 1;
            let job = row.path.len() == 3 && row.path[0] == "jobs";
            if !root && !job {
                return Err(format!("{file}:{} misplaced permissions", row.line));
            }
            let children: Vec<_> = rows
                .iter()
                .filter(|r| r.path.len() == row.path.len() + 1 && r.path.starts_with(&row.path))
                .collect();
            if row.value.is_empty() && children.is_empty() {
                return Err(format!("{file}:{} empty implicit permissions", row.line));
            }
            if row.value == "{}" && !children.is_empty() {
                return Err(format!(
                    "{file}:{} children of an inline empty map",
                    row.line
                ));
            }
            let release = file == ".github/workflows/binaries.yml"
                && row.path == ["jobs", "release", "permissions"]
                && rows.iter().any(|r| {
                    r.path == ["jobs", "release", "if"]
                        && scalar(&r.value) == "github.event_name == 'workflow_dispatch'"
                });
            for child in children {
                let permission = child.path.last().unwrap().as_str();
                if ![
                    "actions",
                    "attestations",
                    "checks",
                    "contents",
                    "deployments",
                    "discussions",
                    "id-token",
                    "issues",
                    "models",
                    "packages",
                    "pages",
                    "pull-requests",
                    "repository-projects",
                    "security-events",
                    "statuses",
                ]
                .contains(&permission)
                {
                    return Err(format!("{file}:{} unknown permission key", child.line));
                }
                match scalar(&child.value) {
                    "read" | "none" => {}
                    "write" if release && matches!(permission, "id-token" | "attestations") => {}
                    _ => return Err(format!("{file}:{} unapproved permission grant", child.line)),
                }
            }
        }
        if key == "uses" {
            let action = scalar(&row.value);
            let pinned = action.rsplit_once('@').is_some_and(|(name, sha)| {
                !name.is_empty()
                    && sha.len() == 40
                    && sha
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            });
            if !pinned {
                return Err(format!(
                    "{file}:{} action must use a full lowercase commit SHA",
                    row.line
                ));
            }
        }
    }
    Ok(())
}

/// Invariant PLATFORM_COMPARISON_WIRED: the CI workflow compares, inside its own
/// run, the sanitized reports of Linux, macOS and Windows. Each platform job
/// uploads its report under a fixed name, `platform-compare` needs both job
/// groups, checks the reports against their own SHA-256 lists and runs the
/// strict `platform-diff` for Linux with Windows and macOS with Windows; the
/// job can neither be skipped by a condition nor made to pass by
/// `continue-on-error`. The text of the workflow is checked, not its execution.
pub fn check_platform_comparison(text: &str, file: &str) -> Result<(), String> {
    let rows = rows(text).map_err(|e| format!("{file}: {e}"))?;
    let job_rows = |job: &str, key: &str| -> Vec<String> {
        rows.iter()
            .filter(|r| {
                r.path.len() > 2
                    && r.path[0] == "jobs"
                    && r.path[1] == job
                    && r.path.last().is_some_and(|k| k == key)
            })
            .map(|r| scalar(&r.value).to_string())
            .collect()
    };
    let bad = |what: &str| Err(format!("{file}: platform comparison: {what}"));
    for (job, name) in [
        ("verify", "gel-ci-evidence-linux"),
        ("portable-build", "gel-ci-evidence-${{ matrix.os }}"),
    ] {
        // The upload step is found by its `uses`; its own `with` must carry the
        // name, a one-day retention, the refusal of an empty upload and
        // `overwrite`, so that "Re-run failed jobs" can replace the report.
        let step = rows
            .iter()
            .find(|r| {
                r.path.len() == 5
                    && r.path[0] == "jobs"
                    && r.path[1] == job
                    && r.path[2] == "steps"
                    && r.path[4] == "uses"
                    && r.value.starts_with("actions/upload-artifact@")
            })
            .map(|r| r.path[3].clone());
        let Some(step) = step else {
            return bad(&format!("job {job} must upload its report"));
        };
        let with = |key: &str| {
            rows.iter()
                .find(|r| {
                    r.path.len() == 6
                        && r.path[0] == "jobs"
                        && r.path[1] == job
                        && r.path[2] == "steps"
                        && r.path[3] == step
                        && r.path[4] == "with"
                        && r.path[5] == key
                })
                .map(|r| scalar(&r.value).to_string())
        };
        for (key, want) in [
            ("name", name),
            ("retention-days", "1"),
            ("if-no-files-found", "error"),
            ("overwrite", "true"),
        ] {
            if with(key).as_deref() != Some(want) {
                return bad(&format!("job {job}: the upload needs {key}: {want}"));
            }
        }
    }
    let compare = "platform-compare";
    let needs = job_rows(compare, "needs").join(",");
    let needed: Vec<&str> = needs
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .collect();
    if needed.len() != 2 || !needed.contains(&"verify") || !needed.contains(&"portable-build") {
        return bad("the job must need exactly verify and portable-build");
    }
    if !job_rows(compare, "uses")
        .iter()
        .any(|u| u.starts_with("actions/download-artifact@"))
    {
        return bad("the job must download the reports");
    }
    if rows.iter().any(|r| {
        r.path.len() > 2
            && r.path[0] == "jobs"
            && [compare, "verify", "portable-build"].contains(&r.path[1].as_str())
            && r.path
                .last()
                .is_some_and(|k| k == "if" || k == "continue-on-error")
    }) {
        return bad("the three jobs and their steps may not carry if or continue-on-error");
    }
    let runs = job_rows(compare, "run");
    if !runs.iter().any(|r| {
        r.contains("sha256sum -c SHA256SUMS.txt")
            && r.contains("for d in linux macos-latest windows-latest")
            && r.contains("| wc -l)\" = 3")
            && r.contains("|| exit 1")
    }) {
        return bad("each report must be checked against its own SHA-256 list");
    }
    for (a, b) in [
        ("linux", "windows-latest"),
        ("macos-latest", "windows-latest"),
    ] {
        let wanted = [
            format!("gel-ci-evidence-{a}/TESTS.txt"),
            format!("gel-ci-evidence-{b}/TESTS.txt"),
            format!("gel-ci-evidence-{a}/REPORT.txt"),
            format!("gel-ci-evidence-{b}/REPORT.txt"),
        ];
        if !runs.iter().any(|r| {
            r.contains("-- platform-diff ")
                && !r.contains("|| ")
                && wanted.iter().all(|w| r.contains(w))
                && wanted.windows(2).all(|w| r.find(&w[0]) < r.find(&w[1]))
        }) {
            return bad(&format!("missing the strict comparison of {a} with {b}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIMPLE: &str = "name: check\non:\n  push:\npermissions:\n  contents: read\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n";
    const BINARY: &str = "name: binaries\non:\n  workflow_dispatch:\npermissions:\n  contents: read\njobs:\n  release:\n    if: github.event_name == 'workflow_dispatch'\n    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:\n      - run: echo ok\n";
    const FILE: &str = ".github/workflows/ci.yml";
    const CI: &str = include_str!("../../.github/workflows/ci.yml");
    #[test]
    fn the_platform_comparison_is_wired_in_the_real_workflow() {
        check_platform_comparison(CI, FILE).unwrap();
    }
    #[test]
    fn each_break_of_the_platform_comparison_is_refused() {
        // Sabotage: every mutant differs from the real workflow and must be
        // refused FOR ITS OWN REASON, the unchanged text being the control that
        // passes above. A refusal by the parser or by another rule would not count.
        const R: &str = "${{ runner.temp }}/gel-ci-reports/gel-ci-evidence-";
        let swapped_from = format!("{R}linux/TESTS.txt\" \"{R}windows-latest/TESTS.txt");
        let swapped_to = format!("{R}windows-latest/TESTS.txt\" \"{R}linux/TESTS.txt");
        let harmless_from =
            format!("{R}windows-latest/REPORT.txt\"\n      - name: Strict comparison, macOS");
        let harmless_to = format!(
            "{R}windows-latest/REPORT.txt\" || true\n      - name: Strict comparison, macOS"
        );
        let mutants: Vec<(&str, &str, &str, &str)> = vec![
            ("job renamed", "  platform-compare:\n", "  platform-comparison:\n", "exactly verify and portable-build"),
            ("needs only verify", "needs: [verify, portable-build]", "needs: [verify]", "exactly verify and portable-build"),
            ("needs a third job", "needs: [verify, portable-build]", "needs: [verify, portable-build, cla]", "exactly verify and portable-build"),
            ("no download", "actions/download-artifact@", "actions/cache@", "must download"),
            ("continue-on-error", "    timeout-minutes: 20\n", "    timeout-minutes: 20\n    continue-on-error: true\n", "may not carry"),
            ("condition", "    timeout-minutes: 20\n", "    timeout-minutes: 20\n    if: always()\n", "may not carry"),
            ("condition on the Linux job", "    timeout-minutes: 40\n", "    timeout-minutes: 40\n    if: always()\n", "may not carry"),
            ("continue-on-error on the portable job", "    runs-on: ${{ matrix.os }}\n", "    runs-on: ${{ matrix.os }}\n    continue-on-error: true\n", "may not carry"),
            ("Linux report not uploaded under its name", "name: gel-ci-evidence-linux", "name: gel-ci-evidence-other", "needs name: gel-ci-evidence-linux"),
            ("matrix reports not named by system", "name: gel-ci-evidence-${{ matrix.os }}", "name: gel-ci-evidence-matrix", "needs name: gel-ci-evidence-${{ matrix.os }}"),
            ("report kept 30 days", "retention-days: 1\n", "retention-days: 30\n", "needs retention-days: 1"),
            ("empty upload allowed", "if-no-files-found: error", "if-no-files-found: warn", "needs if-no-files-found: error"),
            ("no overwrite, a re-run fails", "          overwrite: true\n", "", "needs overwrite: true"),
            ("no checksum check", "sha256sum -c SHA256SUMS.txt", "true", "its own SHA-256 list"),
            ("checksum loop shrunk to one platform", "for d in linux macos-latest windows-latest", "for d in linux", "its own SHA-256 list"),
            ("macOS comparison dropped", "gel-ci-evidence-macos-latest/TESTS.txt", "gel-ci-evidence-linux/TESTS.txt", "of macos-latest with windows-latest"),
            ("Linux comparison dropped", "-- platform-diff \"${{ runner.temp }}/gel-ci-reports/gel-ci-evidence-linux/", "-- platform-diff \"${{ runner.temp }}/gel-ci-reports/gel-ci-evidence-macos-latest/", "of linux with windows-latest"),
            ("Linux comparison with the arguments swapped", &swapped_from, &swapped_to, "of linux with windows-latest"),
            ("Linux comparison made harmless", &harmless_from, &harmless_to, "of linux with windows-latest"),
        ];
        assert_eq!(mutants.len(), 19);
        for (what, from, to, reason) in mutants {
            assert!(CI.contains(from), "{what}: pattern not in the workflow");
            let mutant = CI.replacen(from, to, 1);
            assert_ne!(mutant, CI, "{what}: mutant not applied");
            let refused = check_platform_comparison(&mutant, FILE).unwrap_err();
            assert!(
                refused.contains(reason),
                "{what}: refused for another reason: {refused}"
            );
        }
        // Removing the upload from either platform job must be refused: the
        // first occurrence is the Linux job, the second the macOS and Windows job.
        let uploads: Vec<usize> = CI
            .match_indices("actions/upload-artifact@")
            .map(|(i, _)| i)
            .collect();
        assert_eq!(uploads.len(), 2, "one upload in each platform job");
        for at in uploads {
            let mut mutant = CI.to_string();
            mutant.replace_range(
                at.."actions/upload-artifact@".len() + at,
                "actions/cache-no-upload@",
            );
            let refused = check_platform_comparison(&mutant, FILE).unwrap_err();
            assert!(
                refused.contains("must upload its report"),
                "upload at {at}: {refused}"
            );
        }
    }
    #[test]
    fn all_current_workflows_meet_policy() {
        for (name, text) in [
            (FILE, include_str!("../../.github/workflows/ci.yml")),
            (
                ".github/workflows/cla.yml",
                include_str!("../../.github/workflows/cla.yml"),
            ),
            (
                ".github/workflows/binaries.yml",
                include_str!("../../.github/workflows/binaries.yml"),
            ),
            (
                ".github/workflows/readme-presentation.yml",
                include_str!("../../.github/workflows/readme-presentation.yml"),
            ),
        ] {
            check(text, name).unwrap();
        }
    }
    #[test]
    fn quoted_spaced_escaped_and_multiline_writes_are_rejected() {
        for grant in [
            "write",
            "'write'",
            "\"write\"",
            "   write",
            "\"\\x77rite\"",
            ">-\n    write",
            "|\n    write",
            "&rw write",
            "*rw",
            "!!str write",
        ] {
            assert!(
                check(
                    &SIMPLE.replace("contents: read", &format!("contents: {grant}")),
                    FILE
                )
                .is_err(),
                "{grant}"
            );
        }
    }
    #[test]
    fn shorthand_flow_quoted_keys_and_duplicate_maps_fail_closed() {
        for map in [
            "permissions: write-all",
            "permissions: 'write-all'",
            "permissions: \"write-all\"",
            "permissions: {contents: write}",
            "'permissions':\n  contents: read",
            "permissions: {}\npermissions:\n  contents: read",
            "permissions:\n  contents: read\n  contents: read",
            "permissions: &rw\n  contents: read",
        ] {
            assert!(
                check(&SIMPLE.replace("permissions:\n  contents: read", map), FILE).is_err(),
                "{map}"
            );
        }
        assert!(check(
            &SIMPLE.replace(
                "jobs:\n  check:",
                "jobs: {check: {permissions: {contents: write}}}\n  check:"
            ),
            FILE
        )
        .is_err());
    }
    #[test]
    fn release_permission_is_bound_to_actual_job_and_dispatch_guard() {
        let file = ".github/workflows/binaries.yml";
        check(BINARY, file).unwrap();
        assert!(check(BINARY, FILE).is_err());
        assert!(check(&BINARY.replace("  release:", "  check:"), file).is_err());
        assert!(check(&BINARY.replace("    if:", "    # if:"), file).is_err());
        assert!(check(
            &BINARY.replace("github.event_name == 'workflow_dispatch'", "always()"),
            file
        )
        .is_err());
        assert!(check(
            &BINARY.replace(
                "permissions:\n  contents: read",
                "permissions:\n  contents: read\n  id-token: write"
            ),
            file
        )
        .is_err());
        assert!(check(
            &BINARY.replace("attestations: write", "contents: write"),
            file
        )
        .is_err());
    }
    #[test]
    fn scripts_and_comments_cannot_spoof_or_invalidate_policy() {
        let text = SIMPLE.replace("run: echo ok", "run: |\n          echo 'contents: write'\n          echo 'uses: something@main'\n          echo \"permissions: write-all\"");
        check(&text, FILE).unwrap();
        assert!(check(
            &SIMPLE.replace("permissions:\n  contents: read\n", "# permissions: {}\n"),
            FILE
        )
        .is_err());
    }
    #[test]
    fn action_versions_are_parsed_as_declarations_not_comments() {
        let at = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
        check(
            &SIMPLE.replace("run: echo ok", &format!("uses: '{at}' # pinned")),
            FILE,
        )
        .unwrap();
        assert!(check(
            &SIMPLE.replace("run: echo ok", "uses: actions/checkout@main"),
            FILE
        )
        .is_err());
        assert!(check(
            &SIMPLE.replace("run: echo ok", "'uses': actions/checkout@main"),
            FILE
        )
        .is_err());
    }
}
