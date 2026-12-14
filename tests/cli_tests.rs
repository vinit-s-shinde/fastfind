use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_DIR_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Self {
        let id = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("fastfind-test-{}-{}", std::process::id(), id));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create test directory");
        TestDir { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, relative: &str, contents: impl AsRef<[u8]>) {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent directory");
        }
        fs::write(path, contents).expect("write test file");
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn fastfind(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fastfind"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run fastfind")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn json_lines(output: &Output) -> Vec<Value> {
    stdout(output)
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).expect("valid JSONL record"))
        .collect()
}

fn non_empty_lines(output: &Output) -> Vec<String> {
    stdout(output)
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn try_symlink_file(original: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(original, link).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(original, link).is_ok()
    }
}

#[test]
fn fixed_strings_bypass_regex_metacharacters() {
    let dir = TestDir::new();
    dir.write("literal.txt", "a.b\naxb\n");

    let literal = fastfind(dir.path(), &["-F", "a.b", "."]);
    assert!(literal.status.success());
    let literal_out = stdout(&literal);
    assert!(literal_out.contains("a.b"), "{literal_out}");
    assert!(!literal_out.contains("axb"), "{literal_out}");
    assert!(literal_out.contains("1 matches found"), "{literal_out}");

    let regex = fastfind(dir.path(), &["a.b", "."]);
    assert!(regex.status.success());
    let regex_out = stdout(&regex);
    assert!(regex_out.contains("a.b"), "{regex_out}");
    assert!(regex_out.contains("axb"), "{regex_out}");
    assert!(regex_out.contains("2 matches found"), "{regex_out}");
}

#[test]
fn smart_case_and_case_overrides() {
    let dir = TestDir::new();
    dir.write("case.txt", "Needle\nNeeDle\nneedle\nNEEDLE\n");

    let smart_lower = fastfind(dir.path(), &["-F", "needle", "--json", "."]);
    assert_eq!(json_lines(&smart_lower).len(), 4);

    let smart_upper = fastfind(dir.path(), &["-F", "Needle", "--json", "."]);
    assert_eq!(json_lines(&smart_upper).len(), 1);

    let ignore_case = fastfind(dir.path(), &["-F", "-i", "Needle", "--json", "."]);
    assert_eq!(json_lines(&ignore_case).len(), 4);

    let case_sensitive = fastfind(dir.path(), &["-F", "-s", "needle", "--json", "."]);
    assert_eq!(json_lines(&case_sensitive).len(), 1);

    let conflicting = fastfind(dir.path(), &["-i", "-s", "needle", "."]);
    assert!(!conflicting.status.success());
}

