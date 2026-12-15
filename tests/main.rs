#![cfg(feature = "cli")]
use assert_cmd::cargo::cargo_bin_cmd;
use serde_json;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;
use tempfile::{TempDir, tempdir};

fn prepare_workflow_with_patterns(patterns: &[&str]) -> TempDir {
    let temp = tempdir().unwrap();
    let workflows = temp.path().join(".github/workflows");
    fs::create_dir_all(&workflows).unwrap();

    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wildcard-template.yml");
    let dst = workflows.join("template.yml");
    fs::copy(&src, &dst).unwrap();

    // Read template and replace the "paths:" section robustly while preserving indentation.
    let template_yaml = fs::read_to_string(&src).unwrap();
    let mut out_lines: Vec<String> = Vec::new();
    let mut inserted = false;
    for line in template_yaml.lines() {
        if !inserted && line.trim_start().starts_with("paths:") {
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            out_lines.push(format!("{}paths:", indent));
            for p in patterns {
                out_lines.push(format!("{}  - \"{}\"", indent, p));
            }
            inserted = true;
        } else {
            out_lines.push(line.to_string());
        }
    }
    let yaml = if inserted { out_lines.join("\n") } else { template_yaml };
    fs::write(&dst, yaml).unwrap();

    temp
}

fn write_changes(temp: &TempDir, changes: &[&str]) -> PathBuf {
    let path = temp.path().join("input.json");
    fs::write(&path, serde_json::to_vec(changes).unwrap()).unwrap();
    path
}

fn run_bin_with_changes(temp: &TempDir, changes: &[&str], debug: bool) -> (String, String) {
    let changes = write_changes(temp, changes);

    let mut binding = cargo_bin_cmd!("compare-changes");
    let mut cmd = binding
        .current_dir(temp.path())
        .arg("--workflow")
        .arg("template.yml")
        .arg("--changes")
        .arg(&changes);

    if debug {
        cmd = cmd.arg("--debug");
    }

    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (stdout, stderr)
}

#[test]
fn test_filter_and_compare_large_changes_via_file() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("filtered.json");
    let github_output = temp.path().join("github-output.txt");
    let mut files: Vec<_> = (0..10000).map(|i| format!("src/file-{i}.rs")).collect();
    let expected = serde_json::to_string(&files).unwrap();
    assert!(expected.len() > 128 * 1024);
    files.push("docs/last.md".to_string());
    let input = temp.path().join("changed paths.json");
    fs::write(&input, serde_json::to_vec(&files).unwrap()).unwrap();

    cargo_bin_cmd!("compare-changes")
        .env("GITHUB_OUTPUT", &github_output)
        .args(["--filter", "--paths", "src/**", "--changes"])
        .arg(input)
        .arg("--output-file")
        .arg(&file)
        .assert()
        .success()
        .stdout("");
    assert!(!github_output.exists());
    assert_eq!(fs::read_to_string(&file).unwrap(), format!("{expected}\n"));

    fs::write(&github_output, "").unwrap();
    cargo_bin_cmd!("compare-changes")
        .env("GITHUB_OUTPUT", &github_output)
        .args(["--paths", "src/file-9999.rs", "--changes"])
        .arg(file)
        .assert()
        .success();
    assert_eq!(fs::read_to_string(github_output).unwrap(), "changed=true\n");
}

#[test]
fn test_changes_file_input() {
    let temp = tempdir().unwrap();
    for input in ["missing.json", "[]", "-"] {
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .args(["--paths", "docs/**", "--changes", input])
            .write_stdin("[]")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("Failed to open changes file"));
        assert!(!temp.path().join(input).exists());
    }
}

#[test]
fn test_filter_cli_matches_each_file() {
    let files = [
        "src/main.rs",
        "docs/guide.md",
        "docs/generated/reference.md",
        "docs/generated/keep.md",
        "docs/setup.sh",
        "docs/line\nbreak.md",
        "docs/guide.md",
    ];
    let patterns = [
        "docs/**",
        "docs/generated/*.md",
        "missing/**",
        "docs/*",
        "docs/line\nbreak.md",
        "docs/**\n*.rs",
        " docs/**",
        "docs/** ",
        "\"docs/**\"",
    ];

    let temp = tempdir().unwrap();
    let input = write_changes(&temp, &files);
    for pattern in patterns {
        let expected: Vec<&str> = files
            .iter()
            .copied()
            .filter(|file| compare_changes::path_matches(pattern, &[*file]).unwrap().is_some())
            .collect();
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .args(["--filter", "--paths", pattern, "--changes"])
            .arg(&input)
            .env_remove("GITHUB_OUTPUT")
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        let filtered: Vec<String> = serde_json::from_slice(&fs::read(temp.path().join(stdout.trim())).unwrap()).unwrap();
        assert_eq!(filtered, expected, "pattern: {:?}", pattern);
    }
}

