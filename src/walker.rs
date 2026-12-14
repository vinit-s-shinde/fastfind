use ignore::overrides::{Override, OverrideBuilder};
use ignore::{DirEntry, WalkBuilder, WalkState};
use std::path::Path;

/// Build glob overrides rooted at the search directory.
pub fn build_overrides(root: &Path, globs: &[String]) -> Result<Option<Override>, String> {
    if globs.is_empty() {
        return Ok(None);
    }

    let mut builder = OverrideBuilder::new(root);
    // Windows filesystems are case-insensitive, so globs should be too.
    if cfg!(windows) {
        builder
            .case_insensitive(true)
            .map_err(|err| format!("Invalid glob configuration: {err}"))?;
    }
    for glob in globs {
        builder
            .add(glob)
            .map_err(|err| format!("Invalid glob '{glob}': {err}"))?;
    }
    builder
        .build()
        .map(Some)
        .map_err(|err| format!("Invalid glob: {err}"))
}

/// Configure traversal: hidden/ignored files, globs, and ignore-file handling.
pub fn build_walker(
    root: &Path,
    globs: &[String],
    hidden: bool,
    no_ignore: bool,
) -> Result<WalkBuilder, String> {
    let mut builder = WalkBuilder::new(root);
    builder.hidden(!hidden);

    if no_ignore {
        builder
            .ignore(false)
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false)
            .parents(false);
    } else {
        builder.git_ignore(true);
    }

    if let Some(overrides) = build_overrides(root, globs)? {
        builder.overrides(overrides);
    }
    Ok(builder)
}

/// Run the traversal, either sorted and single-threaded or parallel.
pub fn run_walk<F>(mut builder: WalkBuilder, sort: bool, threads: usize, visit: F)
where
    F: Fn(Result<DirEntry, ignore::Error>) -> WalkState + Sync,
{
    if sort {
        // Sorting requires a single-threaded walk; directory entries are sorted
        // so traversal (and therefore --max-results) is deterministic.
        builder.sort_by_file_path(|a, b| a.cmp(b));
        for entry in builder.build() {
            if let WalkState::Quit = visit(entry) {
                break;
            }
        }
    } else {
        builder.threads(threads).build_parallel().run(|| {
            let visit = &visit;
            Box::new(visit)
        });
    }
}