#[test]
fn context_lines_include_surrounding_lines() {
    let dir = TestDir::new();
    dir.write(
        "ctx.txt",
        "alpha\none\nmatch here\nthree\nfour\nmatch again\nsix\n",
    );

    let output = fastfind(dir.path(), &["-F", "-C", "1", "match", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("ctx.txt-2- one"), "{out}");
    assert!(out.contains("ctx.txt:3: match here"), "{out}");
    assert!(out.contains("ctx.txt-4- three"), "{out}");
    assert!(out.contains("ctx.txt-5- four"), "{out}");
    assert!(out.contains("ctx.txt:6: match again"), "{out}");
    assert!(out.contains("ctx.txt-7- six"), "{out}");
    assert!(!out.contains("--"), "{out}");
    assert!(out.contains("2 matches found"), "{out}");
}

#[test]
fn context_lines_do_not_count_toward_max_results() {
    let dir = TestDir::new();
    dir.write(
        "ctx.txt",
        "alpha\none\nmatch here\nthree\nfour\nmatch again\nsix\n",
    );

    let output = fastfind(dir.path(), &["-F", "-C", "1", "-m", "1", "match", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("ctx.txt:3: match here"), "{out}");
    assert!(out.contains("ctx.txt-4- three"), "{out}");
    assert!(!out.contains("match again"), "{out}");
    assert!(out.contains("1 matches found"), "{out}");
}

#[test]
fn context_groups_are_separated_when_disjoint() {
    let dir = TestDir::new();
    dir.write("ctx.txt", "one\nmatch\ntwo\nthree\nfour\nmatch\nfive\n");

    let output = fastfind(dir.path(), &["-F", "-C", "0", "match", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("--"), "{out}");
}

#[test]
fn agent_mode_context_is_trimmed_and_compact() {
    let dir = TestDir::new();
    dir.write("ctx.txt", "  before  \n   match here   \n  after  \n");

    let output = fastfind(dir.path(), &["-a", "-F", "-C", "1", "match", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("ctx.txt:1-before"), "{out}");
    assert!(out.contains("ctx.txt:2:match here"), "{out}");
    assert!(out.contains("ctx.txt:3-after"), "{out}");
    assert!(!out.contains("matches found"), "{out}");
}

#[test]
fn json_output_is_valid_jsonl() {
    let dir = TestDir::new();
    dir.write("data.txt", "needle\nhaystack needle\n");

    let output = fastfind(dir.path(), &["-F", "--json", "needle", "."]);
    assert!(output.status.success());
    let records = json_lines(&output);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["line"], 1);
    assert_eq!(records[0]["text"], "needle");
    assert_eq!(records[0]["type"], "match");
    assert!(records[0]["path"].as_str().unwrap().ends_with("data.txt"));
    assert_eq!(records[1]["line"], 2);
    assert_eq!(records[1]["text"], "haystack needle");
}

#[test]
fn json_output_marks_context_records() {
    let dir = TestDir::new();
    dir.write("ctx.txt", "before\nneedle\nafter\n");

    let output = fastfind(dir.path(), &["-F", "--json", "-C", "1", "needle", "."]);
    assert!(output.status.success());
    let records = json_lines(&output);
    assert_eq!(records.len(), 3);
    assert_eq!(records[0]["type"], "context");
    assert_eq!(records[0]["text"], "before");
    assert_eq!(records[1]["type"], "match");
    assert_eq!(records[1]["text"], "needle");
    assert_eq!(records[2]["type"], "context");
    assert_eq!(records[2]["text"], "after");
}

#[test]
fn json_output_for_file_hits() {
    let dir = TestDir::new();
    dir.write("main.rs", "fn main() {}\n");

    let output = fastfind(dir.path(), &["-f", "-F", "--json", "main.rs", "."]);
    assert!(output.status.success());
    let records = json_lines(&output);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["type"], "file");
    assert!(records[0]["path"].as_str().unwrap().ends_with("main.rs"));
}

#[test]
fn max_filesize_skips_large_files() {
    let dir = TestDir::new();
    dir.write("large.txt", "needle plus a lot of padding");

    let skipped = fastfind(
        dir.path(),
        &["-a", "-F", "--max-filesize", "10", "needle", "."],
    );
    assert!(skipped.status.success());
    assert!(stdout(&skipped).is_empty(), "{}", stdout(&skipped));

    let searched = fastfind(
        dir.path(),
        &["-a", "-F", "--max-filesize", "1K", "needle", "."],
    );
    assert!(searched.status.success());
    assert!(stdout(&searched).contains("large.txt"));

    let alias = fastfind(
        dir.path(),
        &["-a", "-F", "--max-file-size", "1K", "needle", "."],
    );
    assert!(alias.status.success());
    assert!(stdout(&alias).contains("large.txt"));

    let invalid = fastfind(dir.path(), &["--max-filesize", "nonsense", "needle", "."]);
    assert!(!invalid.status.success());
    assert!(
        stderr(&invalid).contains("invalid size"),
        "{}",
        stderr(&invalid)
    );
}

#[test]
fn glob_include_and_exclude_filters() {
    let dir = TestDir::new();
    dir.write("src/main.rs", "needle\n");
    dir.write("src/lib.rs", "needle\n");
    dir.write("notes.txt", "needle\n");
    dir.write("Cargo.lock", "needle\n");

    let include = fastfind(dir.path(), &["-a", "-F", "-g", "*.rs", "needle", "."]);
    assert!(include.status.success());
    let include_out = stdout(&include);
    assert!(include_out.contains("main.rs"), "{include_out}");
    assert!(include_out.contains("lib.rs"), "{include_out}");
    assert!(!include_out.contains("notes.txt"), "{include_out}");
    assert!(!include_out.contains("Cargo.lock"), "{include_out}");

    let exclude = fastfind(dir.path(), &["-a", "-F", "-g", "!*.lock", "needle", "."]);
    assert!(exclude.status.success());
    let exclude_out = stdout(&exclude);
    assert!(exclude_out.contains("notes.txt"), "{exclude_out}");
    assert!(!exclude_out.contains("Cargo.lock"), "{exclude_out}");

    let subtree = fastfind(dir.path(), &["-a", "-F", "-g", "src/**", "needle", "."]);
    assert!(subtree.status.success());
    let subtree_out = stdout(&subtree);
    assert!(subtree_out.contains("main.rs"), "{subtree_out}");
    assert!(subtree_out.contains("lib.rs"), "{subtree_out}");
    assert!(!subtree_out.contains("notes.txt"), "{subtree_out}");

    let invalid = fastfind(dir.path(), &["-g", "[", "needle", "."]);
    assert!(!invalid.status.success());
    assert!(
        stderr(&invalid).contains("Invalid glob"),
        "{}",
        stderr(&invalid)
    );
}

#[test]
fn max_results_slots_are_released_when_binary_files_are_skipped() {
    let dir = TestDir::new();
    dir.write("a_binary.bin", b"needle\nmore\0binary\n".as_slice());
    dir.write("b_plain.txt", "needle\n");

    let output = fastfind(
        dir.path(),
        &["-a", "-F", "--sort", "-m", "2", "needle", "."],
    );
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("b_plain.txt"), "{out}");
    assert!(!out.contains("a_binary.bin"), "{out}");
    assert_eq!(out.lines().filter(|line| !line.is_empty()).count(), 1);
}

#[test]
fn parallel_context_groups_stay_contiguous_per_file() {
    let dir = TestDir::new();
    for index in 0..12 {
        dir.write(
            &format!("f{index:02}.txt"),
            format!("before {index}\nneedle {index}\nafter {index}\n"),
        );
    }

    let output = fastfind(dir.path(), &["-a", "-F", "-C", "1", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);

    let mut completed = HashSet::new();
    let mut previous_path = "";
    for line in out.lines().filter(|line| !line.is_empty()) {
        let path = line.split(':').next().expect("path prefix");
        if path != previous_path {
            assert!(
                completed.insert(path),
                "file {path} appeared in non-contiguous groups:\n{out}"
            );
            previous_path = path;
        }
    }
    assert_eq!(completed.len(), 12, "{out}");
}

#[test]
fn sort_produces_deterministic_path_order() {
    let dir = TestDir::new();
    dir.write("b.txt", "needle\n");
    dir.write("a.txt", "needle\nneedle\n");
    dir.write("c.txt", "needle\n");

    let mut previous = None;
    for _ in 0..3 {
        let output = fastfind(dir.path(), &["-a", "-F", "--sort", "needle", "."]);
        assert!(output.status.success());
        let out = stdout(&output);
        let a = out.find("a.txt").expect("a.txt result");
        let b = out.find("b.txt").expect("b.txt result");
        let c = out.find("c.txt").expect("c.txt result");
        assert!(a < b && b < c, "unsorted output: {out}");
        if let Some(previous) = &previous {
            assert_eq!(previous, &out, "sorted output changed between runs");
        }
        previous = Some(out);
    }
}

#[test]
fn binary_files_are_skipped_without_partial_output() {
    let dir = TestDir::new();
    dir.write(
        "binary.bin",
        b"needle\nmore text\nsome\0binary\nneedle\n".as_slice(),
    );
    dir.write(
        "invalid.txt",
        b"needle\nmore text\n\xFF\xFE\nneedle\n".as_slice(),
    );
    dir.write("plain.txt", "needle\n");

    let output = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("plain.txt"), "{out}");
    assert!(!out.contains("binary.bin"), "{out}");
    assert!(!out.contains("invalid.txt"), "{out}");
}

#[test]
fn crlf_lines_are_trimmed() {
    let dir = TestDir::new();
    dir.write("crlf.txt", b"needle\r\nother\r\n".as_slice());

    let output = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("crlf.txt:1:needle"), "{out}");
    assert!(!out.contains('\r'), "{out}");
}

