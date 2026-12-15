use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn get_paths(wildcard: &Path, key: &str) -> Result<Vec<String>, String> {
    let wildcard_contents = fs::read_to_string(wildcard).map_err(|e| format!("Failed to read wildcard file '{}': {}", wildcard.display(), e))?;
    let yaml: Value = serde_saphyr::from_str(&wildcard_contents).map_err(|e| format!("Failed to parse YAML in '{}': {}", wildcard.display(), e))?;

    let paths = key
        .split('.')
        .try_fold(&yaml, |node, part| node.get(part))
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .ok_or_else(|| format!("Expected a nonempty list of patterns at '{key}' in '{}'", wildcard.display()))?;
    paths
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("Expected a string pattern at '{key}' in '{}'", wildcard.display()))
        })
        .collect()
}

pub fn get_files(path: &Path) -> Result<Vec<String>, String> {
    let file = fs::File::open(path).map_err(|error| format!("Failed to open changes file '{}': {error}", path.display()))?;
    serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|error| format!("Failed to parse changes JSON array in '{}': {error}", path.display()))
}

pub fn parse_inline_paths(input: &str) -> Result<Vec<String>, String> {
    let paths: Vec<String> = input
        .lines()
        .map(|l| {
            let trimmed = l.trim();
            // Strip a single pair of surrounding matching quotes if present.
            if trimmed.len() >= 2 {
                let bytes = trimmed.as_bytes();
                let first = bytes[0];
                let last = bytes[bytes.len() - 1];
                if (first == b'"' || first == b'\'') && first == last {
                    return trimmed[1..trimmed.len() - 1].to_string();
                }
            }
            trimmed.to_string()
        })
        .filter(|l| !l.is_empty())
        .collect();

    if paths.is_empty() {
        Err("No paths provided in --paths input".to_string())
    } else {
        Ok(paths)
    }
}
