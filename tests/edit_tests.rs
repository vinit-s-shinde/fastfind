mod common;

use common::{fastfind, fastfind_with_stdin, stderr, stdout, TestDir};
use std::fs;

#[test]
fn edit_applies_validated_atomic_patch_and_prints_diff() {
    let dir = TestDir::new();
    dir.write("src/main.rs", "fn main() {\n    old_call();\n}\n");
    dir.write("ws.rs", "fn   alpha() {\n    let x = 1;\n}\n");
    let edits = serde_json::json!([
        {"file": "src/main.rs", "search": "old_call()", "replace": "new_call()"},
        {"file": "ws.rs", "search": "fn alpha() {\n  let x = 1;\n}", "replace": "fn alpha() {}"}
    ]);
    dir.write("patch.json", serde_json::to_string(&edits).unwrap());

    let output = fastfind(dir.path(), &["edit", "--patch-file", "patch.json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let diff = stdout(&output);
    assert!(diff.contains("--- src/main.rs"), "{diff}");
    assert!(diff.contains("+++ src/main.rs"), "{diff}");
    assert!(diff.contains("@@"), "{diff}");
    assert!(diff.contains("-    old_call();"), "{diff}");
    assert!(diff.contains("+    new_call();"), "{diff}");
    assert!(diff.contains("ws.rs"), "{diff}");

    assert_eq!(
        fs::read_to_string(dir.path().join("src/main.rs")).unwrap(),
        "fn main() {\n    new_call();\n}\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("ws.rs")).unwrap(),
        "fn alpha() {}\n"
    );
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("fastfind-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "temp files left behind: {leftovers:?}"
    );
}

#[test]
fn edit_aborts_all_writes_on_conflicts_and_reports_lines() {
    let dir = TestDir::new();
    dir.write("good.rs", "fn good() {\n    let unique = 1;\n}\n");
    dir.write("dup.rs", "let x = 1;\nlet y = 2;\nlet x = 3;\n");
    let edits = serde_json::json!([
        {"file": "good.rs", "search": "unique = 1", "replace": "changed = 2"},
        {"file": "dup.rs", "search": "let x", "replace": "let z"},
        {"file": "dup.rs", "search": "does not exist", "replace": "nope"}
    ]);
    dir.write("bad.json", serde_json::to_string(&edits).unwrap());

    let output = fastfind(dir.path(), &["edit", "--patch-file", "bad.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).is_empty(), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("aborted"), "{err}");
    assert!(err.contains("no files were modified"), "{err}");
    assert!(err.contains("line(s) 1, 3"), "{err}");
    assert!(err.contains("0 matches"), "{err}");
    assert_eq!(
        fs::read_to_string(dir.path().join("good.rs")).unwrap(),
        "fn good() {\n    let unique = 1;\n}\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("dup.rs")).unwrap(),
        "let x = 1;\nlet y = 2;\nlet x = 3;\n"
    );
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("fastfind-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "temp files left behind: {leftovers:?}"
    );
}

#[test]
fn edit_warns_on_introduced_syntax_errors_and_reads_stdin() {
    let dir = TestDir::new();
    dir.write("broken.rs", "fn main() {\n    let x = 1;\n}\n");
    let patch = serde_json::to_string(&serde_json::json!([
        {"file": "broken.rs", "search": "let x = 1;", "replace": "let x = ;"}
    ]))
    .unwrap();

    let output = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], &patch);
    assert!(output.status.success(), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("warning"), "{err}");
    assert!(err.to_lowercase().contains("syntax"), "{err}");
    assert!(
        stdout(&output).contains("+    let x = ;"),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("broken.rs")).unwrap(),
        "fn main() {\n    let x = ;\n}\n"
    );

    let invalid = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], "not json");
    assert_eq!(invalid.status.code(), Some(2));
    assert!(stderr(&invalid).contains("invalid edit JSON"));
}