#[test]
fn agent_mode_caps_results_at_one_hundred_by_default() {
    let dir = TestDir::new();
    let contents = "needle\n".repeat(150);
    dir.write("many.txt", contents);

    let output = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    let count = out.lines().filter(|line| !line.is_empty()).count();
    assert_eq!(count, 100, "agent output should be capped at 100 lines");
}

#[test]
fn max_results_early_exit_and_zero_limit() {
    let dir = TestDir::new();
    dir.write("many.txt", "needle\n".repeat(50));

    let capped = fastfind(dir.path(), &["-a", "-F", "-m", "5", "needle", "."]);
    assert!(capped.status.success());
    let capped_out = stdout(&capped);
    assert_eq!(
        capped_out.lines().filter(|line| !line.is_empty()).count(),
        5
    );

    let zero = fastfind(dir.path(), &["-F", "-m", "0", "needle", "."]);
    assert!(zero.status.success());
    let zero_out = stdout(&zero);
    assert!(!zero_out.contains("needle"), "{zero_out}");
    assert!(zero_out.contains("0 matches found"), "{zero_out}");
}

#[test]
fn files_mode_still_works_with_new_flags() {
    let dir = TestDir::new();
    dir.write("src/main.rs", "fn main() {}\n");
    dir.write("src/lib.rs", "pub fn helper() {}\n");

    let output = fastfind(
        dir.path(),
        &["-a", "-f", "-F", "-i", "-g", "*.rs", "MAIN.RS", "."],
    );
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("main.rs"), "{out}");
    assert!(!out.contains("lib.rs"), "{out}");
}

