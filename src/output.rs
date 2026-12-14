use crate::searcher::{SearchHit, SearchMode};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Renderer<W: Write> {
    out: W,
    json: bool,
    agent: bool,
    mode: SearchMode,
    matches: usize,
    files: usize,
    last_line_path: Option<PathBuf>,
    last_line_num: usize,
    wrote_line: bool,
}

impl<W: Write> Renderer<W> {
    pub fn new(out: W, json: bool, agent: bool, mode: SearchMode) -> Self {
        Renderer {
            out,
            json,
            agent,
            mode,
            matches: 0,
            files: 0,
            last_line_path: None,
            last_line_num: 0,
            wrote_line: false,
        }
    }

    pub fn render(&mut self, hit: &SearchHit) {
        match hit {
            SearchHit::File(path) => {
                self.files += 1;
                if self.json {
                    let record = serde_json::json!({
                        "path": path.to_string_lossy(),
                        "type": "file",
                    });
                    let _ = writeln!(self.out, "{record}");
                } else {
                    let _ = writeln!(self.out, "{}", path.display());
                }
            }
            SearchHit::Count { path, count } => {
                self.files += 1;
                self.matches += count;
                if self.json {
                    let record = serde_json::json!({
                        "path": path.to_string_lossy(),
                        "count": count,
                        "type": "count",
                    });
                    let _ = writeln!(self.out, "{record}");
                } else {
                    let _ = writeln!(self.out, "{}:{}", path.display(), count);
                }
            }
            SearchHit::Line {
                path,
                line_num,
                text,
                is_context,
            } => {
                if !is_context {
                    self.matches += 1;
                }

                if self.json {
                    let record = serde_json::json!({
                        "path": path.to_string_lossy(),
                        "line": line_num,
                        "text": text,
                        "type": if *is_context { "context" } else { "match" },
                    });
                    let _ = writeln!(self.out, "{record}");
                } else if self.agent {
                    let separator = if *is_context { '-' } else { ':' };
                    let _ = writeln!(
                        self.out,
                        "{}:{}{}{}",
                        path.display(),
                        line_num,
                        separator,
                        text.trim()
                    );
                } else {
                    if self.needs_separator(path, *line_num) {
                        let _ = writeln!(self.out, "--");
                    }
                    let separator = if *is_context { '-' } else { ':' };
                    let _ = writeln!(
                        self.out,
                        "{}{}{}{} {}",
                        path.display(),
                        separator,
                        line_num,
                        separator,
                        text
                    );
                }

                self.last_line_path = Some(path.clone());
                self.last_line_num = *line_num;
                self.wrote_line = true;
            }
        }
    }

    pub fn finish(&mut self, elapsed_ms: f64) -> io::Result<()> {
        if !self.agent && !self.json {
            match self.mode {
                SearchMode::FileNames | SearchMode::FilesWithMatches => {
                    writeln!(
                        self.out,
                        "\n{} files found in {:.2} ms",
                        self.files, elapsed_ms
                    )?;
                }
                SearchMode::Count => {
                    writeln!(
                        self.out,
                        "\n{} matches found in {} files in {:.2} ms",
                        self.matches, self.files, elapsed_ms
                    )?;
                }
                SearchMode::Content => {
                    writeln!(
                        self.out,
                        "\n{} matches found in {:.2} ms",
                        self.matches, elapsed_ms
                    )?;
                }
            }
        }
        self.out.flush()
    }

    fn needs_separator(&self, path: &Path, line_num: usize) -> bool {
        if !self.wrote_line {
            return false;
        }
        match self.last_line_path.as_deref() {
            Some(previous) if previous == path => line_num > self.last_line_num + 1,
            Some(_) => true,
            None => false,
        }
    }
}
