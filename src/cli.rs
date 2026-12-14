use clap::Parser;
use std::path::PathBuf;

/// High-performance, multi-core CLI code and file searcher.
#[derive(Parser, Debug)]
#[command(name = "fastfind", version, about)]
pub struct Cli {
    /// Regex or text pattern to search for
    pub pattern: String,

    /// Directory to search
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Optional file extension filter (case-insensitive, e.g., java, rs, py)
    #[arg(short = 'e', long = "ext")]
    pub ext: Option<String>,

    /// Only search files matching a built-in language type (repeatable)
    #[arg(short = 't', long = "type", value_name = "TYPE")]
    pub types: Vec<String>,

    /// Search by file name/path instead of file contents
    #[arg(
        short = 'f',
        long = "files",
        conflicts_with_all = ["files_with_matches", "count"]
    )]
    pub files: bool,

    /// Only print paths of files that contain matches
    #[arg(short = 'l', long = "files-with-matches", conflicts_with = "count")]
    pub files_with_matches: bool,

    /// Print the number of matching lines per file
    #[arg(short = 'c', long = "count")]
    pub count: bool,

    /// Output ultra-compact lines (filepath:line:trimmed_code) for AI agents
    #[arg(short = 'a', long = "agent")]
    pub agent: bool,

    /// Maximum number of results to return (defaults to 100 in --agent mode)
    #[arg(short = 'm', long = "max-results")]
    pub max_results: Option<usize>,

    /// Treat the pattern as a literal string instead of a regex
    #[arg(short = 'F', long = "fixed-strings")]
    pub fixed_strings: bool,

    /// Search case-insensitively (overrides smart-case)
    #[arg(short = 'i', long = "ignore-case", conflicts_with = "case_sensitive")]
    pub ignore_case: bool,

    /// Search case-sensitively (disables smart-case)
    #[arg(short = 's', long = "case-sensitive")]
    pub case_sensitive: bool,

    /// Show N lines before and after each match
    #[arg(short = 'C', long = "context", value_name = "N", default_value_t = 0)]
    pub context: usize,

    /// Emit newline-delimited JSON records for tooling
    #[arg(long = "json")]
    pub json: bool,

    /// Skip files larger than SIZE (e.g. 500K, 1M, 2G)
    #[arg(
        long = "max-filesize",
        alias = "max-file-size",
        value_name = "SIZE",
        value_parser = parse_size
    )]
    pub max_filesize: Option<u64>,

    /// Include/exclude glob; prefix with ! to exclude (repeatable)
    #[arg(short = 'g', long = "glob", value_name = "GLOB")]
    pub globs: Vec<String>,

    /// Search hidden files and directories
    #[arg(long = "hidden")]
    pub hidden: bool,

    /// Do not respect .ignore or .gitignore files
    #[arg(long = "no-ignore")]
    pub no_ignore: bool,

    /// Sort results by path and line (single-threaded, deterministic)
    #[arg(long = "sort")]
    pub sort: bool,
}

/// Parse a human-readable size such as `500K`, `1M`, or `2G` into bytes.
pub fn parse_size(raw: &str) -> Result<u64, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err("size must not be empty".to_string());
    }

    let digits_end = value
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(value.len());
    if digits_end == 0 {
        return Err(format!(
            "invalid size '{raw}': expected a number followed by an optional B, K, M, or G suffix"
        ));
    }

    let number: u64 = value[..digits_end]
        .parse()
        .map_err(|_| format!("invalid size '{raw}': number is too large"))?;

    let suffix = value[digits_end..].trim().to_ascii_lowercase();
    let multiplier = match suffix.as_str() {
        "" | "b" => 1,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        _ => {
            return Err(format!(
                "invalid size '{raw}': unknown suffix '{suffix}' (use B, K, M, or G)"
            ))
        }
    };

    number
        .checked_mul(multiplier)
        .ok_or_else(|| format!("invalid size '{raw}': value is too large"))
}

/// Canonical names accepted by `--type`.
pub const SUPPORTED_TYPES: &[&str] = &[
    "rust",
    "java",
    "python",
    "typescript",
    "javascript",
    "go",
    "c",
    "cpp",
    "csharp",
    "ruby",
    "php",
    "kotlin",
    "swift",
    "shell",
    "html",
    "css",
    "json",
    "yaml",
    "toml",
    "markdown",
    "sql",
    "xml",
];

