mod cli;
mod exitcode;
mod filter;
mod find;
mod output_file;
mod parse;
mod validate;

use compare_changes::paths_match;

fn main() {
    let args = cli::parse_args();

    if args.find {
        if let Err(err) = find::run(args.debug, args.no_renames, args.output_file.as_deref()) {
            eprintln!("{}", err);
            std::process::exit(exitcode::find_error());
        }
        return;
    }

    let workflow = args.workflow.as_ref();
    let inline_paths = args.paths.as_deref();

    let paths_result = if args.filter || args.validate {
        Ok(Vec::new())
    } else if let Some(inline) = inline_paths {
        parse::parse_inline_paths(inline).map(|paths| {
            if args.debug {
                println!("inline paths:");
                for path in &paths {
                    println!("- {}", path);
                }
            }
            paths
        })
    } else {
        let workflow = workflow.expect("workflow is required unless --find or --paths");
        parse::get_paths(workflow, &args.workflow_key).map(|paths| {
            if args.debug {
                println!("{}.{}:", workflow.display(), args.workflow_key);
                for path in &paths {
                    println!("- {}", path);
                }
            }
            paths
        })
    };

    let paths = match paths_result {
        Ok(paths) => paths,
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(exitcode::path_error());
        }
    };

    if args.validate || (args.validate_before_compare && !args.filter) {
        let selected = workflow.map(|file| (file.as_path(), args.workflow_key.as_str(), paths.as_slice()));
        if let Err(err) = validate::run(args.debug, selected) {
            eprintln!("{}", err);
            std::process::exit(exitcode::validate_error());
        }
        if args.validate {
            return;
        }
    }

    let changes = args.changes.as_deref().expect("--changes is required for comparison and filtering");
    let files = match parse::get_files(changes) {
        Ok(files) => {
            if args.debug {
                println!("files:");
                for file in &files {
                    println!("- {}", file);
                }
            }
            files
        }
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(exitcode::file_error());
        }
    };

    let file_refs: Vec<&str> = files.iter().map(|s| s.as_str()).collect();

    if args.filter {
        let pattern = inline_paths.expect("--paths is required with --filter");
        if let Err(err) = filter::run(pattern, &file_refs, args.output_file.as_deref()) {
            eprintln!("{}", err);
            std::process::exit(exitcode::filter_error());
        }
        return;
    }

    let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    let changed = match paths_match(&path_refs, &file_refs) {
        Ok(Some((pi, fi))) => {
            println!("path '{}' matched file '{}'", paths[pi], files[fi]);
            true
        }
        Ok(None) => false,
        Err(e) => {
            eprintln!("Failed to compare paths: {}", e);
            std::process::exit(exitcode::match_error());
        }
    };

    println!("changed={}", changed);

    if let Ok(github_output) = std::env::var("GITHUB_OUTPUT") {
        if !github_output.is_empty() {
            use std::fs::OpenOptions;
            use std::io::Write;
            if let Ok(mut file) = OpenOptions::new().append(true).open(github_output) {
                let _ = writeln!(file, "changed={}", changed);
            }
        }
    }
}
