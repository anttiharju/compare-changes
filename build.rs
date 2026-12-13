#[cfg(not(feature = "cli"))]
fn main() {}

#[cfg(feature = "cli")]
fn main() {
    if let Some(timestamp) = option_env!("NIX_BUILD_TIME") {
        println!("cargo::rustc-env=BUILD_TIME={timestamp}");
        return;
    }

    let output = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("Cannot run date to get the UTC build time");
    assert!(output.status.success(), "date failed: {}", String::from_utf8_lossy(&output.stderr));
    let timestamp = String::from_utf8(output.stdout).expect("Invalid UTF-8 from date");
    println!("cargo::rustc-env=BUILD_TIME={}", timestamp.trim());
}
