use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

fn write(path: &Path, array: &str) -> Result<(), String> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(|error| format!("Failed to create directory '{}' for output file: {}", directory.display(), error))?;
    }

    fs::write(path, format!("{array}\n")).map_err(|error| format!("Failed to write output file '{}': {}", path.display(), error))
}

fn write_unique(directory: &Path, array: &str) -> Result<PathBuf, String> {
    let mut path = directory.join("changes.json");
    let mut index = 0;
    loop {
        match File::create_new(&path) {
            Ok(mut file) => {
                writeln!(file, "{array}").map_err(|error| format!("Failed to write output file '{}': {}", path.display(), error))?;
                return Ok(path);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                index += 1;
                path = directory.join(format!("changes-{index}.json"));
            }
            Err(error) => return Err(format!("Failed to create output file '{}': {}", path.display(), error)),
        }
    }
}

fn env_path(name: &str) -> Result<PathBuf, String> {
    let value = env::var(name).map_err(|error| format!("Failed to read {name}: {error}"))?;
    if value.is_empty() || value.contains(['\r', '\n']) {
        return Err(format!("{name} must contain a nonempty path on one line"));
    }
    Ok(PathBuf::from(value))
}

pub fn write_changes(output_file: Option<&Path>, array: &str) -> Result<(), String> {
    if let Some(path) = output_file {
        return write(path, array);
    }

    const INPUT: &str = "COMPARE_CHANGES_OUTPUT_PATH";
    if env::var_os(INPUT).is_none() {
        let path = write_unique(Path::new(""), array)?;
        println!("{}", path.display());
        return Ok(());
    }

    let mut directory = env_path(INPUT)?;
    if directory.is_relative() {
        directory = env_path("GITHUB_WORKSPACE")?.join(directory);
    }
    let github_output = env_path("GITHUB_OUTPUT")?;
    fs::create_dir_all(&directory).map_err(|error| format!("Failed to create output directory '{}': {}", directory.display(), error))?;
    let path = write_unique(&directory, array)?;
    OpenOptions::new()
        .append(true)
        .open(github_output)
        .and_then(|mut output| writeln!(output, "changes={}", path.display()))
        .map_err(|error| format!("Failed to write GITHUB_OUTPUT: {error}"))?;
    Ok(())
}