#[test]
fn test_filter_cli_output() {
    let temp = tempdir().unwrap();
    let output_path = temp.path().join("github-output.txt");
    let files = [
        "src/main.rs",
        "docs/setup.sh",
        "docs/generated/reference.md",
        "docs/generated/keep.md",
        "docs/ leading.md",
        "docs/file name.md",
        "docs/quote\"name.md",
        "docs/\u{e9}vil.md",
        "docs/trailing.md ",
    ];
    let expected = &files[1..];
    let array = serde_json::to_string(&expected).unwrap();

    for debug in [false, true] {
        fs::write(&output_path, "existing=value\n").unwrap();
        let mut command = cargo_bin_cmd!("compare-changes");
        command
            .current_dir(temp.path())
            .args(["--filter", "--paths", "docs/**", "--changes"])
            .arg(write_changes(&temp, &files))
            .env("GITHUB_OUTPUT", &output_path);
        if debug {
            command.arg("--debug");
        }

        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(fs::read_to_string(&output_path).unwrap(), "existing=value\n");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let path = temp.path().join(stdout.lines().last().unwrap());
        assert_eq!(fs::read_to_string(path).unwrap(), format!("{array}\n"));
        assert!(!stdout.contains(&array));
        assert!(!stdout.contains("changed="));
    }
}

#[test]
fn test_filter_cli_empty_output() {
    for (paths, changes) in [
        ("docs/**", &[][..]),
        ("docs/**", &["src/main.rs"][..]),
        ("docs/*.sh", &["docs/guide.md"][..]),
    ] {
        let temp = tempdir().unwrap();
        let output_path = temp.path().join("github-output.txt");
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .args(["--filter", "--paths", paths, "--changes"])
            .arg(write_changes(&temp, changes))
            .env("GITHUB_OUTPUT", &output_path)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let path = temp.path().join(String::from_utf8(output.stdout).unwrap().trim());
        assert_eq!(fs::read_to_string(path).unwrap(), "[]\n");
        assert!(!output_path.exists());
    }
}

#[test]
fn test_filter_cli_and_compare_workflow() {
    let temp = prepare_workflow_with_patterns(&["**.sh"]);
    let output = cargo_bin_cmd!("compare-changes")
        .current_dir(temp.path())
        .args(["--filter", "--paths", "docs/**", "--changes"])
        .arg(write_changes(&temp, &["src/main.rs", "docs/setup.sh", "docs/guide.md"]))
        .env_remove("GITHUB_OUTPUT")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let path = stdout.trim();
    assert_eq!(
        fs::read_to_string(temp.path().join(path)).unwrap().trim(),
        r#"["docs/setup.sh","docs/guide.md"]"#
    );

    let output = cargo_bin_cmd!("compare-changes")
        .current_dir(temp.path())
        .args(["--workflow", "template.yml", "--changes", path])
        .env_remove("GITHUB_OUTPUT")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("changed=true"));
}