#[test]
fn files_with_matches_prints_each_path_once() {
    let dir = TestDir::new();
    dir.write("a.txt", "needle\nneedle again\n");
    dir.write("b.txt", "nothing here\n");
    dir.write("c.txt", "needle here\n");

    let output = fastfind(dir.path(), &["-a", "-l", "-F", "--sort", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert_eq!(out.matches("a.txt").count(), 1, "{out}");
    assert_eq!(out.matches("c.txt").count(), 1, "{out}");
    assert!(!out.contains("b.txt"), "{out}");
    assert_eq!(
        out.lines().filter(|line| !line.is_empty()).count(),
        2,
        "{out}"
    );

    let human = fastfind(dir.path(), &["-l", "-F", "needle", "."]);
    assert!(human.status.success());
    assert!(
        stdout(&human).contains("2 files found"),
        "{}",
        stdout(&human)
    );

    let json = fastfind(
        dir.path(),
        &["--files-with-matches", "-F", "--json", "needle", "."],
    );
    assert!(json.status.success());
    let records = json_lines(&json);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record["type"] == "file"));
}

#[test]
fn files_with_matches_skips_binary_files() {
    let dir = TestDir::new();
    dir.write("binary.bin", b"\0needle\n".as_slice());
    dir.write("plain.txt", "needle\n");

    let output = fastfind(dir.path(), &["-a", "-l", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("plain.txt"), "{out}");
    assert!(!out.contains("binary.bin"), "{out}");
}

#[test]
fn count_reports_matching_lines_per_file() {
    let dir = TestDir::new();
    dir.write("a.txt", "needle\nhay needle\nnothing\n");
    dir.write("b.txt", "needle\nneedle\nneedle\n");
    dir.write("c.txt", "nothing\n");

    let output = fastfind(dir.path(), &["-a", "-c", "-F", "--sort", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].ends_with("a.txt:2"), "{out}");
    assert!(lines[1].ends_with("b.txt:3"), "{out}");
    assert!(!out.contains("c.txt"), "{out}");

    let human = fastfind(dir.path(), &["-c", "-F", "needle", "."]);
    assert!(human.status.success());
    assert!(
        stdout(&human).contains("5 matches found in 2 files"),
        "{}",
        stdout(&human)
    );

    let json = fastfind(dir.path(), &["-c", "-F", "--json", "needle", "."]);
    assert!(json.status.success());
    let records = json_lines(&json);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record["type"] == "count"));
    let total: u64 = records
        .iter()
        .map(|record| record["count"].as_u64().expect("numeric count"))
        .sum();
    assert_eq!(total, 5);
}