#[test]
fn edit_applies_sequential_edits_across_path_spellings() {
    let dir = TestDir::new();
    dir.write("nested/seq.txt", "alpha\nbeta\n");
    let edits = serde_json::json!([
        {"file": "nested/seq.txt", "search": "alpha", "replace": "beta"},
        {"file": "./nested/../nested/seq.txt", "search": "beta\nbeta", "replace": "gamma"}
    ]);
    dir.write("patch.json", serde_json::to_string(&edits).unwrap());

    let output = fastfind(dir.path(), &["edit", "--patch-file", "patch.json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let diff = stdout(&output);
    assert_eq!(diff.matches("--- ").count(), 1, "{diff}");
    assert!(diff.contains("--- nested/seq.txt"), "{diff}");
    assert!(diff.contains("@@ -1,2 +1,1 @@"), "{diff}");
    assert!(diff.contains("-alpha\n-beta\n+gamma"), "{diff}");
    assert_eq!(
        fs::read_to_string(dir.path().join("nested/seq.txt")).unwrap(),
        "gamma\n"
    );
}

#[test]
fn edit_reports_ambiguous_whitespace_fallback_and_missing_files() {
    let dir = TestDir::new();
    dir.write(
        "ambig.rs",
        "fn a() {\n   value();\n}\n\nfn a() {\n\tvalue();\n}\n",
    );
    let ambiguous = serde_json::json!([
        {"file": "ambig.rs", "search": "fn a() {\n  value();\n}", "replace": "fn a() {}"}
    ]);
    dir.write("ambig.json", serde_json::to_string(&ambiguous).unwrap());

    let output = fastfind(dir.path(), &["edit", "--patch-file", "ambig.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).is_empty(), "{}", stdout(&output));
    let err = stderr(&output);
    assert!(err.contains("whitespace-normalized"), "{err}");
    assert!(err.contains("matched 2 times"), "{err}");
    assert!(err.contains("line(s) 1, 5"), "{err}");
    assert_eq!(
        fs::read_to_string(dir.path().join("ambig.rs")).unwrap(),
        "fn a() {\n   value();\n}\n\nfn a() {\n\tvalue();\n}\n"
    );

    dir.write("spaced.rs", "fn   spaced() {\n\tlet value = 1;\n}\n");
    let fallback = serde_json::json!([
        {"file": "spaced.rs", "search": "fn spaced() {\n  let value = 1;\n}", "replace": "fn spaced() {}"}
    ]);
    dir.write("fallback.json", serde_json::to_string(&fallback).unwrap());
    let applied = fastfind(dir.path(), &["edit", "--patch-file", "fallback.json"]);
    assert!(applied.status.success(), "{}", stderr(&applied));
    let diff = stdout(&applied);
    assert!(diff.contains("-fn   spaced() {"), "{diff}");
    assert!(diff.contains("-\tlet value = 1;"), "{diff}");
    assert!(diff.contains("+fn spaced() {}"), "{diff}");
    assert_eq!(
        fs::read_to_string(dir.path().join("spaced.rs")).unwrap(),
        "fn spaced() {}\n"
    );

    dir.write("safe.rs", "fn safe() {\n    let keep = 1;\n}\n");
    let missing = serde_json::json!([
        {"file": "missing-a.rs", "search": "x", "replace": "y"},
        {"file": "safe.rs", "search": "keep = 1", "replace": "keep = 2"},
        {"file": "missing-b.rs", "search": "x", "replace": "y"}
    ]);
    dir.write("missing.json", serde_json::to_string(&missing).unwrap());
    let aborted = fastfind(dir.path(), &["edit", "--patch-file", "missing.json"]);
    assert_eq!(aborted.status.code(), Some(2));
    assert!(stdout(&aborted).is_empty(), "{}", stdout(&aborted));
    let missing_err = stderr(&aborted);
    assert!(missing_err.contains("edit #1"), "{missing_err}");
    assert!(missing_err.contains("missing-a.rs"), "{missing_err}");
    assert!(missing_err.contains("edit #3"), "{missing_err}");
    assert!(missing_err.contains("missing-b.rs"), "{missing_err}");
    assert_eq!(
        fs::read_to_string(dir.path().join("safe.rs")).unwrap(),
        "fn safe() {\n    let keep = 1;\n}\n"
    );
}

#[test]
fn edit_handles_empty_noop_and_preexisting_syntax_errors() {
    let dir = TestDir::new();
    dir.write("noop.txt", "same\n");
    dir.write(
        "preexisting.rs",
        "fn main() {\n    let x = ;\n    let keep = 1;\n}\n",
    );

    let empty = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], "[]");
    assert!(empty.status.success(), "{}", stderr(&empty));
    assert!(stdout(&empty).is_empty(), "{}", stdout(&empty));
    assert!(stderr(&empty).is_empty(), "{}", stderr(&empty));

    let noop_patch = serde_json::to_string(&serde_json::json!([
        {"file": "noop.txt", "search": "same", "replace": "same"}
    ]))
    .unwrap();
    let noop = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], &noop_patch);
    assert!(noop.status.success(), "{}", stderr(&noop));
    assert!(stdout(&noop).is_empty(), "{}", stdout(&noop));
    assert!(stderr(&noop).is_empty(), "{}", stderr(&noop));
    assert_eq!(
        fs::read_to_string(dir.path().join("noop.txt")).unwrap(),
        "same\n"
    );

    let preexisting_patch = serde_json::to_string(&serde_json::json!([
        {"file": "preexisting.rs", "search": "let keep = 1;", "replace": "let keep = 2;"}
    ]))
    .unwrap();
    let preexisting = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], &preexisting_patch);
    assert!(preexisting.status.success(), "{}", stderr(&preexisting));
    assert!(
        !stderr(&preexisting).contains("warning"),
        "pre-existing syntax errors should not warn: {}",
        stderr(&preexisting)
    );
    assert!(
        stdout(&preexisting).contains("+    let keep = 2;"),
        "{}",
        stdout(&preexisting)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("preexisting.rs")).unwrap(),
        "fn main() {\n    let x = ;\n    let keep = 2;\n}\n"
    );

    dir.write("notes.txt", "plain text\n");
    let plain_patch = serde_json::to_string(&serde_json::json!([
        {"file": "notes.txt", "search": "plain text", "replace": "let broken = ;"}
    ]))
    .unwrap();
    let plain = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], &plain_patch);
    assert!(plain.status.success(), "{}", stderr(&plain));
    assert!(stderr(&plain).is_empty(), "{}", stderr(&plain));
    assert_eq!(
        fs::read_to_string(dir.path().join("notes.txt")).unwrap(),
        "let broken = ;\n"
    );
}