#[test]
fn test_filter_cli_rejects_invalid_inputs() {
    let temp = tempdir().unwrap();
    write_changes(&temp, &["file"]);
    fs::write(temp.path().join("invalid.json"), "not JSON").unwrap();
    fs::write(temp.path().join("numbers.json"), "[1]").unwrap();
    let cases: &[(&[&str], i32)] = &[
        (&["--paths", "", "--changes", "input.json"], 6),
        (&["--paths", "docs/**", "--changes", "invalid.json"], 2),
        (&["--paths", "docs/**", "--changes", "numbers.json"], 2),
        (&["--paths", "[abc", "--changes", "input.json"], 6),
        (&["--paths", "docs/**"], 2),
        (&["--changes", "input.json"], 2),
        (&["--workflow", "template.yml", "--changes", "input.json"], 2),
        (&["--paths", "docs/**", "--changes", "input.json", "--output-file", ""], 2),
        (&["--find"], 2),
        (&["--validate"], 2),
    ];

    for (args, code) in cases {
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .arg("--filter")
            .args(*args)
            .env_remove("GITHUB_OUTPUT")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(*code), "arguments: {:?}", args);
        assert!(!output.stderr.is_empty());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn test_filter_cli_output_file() {
    let temp = tempdir().unwrap();
    let work = temp.path().join("work");
    fs::create_dir(&work).unwrap();
    let github_output = temp.path().join("github-output.txt");
    let files = [
        "src/main.rs",
        "docs/setup.sh",
        "docs/quote\"name.md",
        "docs/\u{e9}vil.md",
        "docs/trailing.md ",
    ];
    let array = serde_json::to_string(&files[1..]).unwrap();

    let run = |output_file: Option<&str>| {
        fs::write(&github_output, "").unwrap();
        let mut command = cargo_bin_cmd!("compare-changes");
        command
            .current_dir(&work)
            .args(["--filter", "--paths", "docs/**", "--changes"])
            .arg(write_changes(&temp, &files))
            .env("GITHUB_OUTPUT", &github_output);
        if let Some(path) = output_file {
            command.args(["--output-file", path]);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        if output_file.is_some() {
            assert!(output.stdout.is_empty());
        } else {
            let path = work.join(String::from_utf8(output.stdout).unwrap().trim());
            assert_eq!(fs::read_to_string(path).unwrap(), format!("{array}\n"));
        }
        assert_eq!(fs::read_to_string(&github_output).unwrap(), "");
    };

    run(None);
    run(None);
    assert_eq!(fs::read_dir(&work).unwrap().count(), 2, "automatic output paths must be unique");

    run(Some("changes.json"));
    assert_eq!(fs::read_to_string(work.join("changes.json")).unwrap(), format!("{}\n", array));

    let nested = work.join("nested/dir/changes.json");
    run(Some("nested/dir/changes.json"));
    assert_eq!(fs::read_to_string(&nested).unwrap(), format!("{}\n", array));

    fs::write(&nested, "x".repeat(1000)).unwrap();
    run(Some("nested/dir/changes.json"));
    assert_eq!(fs::read_to_string(&nested).unwrap(), format!("{}\n", array));
}

#[test]
fn test_actions_create_unique_files_and_publish_only_paths() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("custom output");
    fs::create_dir(&dir).unwrap();
    let github_output = dir.join("output");
    let event = dir.join("event");
    fs::write(&event, r#"{"before":"0000000000000000000000000000000000000000"}"#).unwrap();
    fs::write(&github_output, "existing=value\n").unwrap();
    fs::write(dir.join("changes.json"), "keep").unwrap();
    let action = || {
        let mut cmd = cargo_bin_cmd!("compare-changes");
        cmd.env("COMPARE_CHANGES_OUTPUT_PATH", &dir)
            .env_remove("RUNNER_TEMP")
            .env("GITHUB_WORKSPACE", temp.path())
            .env("GITHUB_OUTPUT", &github_output);
        cmd
    };
    action()
        .arg("--find")
        .env("GITHUB_EVENT_NAME", "push")
        .env("GITHUB_EVENT_PATH", event)
        .assert()
        .success();
    action()
        .env("COMPARE_CHANGES_OUTPUT_PATH", "custom output")
        .args(["--filter", "--paths", "src/**", "--changes"])
        .arg(write_changes(&temp, &["docs/a", "src/a"]))
        .assert()
        .success()
        .stdout("");
    assert_eq!(fs::read_to_string(dir.join("changes.json")).unwrap(), "keep");
    let found = dir.join("changes-1.json");
    let filtered = dir.join("changes-2.json");
    assert_eq!(fs::read_to_string(&found).unwrap(), "[]\n");
    assert_eq!(fs::read_to_string(&filtered).unwrap(), "[\"src/a\"]\n");
    assert_eq!(
        fs::read_to_string(github_output).unwrap(),
        format!("existing=value\nchanges={}\nchanges={}\n", found.display(), filtered.display())
    );
}

#[test]
fn test_action_output_path_creates_directories_and_rejects_files() {
    let temp = tempdir().unwrap();
    let github_output = temp.path().join("output");
    fs::write(&github_output, "").unwrap();
    let run = |directory: &Path| {
        cargo_bin_cmd!("compare-changes")
            .args(["--filter", "--paths", "src/**", "--changes"])
            .arg(write_changes(&temp, &[]))
            .env("COMPARE_CHANGES_OUTPUT_PATH", directory)
            .env("GITHUB_WORKSPACE", temp.path())
            .env("GITHUB_OUTPUT", &github_output)
            .assert()
    };
    run(Path::new("nested/my changes")).success();
    let path = temp.path().join("nested/my changes/changes.json");
    assert_eq!(fs::read_to_string(&path).unwrap(), "[]\n");
    fs::write(&path, "keep").unwrap();
    run(&path).failure();
    assert_eq!(fs::read_to_string(&path).unwrap(), "keep");
    assert_eq!(fs::read_to_string(&github_output).unwrap(), format!("changes={}\n", path.display()));
}

#[test]
fn test_filter_cli_output_file_write_failure() {
    let temp = tempdir().unwrap();
    let github_output = temp.path().join("github-output.txt");
    fs::write(temp.path().join("file"), "").unwrap();

    let cases = [
        (temp.path().to_path_buf(), "Failed to write output file"),
        (temp.path().join("file/changes.json"), "Failed to create directory"),
    ];
    for (path, message) in cases {
        let output = cargo_bin_cmd!("compare-changes")
            .args(["--filter", "--paths", "docs/**", "--changes"])
            .arg(write_changes(&temp, &[]))
            .arg("--output-file")
            .arg(&path)
            .env("GITHUB_OUTPUT", &github_output)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(6), "path: {:?}", path);
        assert!(String::from_utf8_lossy(&output.stderr).contains(message), "path: {:?}", path);
        assert!(output.stdout.is_empty(), "path: {:?}", path);
        assert!(!github_output.exists(), "a failed write leaves no partial output, path: {:?}", path);
    }
}

#[test]
fn test_output_file_requires_find_or_filter() {
    let temp = tempdir().unwrap();
    write_changes(&temp, &[]);
    let cases: &[&[&str]] = &[
        &["--workflow", "template.yml", "--changes", "input.json"],
        &["--paths", "docs/**", "--changes", "input.json"],
        &["--validate"],
    ];

    for args in cases {
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .args(*args)
            .args(["--output-file", "changes.json"])
            .env_remove("GITHUB_OUTPUT")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "arguments: {:?}", args);
        assert!(!output.stderr.is_empty(), "arguments: {:?}", args);
        assert!(!temp.path().join("changes.json").exists(), "arguments: {:?}", args);
    }
}

