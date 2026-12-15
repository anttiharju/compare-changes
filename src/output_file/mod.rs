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

    // The actions set this variable even when the caller omits the optional input.
    const INPUT: &str = "COMPARE_CHANGES_OUTPUT_FILE_PATH";
    let input = match env::var(INPUT) {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => {
            let path = write_unique(Path::new(""), array)?;
            println!("{}", path.display());
            return Ok(());
        }
        Err(error) => return Err(format!("Failed to read {INPUT}: {error}")),
    };
    let github_output = env_path("GITHUB_OUTPUT")?;
    let path = if input.is_empty() {
        write_unique(&env_path("RUNNER_TEMP")?, array)?
    } else {
        if input.contains(['\r', '\n']) {
            return Err("output-file-path must contain a single line".to_string());
        }
        let mut path = PathBuf::from(input);
        if path.is_relative() {
            path = env_path("GITHUB_WORKSPACE")?.join(path);
        }
        write(&path, array)?;
        path
    };
    OpenOptions::new()
        .append(true)
        .open(github_output)
        .and_then(|mut output| writeln!(output, "changes={}", path.display()))
        .map_err(|error| format!("Failed to write GITHUB_OUTPUT: {error}"))?;
    Ok(())
}
