pub mod cli;
pub mod matcher;
pub mod output;
pub mod searcher;
pub mod walker;

pub use cli::Cli;
pub use searcher::{SearchConfig, SearchHit, SearchMode};

use crate::matcher::{build_matcher, wants_case_insensitive};
use crate::output::Renderer;
use crate::searcher::process_entry;
use crate::walker::{build_walker, run_walk};
use std::io::{self, BufWriter};
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::time::Instant;

/// Execute a parsed CLI invocation.
pub fn run(cli: Cli) -> Result<(), String> {
    let start = Instant::now();

    let case_insensitive = wants_case_insensitive(
        &cli.pattern,
        cli.fixed_strings,
        cli.ignore_case,
        cli.case_sensitive,
    );

    let matcher = build_matcher(&cli.pattern, cli.fixed_strings, case_insensitive)
        .map_err(|err| format!("Invalid regex pattern '{}': {}", cli.pattern, err))?;

    let mode = search_mode(&cli);
    let type_extensions = resolve_types(&cli.types)?;
    let builder = build_walker(&cli.path, &cli.globs, cli.hidden, cli.no_ignore)?;

    let max_results = cli
        .max_results
        .unwrap_or(if cli.agent { 100 } else { usize::MAX });

    let config = SearchConfig {
        matcher,
        ext_filter: cli
            .ext
            .as_deref()
            .map(|ext| ext.trim_start_matches('.').to_ascii_lowercase()),
        type_extensions,
        max_filesize: cli.max_filesize,
        max_results,
        context: if mode == SearchMode::Content {
            cli.context
        } else {
            0
        },
        mode,
    };

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let (tx, rx) = mpsc::channel::<Vec<SearchHit>>();
    let match_count = AtomicUsize::new(0);

    run_walk(builder, cli.sort, threads, |entry| {
        process_entry(entry, &config, &tx, &match_count)
    });
    drop(tx);

    let stdout = io::stdout();
    let mut renderer = Renderer::new(BufWriter::new(stdout.lock()), cli.json, cli.agent, mode);

    if cli.sort {
        let mut hits: Vec<SearchHit> = rx.into_iter().flatten().collect();
        hits.sort_by(|a, b| {
            a.path()
                .cmp(b.path())
                .then_with(|| a.line_num().cmp(&b.line_num()))
        });
        for hit in &hits {
            renderer.render(hit);
        }
    } else {
        for group in &rx {
            for hit in &group {
                renderer.render(hit);
            }
        }
    }

    renderer
        .finish(start.elapsed().as_secs_f64() * 1000.0)
        .map_err(|err| format!("failed to write output: {err}"))
}

fn search_mode(cli: &Cli) -> SearchMode {
    if cli.files {
        SearchMode::FileNames
    } else if cli.files_with_matches {
        SearchMode::FilesWithMatches
    } else if cli.count {
        SearchMode::Count
    } else {
        SearchMode::Content
    }
}

fn resolve_types(types: &[String]) -> Result<Option<Vec<&'static str>>, String> {
    if types.is_empty() {
        return Ok(None);
    }

    let mut extensions: Vec<&'static str> = Vec::new();
    for name in types {
        let Some(found) = cli::type_extensions(name) else {
            return Err(format!(
                "Unknown type '{name}'. Supported types: {}",
                cli::SUPPORTED_TYPES.join(", ")
            ));
        };
        for extension in found {
            if !extensions.contains(extension) {
                extensions.push(*extension);
            }
        }
    }
    Ok(Some(extensions))
}