#[cfg(unix)]
fn run_git(temp: &TempDir, args: &[&str]) {
    let output = Command::new("git").current_dir(temp.path()).args(args).output().unwrap();

    assert!(
        output.status.success(),
        "git {:?} failed:\n{}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[test]
fn test_find_preserves_git_pathnames() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    run_git(&temp, &["config", "user.email", "test@example.com"]);
    run_git(&temp, &["config", "user.name", "Test User"]);
    run_git(&temp, &["config", "commit.gpgSign", "false"]);

    fs::write(temp.path().join("baseline.txt"), "baseline").unwrap();
    run_git(&temp, &["add", "--all"]);
    run_git(&temp, &["commit", "--quiet", "-m", "baseline"]);

    fs::create_dir(temp.path().join("src")).unwrap();
    let expected = vec![
        " leading.sh".to_string(),
        "src/line\nbreak.sh".to_string(),
        "src/quote\"name.sh".to_string(),
        "src/\u{e9}vil.sh".to_string(),
        "trailing.sh ".to_string(),
    ];
    for path in &expected {
        fs::write(temp.path().join(path), "changed").unwrap();
    }
    run_git(&temp, &["add", "--all"]);
    run_git(&temp, &["commit", "--quiet", "-m", "changed paths"]);

    let event_path = temp.path().join("event.json");
    let output_path = temp.path().join("changes.json");
    fs::write(&event_path, r#"{"pull_request":{}}"#).unwrap();

    let output = cargo_bin_cmd!("compare-changes")
        .current_dir(temp.path())
        .args(["--find", "--output-file"])
        .arg(&output_path)
        .env("GITHUB_EVENT_NAME", "pull_request")
        .env("GITHUB_EVENT_PATH", event_path)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "compare-changes failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let files: Vec<String> = serde_json::from_slice(&fs::read(output_path).unwrap()).unwrap();
    assert_eq!(files, expected);
}

#[cfg(unix)]
#[test]
fn test_find_no_renames_lists_both_paths() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    run_git(&temp, &["config", "user.email", "test@example.com"]);
    run_git(&temp, &["config", "user.name", "Test User"]);
    run_git(&temp, &["config", "commit.gpgSign", "false"]);
    run_git(&temp, &["config", "diff.renames", "true"]);

    fs::create_dir(temp.path().join("old")).unwrap();
    fs::write(temp.path().join("old/file.sh"), "unchanged").unwrap();
    run_git(&temp, &["add", "--all"]);
    run_git(&temp, &["commit", "--quiet", "-m", "baseline"]);

    run_git(&temp, &["mv", "old", "new"]);
    run_git(&temp, &["commit", "--quiet", "-m", "renamed path"]);

    let event_path = temp.path().join("event.json");
    let output_path = temp.path().join("changes.json");
    fs::write(&event_path, r#"{"pull_request":{}}"#).unwrap();

    let new_only = &["new/file.sh"][..];
    let both = &["new/file.sh", "old/file.sh"][..];
    let cases = [
        (None, false, new_only),
        (None, true, both),
        (Some("true"), false, both),
        (Some("false"), false, new_only),
        (Some("false"), true, both),
    ];
    for (value, flag, expected) in cases {
        let mut cmd = cargo_bin_cmd!("compare-changes");
        cmd.arg("--find");
        if flag {
            cmd.arg("--no-renames");
        }
        if let Some(value) = value {
            cmd.env("COMPARE_CHANGES_INCLUDE_RENAMED_PATHS", value);
        } else {
            cmd.env_remove("COMPARE_CHANGES_INCLUDE_RENAMED_PATHS");
        }
        let output = cmd
            .current_dir(temp.path())
            .arg("--output-file")
            .arg(&output_path)
            .env("GITHUB_EVENT_NAME", "pull_request")
            .env("GITHUB_EVENT_PATH", &event_path)
            .output()
            .unwrap();

        assert!(
            output.status.success(),
            "compare-changes --find ({value:?}, flag={flag}) failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );

        let files: Vec<String> = serde_json::from_slice(&fs::read(&output_path).unwrap()).unwrap();
        assert_eq!(files, expected, "value={value:?}, flag={flag}");
    }
}

#[cfg(unix)]
#[test]
fn test_find_output_file() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    run_git(&temp, &["config", "user.email", "test@example.com"]);
    run_git(&temp, &["config", "user.name", "Test User"]);
    run_git(&temp, &["config", "commit.gpgSign", "false"]);

    fs::write(temp.path().join("baseline.txt"), "baseline").unwrap();
    run_git(&temp, &["add", "--all"]);
    run_git(&temp, &["commit", "--quiet", "-m", "baseline"]);

    fs::write(temp.path().join("quote\"name.sh"), "changed").unwrap();
    run_git(&temp, &["add", "--all"]);
    run_git(&temp, &["commit", "--quiet", "-m", "changed path"]);

    let event_path = temp.path().join("event.json");
    let github_output = temp.path().join("github-output.txt");
    fs::write(&event_path, r#"{"pull_request":{}}"#).unwrap();

    let find = |output_file: &Path| {
        cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .args(["--find", "--output-file"])
            .arg(output_file)
            .env("GITHUB_EVENT_NAME", "pull_request")
            .env("GITHUB_EVENT_PATH", &event_path)
            .env("GITHUB_OUTPUT", &github_output)
            .output()
            .unwrap()
    };

    let array = r#"["quote\"name.sh"]"#;
    let output_file = temp.path().join("nested/changes.json");
    let output = find(&output_file);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(&output_file).unwrap(), format!("{}\n", array));
    assert!(!github_output.exists());

    let output = find(temp.path());
    assert_eq!(output.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Failed to write output file"));
    assert!(!github_output.exists(), "a failed write leaves no partial output");
}

#[cfg(unix)]
#[test]
fn test_validate_before_compare() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    let input = write_changes(&temp, &["docs/guide.md"]);
    let output = temp.path().join("github-output");
    fs::write(&output, "").unwrap();
    fs::write(
        temp.path().join("action.yml"),
        "runs:\n  using: composite\n  steps:\n    - uses: anttiharju/compare-changes-action@v2\n      with:\n        changes: input.json\n        paths: |\n          docs/**\n",
    )
    .unwrap();

    let run = |validate: &str| {
        cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .env("GITHUB_OUTPUT", &output)
            .env("COMPARE_CHANGES_FILE", &input)
            .env("COMPARE_CHANGES_WORKFLOW", "")
            .env("COMPARE_CHANGES_PATHS", "docs/**")
            .env("COMPARE_CHANGES_VALIDATE", validate)
            .assert()
    };

    run("true").code(5);
    assert_eq!(fs::read_to_string(&output).unwrap(), "");
    run("false").success();
    assert_eq!(fs::read_to_string(&output).unwrap(), "changed=true\n");

    fs::create_dir(temp.path().join("docs")).unwrap();
    fs::write(temp.path().join("docs/guide.md"), "").unwrap();
    run("true").success();
    assert_eq!(fs::read_to_string(&output).unwrap(), "changed=true\nchanged=true\n");
}

#[cfg(unix)]
#[test]
fn test_validate_selected_workflow_key_before_compare() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    let workflows = temp.path().join(".github/workflows");
    fs::create_dir_all(&workflows).unwrap();
    fs::write(workflows.join("pr.yml"), "on:\n  pull_request:\n    paths: ['missing/**']\n").unwrap();
    let input = write_changes(&temp, &["docs/guide.md"]);
    let output = temp.path().join("github-output");
    fs::write(&output, "").unwrap();
    let run = || {
        cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .env("GITHUB_OUTPUT", &output)
            .env("COMPARE_CHANGES_FILE", &input)
            .env("COMPARE_CHANGES_WORKFLOW", "pr.yml")
            .env("COMPARE_CHANGES_WORKFLOW_KEY", "on.pull_request.paths")
            .env("COMPARE_CHANGES_VALIDATE", "true")
            .assert()
    };

    let failure = run().code(5);
    let stderr = String::from_utf8_lossy(&failure.get_output().stderr);
    assert!(stderr.contains("on.pull_request.paths") && stderr.contains("missing/**"), "{stderr}");
    assert_eq!(fs::read_to_string(&output).unwrap(), "");

    fs::create_dir(temp.path().join("missing")).unwrap();
    fs::write(temp.path().join("missing/file"), "").unwrap();
    run().success();
    assert_eq!(fs::read_to_string(output).unwrap(), "changed=false\n");
}

#[cfg(unix)]
#[test]
fn test_validate_action_paths() {
    let temp = tempdir().unwrap();
    run_git(&temp, &["init", "--quiet"]);
    fs::create_dir(temp.path().join("docs")).unwrap();
    fs::write(temp.path().join("docs/guide.md"), "guide").unwrap();

    let cases = [
        ("compare", "paths", "|\n          docs/**\n          !docs/guide.md", Some(2)),
        ("compare", "paths", "|\n          missing/**", None),
        ("filter", "filter", "docs/**", Some(1)),
        ("filter", "filter", "'docs/**' # comment", Some(1)),
        ("filter", "filter", "|-\n          docs/**", Some(1)),
        ("filter", "filter", ">-\n          docs/**", Some(1)),
        ("filter", "filter", "missing/**", None),
        ("filter", "filter", "|-\n          docs/**\n          docs/guide.md", None),
    ];

    for (action, paths_input, value, expected_count) in cases {
        fs::write(
            temp.path().join("action.yml"),
            format!(
                "name: Validate paths\nruns:\n  using: composite\n  steps:\n    - uses: anttiharju/{}-changes-action@test-ref\n      with:\n        changes: changes.json\n        {}: {}\n",
                action, paths_input, value
            ),
        )
        .unwrap();
        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .arg("--validate")
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(if expected_count.is_some() { 0 } else { 5 }),
            "{}: {}",
            action,
            String::from_utf8_lossy(&output.stderr)
        );
        if let Some(count) = expected_count {
            let expected = format!(
                "{} pattern{} across 1 file match at least one file",
                count,
                if count == 1 { "" } else { "s" }
            );
            assert!(String::from_utf8_lossy(&output.stdout).contains(&expected));
        } else {
            assert!(String::from_utf8_lossy(&output.stderr).contains("no match for"));
        }
    }
}

