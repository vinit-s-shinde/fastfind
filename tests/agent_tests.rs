mod common;

use common::{fastfind, json_lines, non_empty_lines, stdout, TestDir};
use std::collections::HashSet;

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