#[test]
fn count_skips_binary_files() {
    let dir = TestDir::new();
    dir.write("binary.bin", b"needle\nmore\0binary\n".as_slice());
    dir.write("plain.txt", "needle\nneedle\n");

    let output = fastfind(dir.path(), &["-a", "-c", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("plain.txt:2"), "{out}");
    assert!(!out.contains("binary.bin"), "{out}");
}

#[test]
fn file_level_modes_cap_records_at_max_results() {
    let dir = TestDir::new();
    for index in 0..5 {
        dir.write(&format!("f{index}.txt"), "needle\n");
    }

    let listed = fastfind(dir.path(), &["-a", "-l", "-F", "-m", "2", "needle", "."]);
    assert!(listed.status.success());
    assert_eq!(
        stdout(&listed)
            .lines()
            .filter(|line| !line.is_empty())
            .count(),
        2,
        "{}",
        stdout(&listed)
    );

    let counted = fastfind(dir.path(), &["-a", "-c", "-F", "-m", "2", "needle", "."]);
    assert!(counted.status.success());
    assert_eq!(
        stdout(&counted)
            .lines()
            .filter(|line| !line.is_empty())
            .count(),
        2,
        "{}",
        stdout(&counted)
    );
}

#[test]
fn hidden_files_require_the_hidden_flag() {
    let dir = TestDir::new();
    dir.write(".hidden.txt", "needle\n");
    dir.write("visible.txt", "needle\n");

    let default = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(default.status.success());
    let default_out = stdout(&default);
    assert!(default_out.contains("visible.txt"), "{default_out}");
    assert!(!default_out.contains(".hidden.txt"), "{default_out}");

    let hidden = fastfind(dir.path(), &["-a", "-F", "--hidden", "needle", "."]);
    assert!(hidden.status.success());
    let hidden_out = stdout(&hidden);
    assert!(hidden_out.contains("visible.txt"), "{hidden_out}");
    assert!(hidden_out.contains(".hidden.txt"), "{hidden_out}");
}

#[test]
fn no_ignore_includes_ignored_files() {
    let dir = TestDir::new();
    dir.write(".ignore", "ignored.txt\n");
    dir.write("ignored.txt", "needle\n");
    dir.write("visible.txt", "needle\n");

    let default = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(default.status.success());
    let default_out = stdout(&default);
    assert!(default_out.contains("visible.txt"), "{default_out}");
    assert!(!default_out.contains("ignored.txt"), "{default_out}");

    let no_ignore = fastfind(dir.path(), &["-a", "-F", "--no-ignore", "needle", "."]);
    assert!(no_ignore.status.success());
    let no_ignore_out = stdout(&no_ignore);
    assert!(no_ignore_out.contains("visible.txt"), "{no_ignore_out}");
    assert!(no_ignore_out.contains("ignored.txt"), "{no_ignore_out}");
}

#[test]
fn type_presets_filter_extensions() {
    let dir = TestDir::new();
    dir.write("main.rs", "needle\n");
    dir.write("app.py", "needle\n");
    dir.write("main.ts", "needle\n");
    dir.write("main.js", "needle\n");
    dir.write("notes.txt", "needle\n");

    let rust = fastfind(dir.path(), &["-a", "-F", "-t", "rust", "needle", "."]);
    assert!(rust.status.success());
    let rust_out = stdout(&rust);
    assert!(rust_out.contains("main.rs"), "{rust_out}");
    assert!(!rust_out.contains("app.py"), "{rust_out}");
    assert!(!rust_out.contains("main.ts"), "{rust_out}");
    assert!(!rust_out.contains("notes.txt"), "{rust_out}");

    let python = fastfind(dir.path(), &["-a", "-F", "-t", "py", "needle", "."]);
    assert!(python.status.success());
    let python_out = stdout(&python);
    assert!(python_out.contains("app.py"), "{python_out}");
    assert!(!python_out.contains("main.rs"), "{python_out}");

    let typescript = fastfind(dir.path(), &["-a", "-F", "-t", "ts", "needle", "."]);
    assert!(typescript.status.success());
    let typescript_out = stdout(&typescript);
    assert!(typescript_out.contains("main.ts"), "{typescript_out}");
    assert!(!typescript_out.contains("main.js"), "{typescript_out}");

    let javascript = fastfind(dir.path(), &["-a", "-F", "-t", "js", "needle", "."]);
    assert!(javascript.status.success());
    let javascript_out = stdout(&javascript);
    assert!(javascript_out.contains("main.js"), "{javascript_out}");
    assert!(!javascript_out.contains("main.ts"), "{javascript_out}");

    let multiple = fastfind(
        dir.path(),
        &[
            "-a", "-F", "-t", "rust", "-t", "python", "--sort", "needle", ".",
        ],
    );
    assert!(multiple.status.success());
    let multiple_out = stdout(&multiple);
    assert!(multiple_out.contains("main.rs"), "{multiple_out}");
    assert!(multiple_out.contains("app.py"), "{multiple_out}");
    assert!(!multiple_out.contains("main.ts"), "{multiple_out}");

    let file_names = fastfind(dir.path(), &["-a", "-f", "-t", "rust", "-F", "main", "."]);
    assert!(file_names.status.success());
    let file_names_out = stdout(&file_names);
    assert!(file_names_out.contains("main.rs"), "{file_names_out}");
    assert!(!file_names_out.contains("main.ts"), "{file_names_out}");

    let unknown = fastfind(dir.path(), &["-t", "cobol", "needle", "."]);
    assert!(!unknown.status.success());
    assert!(
        stderr(&unknown).contains("Unknown type 'cobol'"),
        "{}",
        stderr(&unknown)
    );
}

#[test]
fn max_count_caps_matches_per_file() {
    let dir = TestDir::new();
    dir.write("a.txt", "needle\n".repeat(5));
    dir.write("b.txt", "needle\n".repeat(3));

    let content = fastfind(
        dir.path(),
        &["-a", "-F", "--sort", "--max-count", "2", "needle", "."],
    );
    assert!(content.status.success());
    let out = stdout(&content);
    assert_eq!(out.matches("a.txt").count(), 2, "{out}");
    assert_eq!(out.matches("b.txt").count(), 2, "{out}");

    let counted = fastfind(
        dir.path(),
        &[
            "-a",
            "-c",
            "-F",
            "--sort",
            "--max-count",
            "2",
            "needle",
            ".",
        ],
    );
    assert!(counted.status.success());
    let lines = non_empty_lines(&counted);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].ends_with("a.txt:2"), "{lines:?}");
    assert!(lines[1].ends_with("b.txt:2"), "{lines:?}");

    let zero = fastfind(dir.path(), &["-a", "-F", "--max-count", "0", "needle", "."]);
    assert!(zero.status.success());
    assert!(stdout(&zero).is_empty(), "{}", stdout(&zero));
}