#[cfg(unix)]
#[test]
fn test_validate_includes_non_ignored_files() {
    let paths = [
        ("tracked.txt", "tracked.txt"),
        ("new.rs", "new.rs"),
        (" leading.rs", " leading.rs"),
        ("trailing.rs ", "trailing.rs "),
        ("src/quoted*.rs", "src/quoted\"name.rs"),
        ("src/line*.rs", "src/line\nbreak.rs"),
        ("src/\u{e9}vil.rs", "src/\u{e9}vil.rs"),
    ];
    let patterns: Vec<&str> = paths.iter().map(|(pattern, _)| *pattern).collect();
    let temp = prepare_workflow_with_patterns(&patterns);
    run_git(&temp, &["init", "--quiet"]);

    for (_, path) in paths {
        let path = temp.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "asset").unwrap();
    }

    for staged in [false, true] {
        if staged {
            run_git(&temp, &["add", "tracked.txt"]);
        }

        let output = cargo_bin_cmd!("compare-changes")
            .current_dir(temp.path())
            .arg("--validate")
            .output()
            .unwrap();
        assert!(output.status.success(), "validation failed:\n{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains(&format!("{} patterns across 1 file match at least one file!", patterns.len())),
            "expected validation of the untracked workflow, got:\n{}",
            stdout
        );
    }
}

