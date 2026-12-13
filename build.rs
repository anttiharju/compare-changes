use std::{fs, process::Command};

fn git(args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("--git-dir=.git")
        .args(args)
        .env("TZ", "UTC")
        .output()
        .expect("Cannot run Git to read the source commit time");
    assert!(output.status.success(), "Git failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).expect("Invalid UTF-8 from Git").trim_end().to_owned()
}

fn watch_git_path(path: &str) -> String {
    let path = git(&["rev-parse", "--git-path", path]);
    println!("cargo::rerun-if-changed={path}");
    path
}

fn commit_time() -> String {
    if !std::path::Path::new(".git").exists() {
        println!("cargo::rerun-if-changed=COMMIT_TIME");
        return fs::read_to_string("COMMIT_TIME").expect("Source archives must include COMMIT_TIME");
    }

    // A commit on the current branch changes its ref, not HEAD.
    let head = fs::read_to_string(watch_git_path("HEAD")).expect("Cannot read Git HEAD");
    if let Some(branch) = head.trim_end().strip_prefix("ref: ") {
        watch_git_path(branch);
    }
    git(&["show", "-s", "--date=format-local:%Y-%m-%dT%H:%M:%SZ", "--format=%cd", "HEAD"])
}

fn main() {
    if !cfg!(feature = "cli") {
        return;
    }

    let timestamp = commit_time();
    let timestamp = timestamp.trim_end();
    assert!(!timestamp.is_empty() && !timestamp.contains('\n'), "Expected one source commit timestamp");
    println!("cargo::rustc-env=BUILD_TIME={timestamp}");
}
