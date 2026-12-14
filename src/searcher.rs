use crate::matcher::Matcher;
use ignore::{DirEntry, WalkState};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::str;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

/// How matching files should be reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    /// Print matching lines (optionally with context).
    Content,
    /// Search file names instead of file contents.
    FileNames,
    /// Print each matching path once (`-l`).
    FilesWithMatches,
    /// Print one match count per file (`-c`).
    Count,
}

pub struct SearchConfig {
    pub matcher: Matcher,
    pub ext_filter: Option<String>,
    pub type_extensions: Option<Vec<&'static str>>,
    pub max_filesize: Option<u64>,
    pub max_results: usize,
    pub context: usize,
    pub mode: SearchMode,
}

#[derive(Debug)]
pub enum SearchHit {
    File(PathBuf),
    Line {
        path: PathBuf,
        line_num: usize,
        text: String,
        is_context: bool,
    },
    Count {
        path: PathBuf,
        count: usize,
    },
}

impl SearchHit {
    pub fn path(&self) -> &Path {
        match self {
            SearchHit::File(path) | SearchHit::Count { path, .. } => path,
            SearchHit::Line { path, .. } => path,
        }
    }

    pub fn line_num(&self) -> usize {
        match self {
            SearchHit::File(_) | SearchHit::Count { .. } => 0,
            SearchHit::Line { line_num, .. } => *line_num,
        }
    }
}

pub fn process_entry(
    entry: Result<DirEntry, ignore::Error>,
    config: &SearchConfig,
    tx: &mpsc::Sender<Vec<SearchHit>>,
    match_count: &AtomicUsize,
) -> WalkState {
    if at_cap(match_count, config.max_results) {
        return WalkState::Quit;
    }

    let entry = match entry {
        Ok(entry) => entry,
        Err(_) => return WalkState::Continue,
    };

    if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
        return WalkState::Continue;
    }

    let path = entry.path();

    if !path_matches_filters(path, config) {
        return WalkState::Continue;
    }

    if let Some(max_size) = config.max_filesize {
        match entry.metadata() {
            Ok(metadata) if metadata.len() <= max_size => {}
            _ => return WalkState::Continue,
        }
    }

    if config.mode == SearchMode::FileNames {
        let path_str = path.to_string_lossy();
        if !config.matcher.is_match(&path_str) {
            return WalkState::Continue;
        }
        return if claim_slot(match_count, config.max_results) {
            let _ = tx.send(vec![SearchHit::File(path.to_path_buf())]);
            if at_cap(match_count, config.max_results) {
                WalkState::Quit
            } else {
                WalkState::Continue
            }
        } else {
            WalkState::Quit
        };
    }

    search_file(path, config, tx, match_count)
}

fn path_matches_filters(path: &Path, config: &SearchConfig) -> bool {
    let extension = path.extension().and_then(|s| s.to_str());

    if let Some(filter) = config.ext_filter.as_deref() {
        let matches = extension
            .map(|ext| ext.eq_ignore_ascii_case(filter))
            .unwrap_or(false);
        if !matches {
            return false;
        }
    }

    if let Some(types) = config.type_extensions.as_deref() {
        let Some(extension) = extension else {
            return false;
        };
        if !types
            .iter()
            .any(|type_ext| extension.eq_ignore_ascii_case(type_ext))
        {
            return false;
        }
    }

    true
}