#[cfg(unix)]
#[test]
fn test_validate_excludes_ignored_files() {
    let patterns = ["ignored.txt", "ignored-directory/**", "info-excluded.txt"];
    let temp = prepare_workflow_with_patterns(&patterns);
    run_git(&temp, &["init", "--quiet"]);
    fs::write(
        temp.path().join(".gitignore"),
        "ignored.txt\nignored-directory/\n.github/workflows/ignored.yml\n",
    )
    .unwrap();
    fs::write(temp.path().join(".git/info/exclude"), "info-excluded.txt\n").unwrap();
    fs::create_dir(temp.path().join("ignored-directory")).unwrap();
    for path in ["ignored.txt", "ignored-directory/file.txt", "info-excluded.txt"] {
        fs::write(temp.path().join(path), "ignored").unwrap();
    }
    fs::write(
        temp.path().join(".github/workflows/ignored.yml"),
        "on:\n  push:\n    paths:\n      - missing.rs\n",
    )
    .unwrap();

    let output = cargo_bin_cmd!("compare-changes")
        .current_dir(temp.path())
        .arg("--validate")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(5));
    let stderr = String::from_utf8_lossy(&output.stderr);
    for pattern in patterns {
        assert!(
            stderr.contains(&format!("no match for {}", pattern)),
            "expected no match for '{}':\n{}",
            pattern,
            stderr
        );
    }
    assert!(
        stderr.contains("3 path patterns did not match any file"),
        "unexpected validation failures:\n{}",
        stderr
    );
    assert!(!stderr.contains("ignored.yml"), "validated an ignored workflow:\n{}", stderr);
}