#[test]
fn edit_rejects_malformed_schema_and_non_utf8_files_without_partial_writes() {
    let dir = TestDir::new();
    let invalid_payloads = [
        ("{}", "must be an array"),
        ("[1]", "edit #1: expected an object"),
        (
            r#"[{"file":"a.txt","search":"x"}]"#,
            "missing required field 'replace'",
        ),
        (
            r#"[{"file":1,"search":"x","replace":"y"}]"#,
            "'file' must be a string",
        ),
        (
            r#"[{"file":"a.txt","search":"","replace":"y"}]"#,
            "'search' must not be empty",
        ),
    ];
    for (payload, expected) in invalid_payloads {
        let output = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], payload);
        assert_eq!(output.status.code(), Some(2), "payload: {payload}");
        assert!(stdout(&output).is_empty(), "payload: {payload}");
        assert!(
            stderr(&output).contains(expected),
            "payload {payload}: {}",
            stderr(&output)
        );
    }

    let missing_patch = fastfind(dir.path(), &["edit", "--patch-file", "absent.json"]);
    assert_eq!(missing_patch.status.code(), Some(2));
    assert!(
        stderr(&missing_patch).contains("failed to read edit patch file"),
        "{}",
        stderr(&missing_patch)
    );
    let no_source = fastfind(dir.path(), &["edit"]);
    assert_eq!(no_source.status.code(), Some(2));

    dir.write("good.txt", "keep this\n");
    dir.write("bad.bin", b"valid text\n\xFF\xFE\n".as_slice());
    let mixed_patch = serde_json::to_string(&serde_json::json!([
        {"file": "good.txt", "search": "keep this", "replace": "changed"},
        {"file": "bad.bin", "search": "valid text", "replace": "changed"}
    ]))
    .unwrap();
    let mixed = fastfind_with_stdin(dir.path(), &["edit", "--stdin"], &mixed_patch);
    assert_eq!(mixed.status.code(), Some(2));
    assert!(stdout(&mixed).is_empty(), "{}", stdout(&mixed));
    let mixed_err = stderr(&mixed);
    assert!(mixed_err.contains("aborted"), "{mixed_err}");
    assert!(mixed_err.contains("bad.bin"), "{mixed_err}");
    assert_eq!(
        fs::read_to_string(dir.path().join("good.txt")).unwrap(),
        "keep this\n"
    );
    assert_eq!(
        fs::read(dir.path().join("bad.bin")).unwrap(),
        b"valid text\n\xFF\xFE\n"
    );
}