#[test]
fn files_without_match_lists_non_matching_files() {
    let dir = TestDir::new();
    dir.write("a.txt", "needle\n");
    dir.write("b.txt", "nothing here\n");
    dir.write("c.txt", "also nothing\n");
    dir.write("binary.bin", b"nothing\0here\n".as_slice());

    let output = fastfind(
        dir.path(),
        &["-a", "--files-without-match", "-F", "--sort", "needle", "."],
    );
    assert!(output.status.success());
    let lines = non_empty_lines(&output);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().any(|line| line.contains("b.txt")), "{lines:?}");
    assert!(lines.iter().any(|line| line.contains("c.txt")), "{lines:?}");
    assert!(!stdout(&output).contains("a.txt"), "{}", stdout(&output));
    assert!(
        !stdout(&output).contains("binary.bin"),
        "{}",
        stdout(&output)
    );

    let json = fastfind(
        dir.path(),
        &["--files-without-match", "-F", "--json", "needle", "."],
    );
    assert!(json.status.success());
    let records = json_lines(&json);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record["type"] == "file"));

    let human = fastfind(dir.path(), &["--files-without-match", "-F", "needle", "."]);
    assert!(human.status.success());
    assert!(
        stdout(&human).contains("2 files found"),
        "{}",
        stdout(&human)
    );

    let conflicting = fastfind(
        dir.path(),
        &["--files-without-match", "-l", "-F", "needle", "."],
    );
    assert!(!conflicting.status.success());
}

#[test]
fn stats_are_reported_on_stderr_and_do_not_corrupt_json() {
    let dir = TestDir::new();
    dir.write("a.txt", "needle\n");
    dir.write("b.txt", "nothing\n");

    let output = fastfind(dir.path(), &["-F", "--stats", "--json", "needle", "."]);
    assert!(output.status.success());

    let records = json_lines(&output);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["type"], "match");
    assert!(!stdout(&output).contains("files scanned"));

    let err = stderr(&output);
    assert!(err.contains("files scanned: 2"), "{err}");
    assert!(err.contains("files matched: 1"), "{err}");
    assert!(err.contains("matching lines: 1"), "{err}");
    assert!(err.contains("bytes searched:"), "{err}");
    assert!(err.contains("elapsed:"), "{err}");
}

#[test]
fn thread_count_is_configurable_and_validated() {
    let dir = TestDir::new();
    for index in 0..50 {
        dir.write(&format!("f{index:02}.txt"), "needle\n".repeat(4));
    }

    for threads in ["1", "4"] {
        let output = fastfind(
            dir.path(),
            &["-a", "-c", "-F", "-j", threads, "needle", "."],
        );
        assert!(output.status.success());
        let lines = non_empty_lines(&output);
        assert_eq!(lines.len(), 50, "-j {threads}: {lines:?}");
        assert!(lines.iter().all(|line| line.ends_with(":4")));
    }

    let sorted = fastfind(
        dir.path(),
        &["-a", "-c", "-F", "--sort", "-j", "4", "needle", "."],
    );
    assert!(sorted.status.success());
    assert_eq!(non_empty_lines(&sorted).len(), 50);

    let invalid = fastfind(dir.path(), &["-j", "0", "needle", "."]);
    assert!(!invalid.status.success());
    assert!(
        stderr(&invalid).contains("invalid thread count"),
        "{}",
        stderr(&invalid)
    );
}