#[test]
fn test_workflow_key_selects_patterns() {
    let temp = tempdir().unwrap();
    fs::create_dir_all(temp.path().join(".github/workflows")).unwrap();
    fs::write(
        temp.path().join(".github/workflows/template.yml"),
        "on:\n  push:\n    paths: ['docs/**']\n  pull_request:\n    paths: ['src/**']\n",
    )
    .unwrap();
    let input = write_changes(&temp, &["src/main.rs"]);
    let run = || {
        let mut cmd = cargo_bin_cmd!("compare-changes");
        cmd.current_dir(temp.path())
            .env_remove("GITHUB_OUTPUT")
            .env("COMPARE_CHANGES_WORKFLOW", "template.yml")
            .env("COMPARE_CHANGES_WORKFLOW_KEY", "on.pull_request.paths")
            .env("COMPARE_CHANGES_FILE", &input);
        cmd
    };
    run()
        .assert()
        .success()
        .stdout("path 'src/**' matched file 'src/main.rs'\nchanged=true\n");
    run()
        .env_remove("COMPARE_CHANGES_WORKFLOW_KEY")
        .assert()
        .success()
        .stdout("changed=false\n");
    run()
        .args(["--workflow-key", "on.push.paths"])
        .assert()
        .success()
        .stdout("changed=false\n");
    for key in ["on.missing.paths", "on.pull_request"] {
        let output = run().args(["--workflow-key", key]).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(key));
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn test_compare_environment_inputs() {
    let temp = prepare_workflow_with_patterns(&["docs/**"]);
    let input = write_changes(&temp, &["docs/guide.md"]);
    let run = |workflow: &str, paths: &str| {
        let mut cmd = cargo_bin_cmd!("compare-changes");
        cmd.current_dir(temp.path())
            .env_remove("GITHUB_OUTPUT")
            .env("COMPARE_CHANGES_FILE", &input)
            .env("COMPARE_CHANGES_WORKFLOW", workflow)
            .env("COMPARE_CHANGES_PATHS", paths);
        cmd
    };

    for (workflow, paths) in [("template.yml", ""), ("", "src/**\ndocs/**")] {
        let output = run(workflow, paths).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("changed=true"));
    }
    run("", "").assert().code(2);
    run("template.yml", "docs/**").assert().code(2);
    run("", "docs/**").env("COMPARE_CHANGES_FILE", "").assert().code(2);
    run("", "src/**")
        .args(["--paths", "docs/**"])
        .assert()
        .success()
        .stdout("path 'docs/**' matched file 'docs/guide.md'\nchanged=true\n");
}

#[test]
fn test_debug_environment() {
    let temp = tempdir().unwrap();
    let input = write_changes(&temp, &["src/main.rs"]);
    let run = |value: &str| {
        let mut cmd = cargo_bin_cmd!("compare-changes");
        cmd.args(["--paths", "docs/**", "--changes"])
            .arg(&input)
            .env_remove("GITHUB_OUTPUT")
            .env("COMPARE_CHANGES_DEBUG", value);
        cmd
    };

    run("false").assert().success().stdout("changed=false\n");
    let debug = "inline paths:\n- docs/**\nfiles:\n- src/main.rs\nchanged=false\n";
    run("true").assert().success().stdout(debug);
    run("false").arg("--debug").assert().success().stdout(debug);
    run("invalid").assert().failure();
}

#[test]
fn test_changes_output() {
    let temp = prepare_workflow_with_patterns(&["1", "2", "3"]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["foo/bar", "baz", "3"], true);

    for expected in ["1", "2", "3", "foo/bar", "baz", "path '3' matched file '3'", "changed=true"] {
        assert!(stdout.contains(expected), "Expected output to contain '{}'", expected);
        assert!(!stderr.contains(expected), "Did not expect '{}' in stderr", expected);
    }
}

#[test]
fn test_valid_stray_closing_bracket() {
    let temp = prepare_workflow_with_patterns(&["abc]"]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["abc]"], true);

    for expected in ["path 'abc]' matched file 'abc]'", "changed=true"] {
        assert!(stdout.contains(expected), "Expected output to contain '{}'", expected);
        assert!(!stderr.contains(expected), "Did not expect '{}' in stderr", expected);
    }
}

#[test]
fn test_valid_standalone_plus() {
    let pat = "+foo";
    let temp = prepare_workflow_with_patterns(&[pat]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["foo"], true);

    let expected_path = format!("path '{}' matched file 'foo'", pat);
    assert!(stdout.contains(&expected_path), "Expected output to contain '{}'", expected_path);
    assert!(stdout.contains("changed=true"), "Expected output to contain 'changed=true'");
    assert!(!stderr.contains(&expected_path), "Did not expect '{}' in stderr", expected_path);
    assert!(!stderr.contains("changed=true"), "Did not expect 'changed=true' in stderr");
}

#[test]
fn test_valid_standalone_questionmark() {
    let pat = "?bar";
    let temp = prepare_workflow_with_patterns(&[pat]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["bar"], true);

    let expected_path = format!("path '{}' matched file 'bar'", pat);
    assert!(stdout.contains(&expected_path), "Expected output to contain '{}'", expected_path);
    assert!(stdout.contains("changed=true"), "Expected output to contain 'changed=true'");
    assert!(!stderr.contains(&expected_path), "Did not expect '{}' in stderr", expected_path);
    assert!(!stderr.contains("changed=true"), "Did not expect 'changed=true' in stderr");
}