/// Resolve a built-in language type (or alias) to its file extensions.
pub fn type_extensions(name: &str) -> Option<&'static [&'static str]> {
    match name.to_ascii_lowercase().as_str() {
        "rust" | "rs" => Some(&["rs"]),
        "java" => Some(&["java"]),
        "python" | "py" => Some(&["py", "pyi"]),
        "typescript" | "ts" => Some(&["ts", "tsx", "mts", "cts"]),
        "javascript" | "js" => Some(&["js", "jsx", "mjs", "cjs"]),
        "go" => Some(&["go"]),
        "c" => Some(&["c", "h"]),
        "cpp" | "c++" | "cxx" => Some(&["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"]),
        "csharp" | "cs" | "c#" => Some(&["cs"]),
        "ruby" | "rb" => Some(&["rb", "rake"]),
        "php" => Some(&["php"]),
        "kotlin" | "kt" => Some(&["kt", "kts"]),
        "swift" => Some(&["swift"]),
        "shell" | "sh" | "bash" => Some(&["sh", "bash", "zsh", "fish"]),
        "html" => Some(&["html", "htm"]),
        "css" => Some(&["css"]),
        "json" => Some(&["json"]),
        "yaml" | "yml" => Some(&["yaml", "yml"]),
        "toml" => Some(&["toml"]),
        "markdown" | "md" => Some(&["md", "markdown"]),
        "sql" => Some(&["sql"]),
        "xml" => Some(&["xml"]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parse_size_accepts_bytes_and_suffixes() {
        assert_eq!(parse_size("0").unwrap(), 0);
        assert_eq!(parse_size("512").unwrap(), 512);
        assert_eq!(parse_size("512B").unwrap(), 512);
        assert_eq!(parse_size("1k").unwrap(), 1024);
        assert_eq!(parse_size("1 KiB").unwrap(), 1024);
        assert_eq!(parse_size("2MB").unwrap(), 2 * 1024 * 1024);
        assert_eq!(parse_size("3g").unwrap(), 3 * 1024 * 1024 * 1024);
    }

    #[test]
    fn parse_size_rejects_bad_values() {
        assert!(parse_size("").is_err());
        assert!(parse_size("M").is_err());
        assert!(parse_size("-1M").is_err());
        assert!(parse_size("1.5M").is_err());
        assert!(parse_size("12T").is_err());
        assert!(parse_size("999999999999999999999G").is_err());
    }

    #[test]
    fn type_presets_cover_common_languages() {
        assert_eq!(type_extensions("rust"), Some(&["rs"][..]));
        assert_eq!(type_extensions("java"), Some(&["java"][..]));
        assert_eq!(type_extensions("py"), Some(&["py", "pyi"][..]));
        assert_eq!(
            type_extensions("ts"),
            Some(&["ts", "tsx", "mts", "cts"][..])
        );
        assert_eq!(
            type_extensions("js"),
            Some(&["js", "jsx", "mjs", "cjs"][..])
        );
        assert_eq!(type_extensions("RUST"), Some(&["rs"][..]));
        assert!(type_extensions("cobol").is_none());
    }

    #[test]
    fn output_modes_are_mutually_exclusive() {
        assert!(Cli::try_parse_from(["fastfind", "-l", "-c", "needle", "."]).is_err());
        assert!(Cli::try_parse_from(["fastfind", "-c", "-f", "needle", "."]).is_err());
        assert!(Cli::try_parse_from(["fastfind", "-l", "-f", "needle", "."]).is_err());
    }

    #[test]
    fn new_flags_parse() {
        let cli = Cli::try_parse_from([
            "fastfind",
            "-a",
            "-l",
            "--hidden",
            "--no-ignore",
            "-t",
            "rust",
            "-t",
            "py",
            "needle",
            ".",
        ])
        .expect("valid arguments");
        assert!(cli.agent);
        assert!(cli.files_with_matches);
        assert!(cli.hidden);
        assert!(cli.no_ignore);
        assert_eq!(cli.types, vec!["rust", "py"]);
    }
}
