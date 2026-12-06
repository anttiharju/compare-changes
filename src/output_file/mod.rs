use std::fs;
use std::path::Path;

pub fn write(path: &Path, array: &str) -> Result<(), String> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(|error| format!("Failed to create directory '{}' for output file: {}", directory.display(), error))?;
    }

    fs::write(path, format!("{}\n", array)).map_err(|error| format!("Failed to write output file '{}': {}", path.display(), error))
}