#[test]
fn follow_flag_controls_symlink_traversal() {
    let dir = TestDir::new();
    dir.write("payload.txt", "needle\n");
    dir.write("scan/keep.txt", "nothing\n");

    let link = dir.path().join("scan").join("link.txt");
    if !try_symlink_file(&dir.path().join("payload.txt"), &link) {
        // Windows may require Developer Mode or elevation for symlinks.
        return;
    }

    let default = fastfind(dir.path(), &["-a", "-F", "needle", "scan"]);
    assert!(default.status.success());
    assert!(!stdout(&default).contains("needle"), "{}", stdout(&default));

    let followed = fastfind(dir.path(), &["-a", "-F", "--follow", "needle", "scan"]);
    assert!(followed.status.success());
    assert!(
        stdout(&followed).contains("needle"),
        "{}",
        stdout(&followed)
    );
}

#[test]
fn large_files_scan_through_the_mmap_path() {
    let dir = TestDir::new();
    let mut contents = String::with_capacity(160 * 1024);
    while contents.len() < 128 * 1024 {
        contents.push_str("padding line padding line padding\n");
    }
    contents.push_str("needle at the end\n");
    assert!(contents.len() as u64 > 64 * 1024);
    dir.write("large.txt", &contents);

    let count = fastfind(dir.path(), &["-a", "-c", "-F", "needle", "."]);
    assert!(count.status.success());
    assert!(stdout(&count).contains("large.txt:1"), "{}", stdout(&count));

    let content = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(content.status.success());
    assert!(
        stdout(&content).contains("needle at the end"),
        "{}",
        stdout(&content)
    );

    let mut binary = vec![b'a'; 96 * 1024];
    binary[80 * 1024] = 0;
    binary.extend_from_slice(b"\nneedle\n");
    dir.write("large.bin", binary);

    let binary_output = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(binary_output.status.success());
    assert!(
        !stdout(&binary_output).contains("large.bin"),
        "{}",
        stdout(&binary_output)
    );
}

#[test]
fn max_tokens_stops_output_within_budget() {
    let dir = TestDir::new();
    let mut contents = String::new();
    for index in 0..50 {
        contents.push_str(&format!("needle line {index:02} with some padding\n"));
    }
    dir.write("many.txt", contents);

    let agent = fastfind(
        dir.path(),
        &["-a", "-F", "--max-tokens", "30", "needle", "."],
    );
    assert!(agent.status.success());
    let agent_out = stdout(&agent);
    let agent_lines = non_empty_lines(&agent);
    assert!(!agent_lines.is_empty(), "{agent_out}");
    assert!(agent_lines.len() < 50, "{agent_out}");
    assert!(
        agent_out.chars().count().div_ceil(4) <= 30,
        "agent output exceeded token budget: {agent_out}"
    );
    assert!(!agent_out.contains("matches found"), "{agent_out}");

    let json = fastfind(
        dir.path(),
        &["--json", "-F", "--max-tokens", "30", "needle", "."],
    );
    assert!(json.status.success());
    let records = json_lines(&json);
    assert!(!records.is_empty());
    assert!(records.len() < 50);
    assert!(
        stdout(&json).chars().count().div_ceil(4) <= 30,
        "JSON output exceeded token budget: {}",
        stdout(&json)
    );

    let human = fastfind(dir.path(), &["-F", "--max-tokens", "1000", "needle", "."]);
    assert!(human.status.success());
    assert!(
        !stdout(&human).contains("matches found"),
        "human summary should be suppressed with a token budget: {}",
        stdout(&human)
    );

    let zero = fastfind(
        dir.path(),
        &["-a", "-F", "--max-tokens", "0", "needle", "."],
    );
    assert!(zero.status.success());
    assert!(stdout(&zero).is_empty(), "{}", stdout(&zero));
}

#[test]
fn max_tokens_stops_parallel_workers_without_deadlock() {
    let dir = TestDir::new();
    for index in 0..200 {
        dir.write(&format!("f{index:03}.txt"), "needle\n".repeat(5));
    }

    let output = fastfind(
        dir.path(),
        &["-a", "-F", "--max-tokens", "8", "needle", "."],
    );
    assert!(output.status.success());
    let out = stdout(&output);
    let lines = non_empty_lines(&output);
    assert!(!lines.is_empty(), "{out}");
    assert!(lines.len() < 200, "{out}");
    assert!(
        out.chars().count().div_ceil(4) <= 8,
        "parallel output exceeded token budget: {out}"
    );
}

