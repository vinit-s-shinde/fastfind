mod common;

use common::{fastfind, stderr, stdout, TestDir};

#[test]
fn err_filters_groups_and_preserves_exit_code() {
    let dir = TestDir::new();
    dir.write(
        "mock.cmd",
        concat!(
            "@echo off\r\n",
            "echo Downloading package.tar.gz\r\n",
            "echo [=====] progress\r\n",
            "echo warning: unused variable\r\n",
            "echo   --^> src/x.rs:1:1\r\n",
            "echo   ^|\r\n",
            "echo 1 ^| let x = 1;\r\n",
            "echo.\r\n",
            "echo \x1b[31merror[E0308]: mismatched types\x1b[0m\r\n",
            "echo   --^> src/main.rs:10:5\r\n",
            "echo context one\r\n",
            "echo context two\r\n",
            "echo context three\r\n",
            "echo error[E0308]: mismatched types\r\n",
            "echo   --^> src/main.rs:10:5\r\n",
            "exit /b 7\r\n"
        ),
    );
    dir.write(
        "mock.sh",
        concat!(
            "printf 'Downloading package.tar.gz\\n'\n",
            "printf '[=====] progress\\n'\n",
            "printf 'warning: unused variable\\n'\n",
            "printf '  --> src/x.rs:1:1\\n\\n'\n",
            "printf '\\033[31merror[E0308]: mismatched types\\033[0m\\n'\n",
            "printf '  --> src/main.rs:10:5\\n'\n",
            "printf 'context one\\ncontext two\\ncontext three\\n'\n",
            "printf 'error[E0308]: mismatched types\\n'\n",
            "printf '  --> src/main.rs:10:5\\n'\n",
            "exit 7\n"
        ),
    );
    let command = select_command("mock");

    let output = run_err(&dir, &[], &command);
    assert_eq!(output.status.code(), Some(7), "stderr: {}", stderr(&output));
    let out = stdout(&output);
    assert_eq!(
        out.matches("error[E0308]: mismatched types").count(),
        1,
        "{out}"
    );
    assert!(out.contains("src/main.rs:10:5"), "{out}");
    assert!(out.contains("context one"), "{out}");
    assert!(out.contains("context two"), "{out}");
    assert!(!out.contains("context three"), "{out}");
    assert!(!out.contains("Downloading"), "{out}");
    assert!(!out.contains("====="), "{out}");
    assert!(!out.contains("warning:"), "{out}");
    assert!(!out.contains("src/x.rs"), "{out}");
    assert!(!out.contains('\x1b'), "{out:?}");

    let with_warnings = run_err(&dir, &["--warnings"], &command);
    assert_eq!(with_warnings.status.code(), Some(7));
    let warning_out = stdout(&with_warnings);
    assert!(
        warning_out.contains("warning: unused variable"),
        "{warning_out}"
    );
    assert!(warning_out.contains("src/x.rs:1:1"), "{warning_out}");

    let plain_command = shell_command(&["echo plain output"]);
    let plain = run_err(&dir, &[], &plain_command);
    assert!(plain.status.success(), "{}", stderr(&plain));
    assert!(
        stdout(&plain).contains("plain output"),
        "{}",
        stdout(&plain)
    );
}

fn select_command(stem: &str) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd".into(), "/C".into(), format!("{stem}.cmd")]
    } else {
        vec!["sh".into(), format!("{stem}.sh")]
    }
}

fn shell_command(script: &[&str]) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd".into(), "/C".into(), script.join(" & ")]
    } else {
        vec!["sh".into(), "-c".into(), script.join("; ")]
    }
}

fn write_script(dir: &TestDir, stem: &str, unix_body: &str, windows_body: &str) -> Vec<String> {
    if cfg!(windows) {
        dir.write(&format!("{stem}.cmd"), windows_body);
    } else {
        dir.write(&format!("{stem}.sh"), unix_body);
    }
    select_command(stem)
}

fn run_err(dir: &TestDir, options: &[&str], command: &[String]) -> std::process::Output {
    let mut args = vec!["err"];
    args.extend_from_slice(options);
    args.push("--");
    args.extend(command.iter().map(String::as_str));
    fastfind(dir.path(), &args)
}

