use clap::builder::{NonEmptyStringValueParser, TypedValueParser};
use clap::{ArgGroup, Parser};
use std::path::PathBuf;

mod style;
use style::get_style;

// Composite actions pass an empty string for each omitted input.
fn input_env(name: &'static str) -> Option<&'static str> {
    match std::env::var_os(name) {
        Some(value) if value.is_empty() => None,
        _ => Some(name),
    }
}

#[derive(Parser)]
#[command(
    version,
    about = "Compare or filter changed files with wildcard paths, or find changed files from GitHub event context with --find.",
    styles = get_style(),
    group(ArgGroup::new("array_output").multiple(true).args(["find", "filter"]))
)]
pub struct Args {
    /// Find changed files from the git diff base inferred from GitHub Actions event context
    #[arg(short, long, default_value_t = false, conflicts_with_all = ["workflow", "paths", "changes", "validate", "filter"])]
    pub find: bool,

    /// Disable git rename detection, so that --find lists both the old and the new path of a renamed file
    #[arg(long, env = "COMPARE_CHANGES_INCLUDE_RENAMED_PATHS", default_value_t = false, requires = "find", conflicts_with_all = ["workflow", "paths", "changes", "validate", "filter"])]
    pub no_renames: bool,

    /// Write the changed paths that match one pattern to a JSON file
    #[arg(long, default_value_t = false, requires = "paths", conflicts_with_all = ["find", "validate", "workflow"])]
    pub filter: bool,

    /// Validate that workflow and action path patterns match at least one file in the repository
    #[arg(long, default_value_t = false, conflicts_with_all = ["workflow", "paths", "changes", "find", "filter"])]
    pub validate: bool,

    /// Validate repository path patterns before a comparison
    #[arg(long, env = input_env("COMPARE_CHANGES_VALIDATE"))]
    pub validate_before_compare: bool,

    /// Workflow file under .github/workflows/
    #[arg(short, long, env = input_env("COMPARE_CHANGES_WORKFLOW"), value_name = "FILE", required_unless_present_any = ["find", "validate", "paths"], conflicts_with = "paths")]
    pub workflow: Option<PathBuf>,

    /// Dot-separated YAML key for the list of path patterns in the workflow
    #[arg(long, env = input_env("COMPARE_CHANGES_WORKFLOW_KEY"), default_value = "on.push.paths")]
    pub workflow_key: String,

    /// Newline-separated comparison patterns, or one pattern with --filter (alternative to --workflow)
    #[arg(short, long, env = input_env("COMPARE_CHANGES_PATHS"), value_name = "PATHS", required_unless_present_any = ["find", "validate", "workflow"])]
    pub paths: Option<String>,

    /// Read the JSON array of changed paths from FILE
    #[arg(short, long, env = input_env("COMPARE_CHANGES_FILE"), value_name = "FILE", required_unless_present_any = ["find", "validate"])]
    pub changes: Option<PathBuf>,

    /// Write --find or --filter results to FILE. By default, create a unique file in the current directory and print its path
    #[arg(long, value_name = "FILE", requires = "array_output", value_parser = NonEmptyStringValueParser::new().map(PathBuf::from))]
    pub output_file: Option<PathBuf>,

    /// Enable debug output
    #[arg(short, long, env = "COMPARE_CHANGES_DEBUG")]
    pub debug: bool,
}

pub fn parse_args() -> Args {
    let mut args = Args::parse();

    if let Some(workflow) = args.workflow.take() {
        // Apply the prefix transformation to workflow
        let prefixed = PathBuf::from(".github/workflows").join(workflow);
        args.workflow = Some(prefixed);
    }

    args
}