#[test]
fn agent_mode_truncates_long_lines_around_the_match() {
    let dir = TestDir::new();
    let long_line = format!("{}needle{}", "a".repeat(240), "b".repeat(240));
    dir.write("minified.js", format!("{long_line}\nshort needle line\n"));

    let output = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(output.status.success());
    let out = stdout(&output);

    let long_rendered = out
        .lines()
        .find(|line| line.contains("minified.js:1:"))
        .expect("long match line");
    let snippet = long_rendered
        .split_once("minified.js:1:")
        .expect("agent path prefix")
        .1;
    assert!(snippet.starts_with("..."), "{snippet}");
    assert!(snippet.ends_with("..."), "{snippet}");
    assert!(snippet.contains("needle"), "{snippet}");
    assert!(
        snippet.chars().count() <= 206,
        "truncated line is too long: {} chars",
        snippet.chars().count()
    );

    assert!(
        out.lines()
            .any(|line| line.contains("minified.js:2:short needle line")),
        "short lines should stay intact: {out}"
    );
}

#[test]
fn outline_lists_definitions_only() {
    let dir = TestDir::new();
    dir.write(
        "src/main.rs",
        "pub fn main() {\n    let value = 1;\n}\nstruct Config {\n}\n// fn not_a_definition() {}\n",
    );
    dir.write(
        "src/app.py",
        "class Widget:\n    def run(self):\n        pass\n",
    );
    dir.write(
        "src/api.ts",
        "export interface User {\n}\nexport const API = 1;\nfunction helper() {}\nthis mentions class Fake\n",
    );
    dir.write(
        "notes.txt",
        "the class Foo is mentioned here\nthe fn keyword is prose\n",
    );

    let output = fastfind(dir.path(), &["-a", "--outline", "--sort"]);
    assert!(output.status.success());
    let out = stdout(&output);

    assert!(out.contains("main.rs:1:pub fn main()"), "{out}");
    assert!(out.contains("main.rs:4:struct Config"), "{out}");
    assert!(out.contains("app.py:1:class Widget:"), "{out}");
    assert!(out.contains("app.py:2:def run(self):"), "{out}");
    assert!(out.contains("api.ts:1:export interface User"), "{out}");
    assert!(out.contains("api.ts:3:export const API = 1;"), "{out}");
    assert!(out.contains("api.ts:4:function helper() {}"), "{out}");

    assert!(!out.contains("let value = 1"), "{out}");
    assert!(!out.contains("not_a_definition"), "{out}");
    assert!(!out.contains("mentions class Fake"), "{out}");
    assert!(!out.contains("notes.txt"), "{out}");

    let inferred = fastfind(dir.path(), &["-a", "--outline", "--sort", "src"]);
    assert!(inferred.status.success());
    let inferred_out = stdout(&inferred);
    assert!(
        inferred_out.contains("main.rs:1:pub fn main()"),
        "{inferred_out}"
    );
    assert!(
        inferred_out.contains("app.py:1:class Widget:"),
        "{inferred_out}"
    );
    assert!(!inferred_out.contains("notes.txt"), "{inferred_out}");

    let anded = fastfind(
        dir.path(),
        &["-a", "--outline", "-F", "--sort", "class", "."],
    );
    assert!(anded.status.success());
    let anded_out = stdout(&anded);
    assert!(anded_out.contains("class Widget:"), "{anded_out}");
    assert!(!anded_out.contains("fn main"), "{anded_out}");
    assert!(!anded_out.contains("def run"), "{anded_out}");
}

#[test]
fn count_and_list_modes_scan_non_utf8_text() {
    let dir = TestDir::new();
    dir.write("invalid.txt", b"needle\n\xFF\nneedle\n".as_slice());

    let counted = fastfind(dir.path(), &["-a", "-c", "-F", "needle", "."]);
    assert!(counted.status.success());
    assert!(
        stdout(&counted).contains("invalid.txt:2"),
        "{}",
        stdout(&counted)
    );

    let listed = fastfind(dir.path(), &["-a", "-l", "-F", "needle", "."]);
    assert!(listed.status.success());
    assert!(
        stdout(&listed).contains("invalid.txt"),
        "{}",
        stdout(&listed)
    );

    let content = fastfind(dir.path(), &["-a", "-F", "needle", "."]);
    assert!(content.status.success());
    assert!(
        !stdout(&content).contains("invalid.txt"),
        "{}",
        stdout(&content)
    );
}