fn search_file(
    path: &Path,
    config: &SearchConfig,
    tx: &mpsc::Sender<Vec<SearchHit>>,
    match_count: &AtomicUsize,
) -> WalkState {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return WalkState::Continue,
    };

    let mut reader = BufReader::new(file);
    let mut buf = Vec::new();
    let mut line_num = 0usize;

    // Hits are buffered per file so that a file which turns out to be binary
    // or non-UTF-8 never emits partial results.
    let mut hits: Vec<SearchHit> = Vec::new();
    let mut claimed = 0usize;
    let mut before: VecDeque<(usize, String)> = VecDeque::new();
    let mut after_remaining = 0usize;
    let mut last_printed_line = 0usize;
    let mut aborted = false;
    let mut file_matches = 0usize;

    loop {
        // Once the global cap is reached, still finish the after-context of
        // the last match so its surrounding lines are not cut off.
        if config.mode == SearchMode::Content
            && after_remaining == 0
            && at_cap(match_count, config.max_results)
        {
            break;
        }

        buf.clear();
        let bytes_read = match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };

        // Skip binary files cleanly: a NUL byte or invalid UTF-8 anywhere in
        // the file discards all buffered hits for that file.
        if buf[..bytes_read].contains(&0) {
            aborted = true;
            break;
        }

        let line = match str::from_utf8(&buf[..bytes_read]) {
            Ok(line) => line.trim_end_matches(['\r', '\n']),
            Err(_) => {
                aborted = true;
                break;
            }
        };

        line_num += 1;

        if config.matcher.is_match(line) {
            match config.mode {
                SearchMode::Content => {
                    if !claim_slot(match_count, config.max_results) {
                        break;
                    }
                    claimed += 1;

                    for (num, text) in before.drain(..) {
                        if num > last_printed_line {
                            hits.push(SearchHit::Line {
                                path: path.to_path_buf(),
                                line_num: num,
                                text,
                                is_context: true,
                            });
                            last_printed_line = num;
                        }
                    }

                    hits.push(SearchHit::Line {
                        path: path.to_path_buf(),
                        line_num,
                        text: line.to_string(),
                        is_context: false,
                    });
                    last_printed_line = line_num;
                    after_remaining = config.context;
                }
                SearchMode::FilesWithMatches => {
                    file_matches = 1;
                    break;
                }
                SearchMode::Count => file_matches += 1,
                SearchMode::FileNames => {
                    unreachable!("file-name searches do not call search_file")
                }
            }
        } else if config.mode == SearchMode::Content && after_remaining > 0 {
            if line_num > last_printed_line {
                hits.push(SearchHit::Line {
                    path: path.to_path_buf(),
                    line_num,
                    text: line.to_string(),
                    is_context: true,
                });
                last_printed_line = line_num;
            }
            after_remaining -= 1;
        } else if config.mode == SearchMode::Content && config.context > 0 {
            before.push_back((line_num, line.to_string()));
            if before.len() > config.context {
                before.pop_front();
            }
        }
    }

    if aborted {
        release_slots(match_count, claimed);
        return WalkState::Continue;
    }

    match config.mode {
        SearchMode::Content => {
            if !hits.is_empty() {
                let _ = tx.send(hits);
            }
        }
        SearchMode::FilesWithMatches => {
            if file_matches > 0 {
                if !claim_slot(match_count, config.max_results) {
                    return WalkState::Quit;
                }
                let _ = tx.send(vec![SearchHit::File(path.to_path_buf())]);
            }
        }
        SearchMode::Count => {
            if file_matches > 0 {
                if !claim_slot(match_count, config.max_results) {
                    return WalkState::Quit;
                }
                let _ = tx.send(vec![SearchHit::Count {
                    path: path.to_path_buf(),
                    count: file_matches,
                }]);
            }
        }
        SearchMode::FileNames => {
            unreachable!("file-name searches do not call search_file")
        }
    }

    if at_cap(match_count, config.max_results) {
        WalkState::Quit
    } else {
        WalkState::Continue
    }
}

fn at_cap(counter: &AtomicUsize, max_results: usize) -> bool {
    counter.load(Ordering::Relaxed) >= max_results
}

fn claim_slot(counter: &AtomicUsize, max_results: usize) -> bool {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current >= max_results {
            return false;
        }
        match counter.compare_exchange_weak(
            current,
            current + 1,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return true,
            Err(actual) => current = actual,
        }
    }
}

fn release_slots(counter: &AtomicUsize, count: usize) {
    if count > 0 {
        counter.fetch_sub(count, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matcher::build_matcher;

    fn config(
        ext_filter: Option<&str>,
        type_extensions: Option<Vec<&'static str>>,
    ) -> SearchConfig {
        SearchConfig {
            matcher: build_matcher("needle", true, false).unwrap(),
            ext_filter: ext_filter.map(str::to_string),
            type_extensions,
            max_filesize: None,
            max_results: usize::MAX,
            context: 0,
            mode: SearchMode::Content,
        }
    }

    #[test]
    fn extension_filter_is_case_insensitive() {
        let config = config(Some("rs"), None);
        assert!(path_matches_filters(Path::new("src/Main.RS"), &config));
        assert!(!path_matches_filters(Path::new("src/Main.PY"), &config));
        assert!(!path_matches_filters(Path::new("src/Main"), &config));
    }

    #[test]
    fn type_filter_matches_any_extension_in_the_group() {
        let config = config(None, Some(vec!["ts", "tsx"]));
        assert!(path_matches_filters(Path::new("src/main.ts"), &config));
        assert!(path_matches_filters(Path::new("src/App.TSX"), &config));
        assert!(!path_matches_filters(Path::new("src/lib.rs"), &config));
        assert!(!path_matches_filters(Path::new("Makefile"), &config));
    }

    #[test]
    fn ext_and_type_filters_are_combined() {
        let config = config(Some("rs"), Some(vec!["rs", "py"]));
        assert!(path_matches_filters(Path::new("src/lib.rs"), &config));
        assert!(!path_matches_filters(Path::new("src/app.py"), &config));
    }
}