#[test]
fn test_invalid_stray_opening_bracket() {
    let pat = "[abc";
    let temp = prepare_workflow_with_patterns(&[pat]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["foo/bar"], false);

    let msg = "Failed to compare paths: found end of input expected any, or ']'";

    assert!(
        stderr.contains(msg),
        "expected exact error message in stderr\n\nEXPECTED:\n{}\n\nSTDERR:\n{}",
        msg,
        stderr
    );
    assert!(!stdout.contains(msg), "did not expect the error message in stdout\n\nSTDOUT:\n{}", stdout);
}

#[test]
fn test_invalid_bracket_range() {
    let pat = "[z-a]";
    let temp = prepare_workflow_with_patterns(&[pat]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["foo/bar"], false);

    let expected = "invalid bracket range z-a";
    let msg = format!("Failed to compare paths: {}", expected);

    assert!(
        stderr.contains(&msg),
        "expected exact error message in stderr\n\nEXPECTED:\n{}\n\nSTDERR:\n{}",
        msg,
        stderr
    );
    assert!(
        !stdout.contains(&msg),
        "did not expect the error message in stdout\n\nSTDOUT:\n{}",
        stdout
    );
}

#[test]
fn test_empty_bracket() {
    let pat = "[]";
    let temp = prepare_workflow_with_patterns(&[pat]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["foo/bar"], false);

    let expected = "empty bracket";
    let msg = format!("Failed to compare paths: {}", expected);

    assert!(
        stderr.contains(&msg),
        "expected exact error message in stderr\n\nEXPECTED:\n{}\n\nSTDERR:\n{}",
        msg,
        stderr
    );
    assert!(
        !stdout.contains(&msg),
        "did not expect the error message in stdout\n\nSTDOUT:\n{}",
        stdout
    );
}

#[test]
fn test_negation_excludes_file() {
    let temp = prepare_workflow_with_patterns(&["*.md", "!README.md"]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["README.md"], false);

    assert!(stdout.contains("changed=false"), "expected 'changed=false' in stdout, got:\n{}", stdout);
    assert!(
        !stdout.contains("matched file"),
        "did not expect a match line in stdout, got:\n{}",
        stdout
    );
    assert!(stderr.is_empty(), "did not expect any stderr, got:\n{}", stderr);
}

#[test]
fn test_negation_allows_other_matches() {
    let temp = prepare_workflow_with_patterns(&["*.md", "!README.md"]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["README.md", "hello.md"], false);

    for expected in ["path '*.md' matched file 'hello.md'", "changed=true"] {
        assert!(stdout.contains(expected), "expected '{}' in stdout, got:\n{}", expected, stdout);
    }
    assert!(stderr.is_empty(), "did not expect any stderr, got:\n{}", stderr);
}

#[test]
fn test_negation_re_included_by_later_pattern() {
    let temp = prepare_workflow_with_patterns(&["*.md", "!README.md", "README*"]);
    let (stdout, stderr) = run_bin_with_changes(&temp, &["README.md"], false);

    for expected in ["path 'README*' matched file 'README.md'", "changed=true"] {
        assert!(stdout.contains(expected), "expected '{}' in stdout, got:\n{}", expected, stdout);
    }
    assert!(stderr.is_empty(), "did not expect any stderr, got:\n{}", stderr);
}

#[test]
fn test_exitcode_usage() {
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;

    // Extract exitcode function names from the macro definition
    let exitcode_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/exitcode/mod.rs");
    let exitcode_content = fs::read_to_string(&exitcode_file).unwrap();

    let mut exitcodes = Vec::new();
    let mut in_macro = false;
    for line in exitcode_content.lines() {
        if line.contains("define_exitcodes!") && line.contains("{") {
            in_macro = true;
            continue;
        }
        if in_macro && line.trim() == "}" {
            break;
        }
        if in_macro {
            if let Some(pos) = line.find("=>") {
                let fn_name = line[..pos].trim().trim_end_matches(',');
                if !fn_name.is_empty() {
                    exitcodes.push(fn_name.to_string());
                }
            }
        }
    }

    // Count usage of each exitcode function in src/
    let mut counts: HashMap<String, usize> = HashMap::new();
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    fn visit_dir(dir: &Path, counts: &mut HashMap<String, usize>, exitcodes: &[String]) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    visit_dir(&path, counts, exitcodes);
                } else if path.extension().map_or(false, |e| e == "rs") {
                    if let Ok(contents) = fs::read_to_string(&path) {
                        for exitcode in exitcodes {
                            let pattern = format!("exitcode::{}(", exitcode);
                            *counts.entry(exitcode.clone()).or_insert(0) += contents.matches(&pattern).count();
                        }
                    }
                }
            }
        }
    }

    visit_dir(&src_dir, &mut counts, &exitcodes);

    // Assert each exitcode is called exactly once
    for exitcode in &exitcodes {
        let count = counts.get(exitcode).copied().unwrap_or(0);
        assert_eq!(count, 1, "expected exactly 1 call to exitcode::{}, found {}", exitcode, count);
    }
}
