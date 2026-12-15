use compare_changes::path_matches;
use std::path::Path;

pub fn run(pattern: &str, files: &[&str], output_file: Option<&Path>) -> Result<(), String> {
    if pattern.is_empty() {
        return Err("No pattern provided in --paths input".to_string());
    }

    let mut filtered = Vec::new();
    for &file in files {
        if path_matches(pattern, &[file])
            .map_err(|error| format!("Failed to filter paths: {}", error))?
            .is_some()
        {
            filtered.push(file);
        }
    }
    let array = serde_json::to_string(&filtered).map_err(|error| format!("Failed to serialize filtered files: {}", error))?;

    if let Some(path) = output_file {
        crate::output_file::write(path, &array)?;
    } else {
        println!("array={}", array);
    }
    Ok(())
}