#[test]
fn err_reports_spawn_failure_and_handles_quiet_outcomes() {
    let dir = TestDir::new();

    let missing = fastfind(dir.path(), &["err", "--", "fastfind-no-such-command-xyz"]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(stdout(&missing).is_empty(), "{}", stdout(&missing));
    let missing_err = stderr(&missing);
    assert!(missing_err.contains("failed to run"), "{missing_err}");
    assert!(
        missing_err.contains("fastfind-no-such-command-xyz"),
        "{missing_err}"
    );

    let noise_command = write_script(
        &dir,
        "noise",
        concat!(
            "printf 'Downloading package.tar.gz\\n'\n",
            "printf '[=====] progress\\n'\n",
            "printf 'Compiling demo v0.1.0\\n'\n",
            "printf 'Finished dev profile in 1.23s\\n'\n",
            "printf '\\n'\n",
            "exit 0\n"
        ),
        concat!(
            "@echo off\r\n",
            "echo Downloading package.tar.gz\r\n",
            "echo [=====] progress\r\n",
            "echo Compiling demo v0.1.0\r\n",
            "echo Finished dev profile in 1.23s\r\n",
            "echo.\r\n",
            "exit /b 0\r\n"
        ),
    );
    let noise = run_err(&dir, &[], &noise_command);
    assert!(noise.status.success(), "stderr: {}", stderr(&noise));
    assert!(
        stdout(&noise).is_empty(),
        "noise-only output leaked: {}",
        stdout(&noise)
    );

    let silent_command = write_script(&dir, "silent", "exit 5\n", "@echo off\r\nexit /b 5\r\n");
    let silent = run_err(&dir, &[], &silent_command);
    assert_eq!(silent.status.code(), Some(5));
    assert!(stdout(&silent).is_empty(), "{}", stdout(&silent));
    assert!(stderr(&silent).is_empty(), "{}", stderr(&silent));
}

#[test]
fn err_merges_and_splits_context_groups() {
    let dir = TestDir::new();

    let merged_command = write_script(
        &dir,
        "merged",
        concat!(
            "printf 'error A\\n'\n",
            "printf 'line two\\n'\n",
            "printf 'line three\\n'\n",
            "printf 'error B\\n'\n",
            "printf 'line five\\n'\n"
        ),
        concat!(
            "@echo off\r\n",
            "echo error A\r\n",
            "echo line two\r\n",
            "echo line three\r\n",
            "echo error B\r\n",
            "echo line five\r\n"
        ),
    );
    let merged = run_err(&dir, &[], &merged_command);
    assert!(merged.status.success(), "{}", stderr(&merged));
    assert_eq!(
        stdout(&merged),
        "error A\nline two\nline three\nerror B\nline five\n"
    );

    let disjoint_command = write_script(
        &dir,
        "disjoint",
        concat!(
            "printf 'error A\\n'\n",
            "printf 'line one\\n'\n",
            "printf 'line two\\n'\n",
            "printf 'line three\\n'\n",
            "printf 'line four\\n'\n",
            "printf 'line five\\n'\n",
            "printf 'error B\\n'\n",
            "printf 'last line\\n'\n"
        ),
        concat!(
            "@echo off\r\n",
            "echo error A\r\n",
            "echo line one\r\n",
            "echo line two\r\n",
            "echo line three\r\n",
            "echo line four\r\n",
            "echo line five\r\n",
            "echo error B\r\n",
            "echo last line\r\n"
        ),
    );
    let disjoint = run_err(&dir, &[], &disjoint_command);
    assert!(disjoint.status.success(), "{}", stderr(&disjoint));
    assert_eq!(
        stdout(&disjoint),
        "error A\nline one\nline two\n\nline four\nline five\nerror B\nlast line\n"
    );
}

#[test]
fn err_combines_stdout_stderr_and_preserves_plain_failure_code() {
    let dir = TestDir::new();
    let command = write_script(
        &dir,
        "both",
        concat!(
            "printf 'stdout plain\\n'\n",
            "printf 'stderr plain\\n' >&2\n",
            "exit 3\n"
        ),
        concat!(
            "@echo off\r\n",
            "echo stdout plain\r\n",
            "echo stderr plain 1>&2\r\n",
            "exit /b 3\r\n"
        ),
    );

    let output = run_err(&dir, &[], &command);
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("stdout plain"), "{out}");
    assert!(out.contains("stderr plain"), "{out}");
    assert_eq!(
        out.lines().filter(|line| !line.is_empty()).count(),
        2,
        "{out}"
    );
}

#[test]
fn err_keeps_ansi_ts_and_file_line_anchors() {
    let dir = TestDir::new();
    let command = write_script(
        &dir,
        "anchors",
        concat!(
            "printf 'Downloading dependencies\\n'\n",
            "printf '\\033[31merror[E0308]: mismatched types\\033[0m\\n'\n",
            "printf '  --> src/main.rs:10:5\\n'\n",
            "printf 'src/app.ts(3,1): error TS2307: Cannot find module\\n'\n",
            "printf 'src/main.rs:12:5: expected expression\\n'\n",
            "printf 'warning: hidden warning\\n'\n",
            "printf 'plain context\\n'\n"
        ),
        concat!(
            "@echo off\r\n",
            "echo Downloading dependencies\r\n",
            "echo \x1b[31merror[E0308]: mismatched types\x1b[0m\r\n",
            "echo   --^> src/main.rs:10:5\r\n",
            "echo src/app.ts(3,1): error TS2307: Cannot find module\r\n",
            "echo src/main.rs:12:5: expected expression\r\n",
            "echo warning: hidden warning\r\n",
            "echo plain context\r\n"
        ),
    );

    let output = run_err(&dir, &[], &command);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("error[E0308]: mismatched types"), "{out}");
    assert!(out.contains("src/main.rs:10:5"), "{out}");
    assert!(
        out.contains("src/app.ts(3,1): error TS2307: Cannot find module"),
        "{out}"
    );
    assert!(
        out.contains("src/main.rs:12:5: expected expression"),
        "{out}"
    );
    assert!(out.contains("plain context"), "{out}");
    assert!(!out.contains("Downloading"), "{out}");
    assert!(!out.contains("hidden warning"), "{out}");
    assert!(!out.contains('\x1b'), "{out:?}");

    let with_warnings = run_err(&dir, &["--warnings"], &command);
    assert!(with_warnings.status.success(), "{}", stderr(&with_warnings));
    let warning_out = stdout(&with_warnings);
    assert!(
        warning_out.contains("warning: hidden warning"),
        "{warning_out}"
    );
}
