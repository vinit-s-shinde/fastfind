//! Shared tree-sitter language registry and syntax helpers.

use std::path::Path;
use tree_sitter::{Language, Node, Parser, Tree};

/// Languages supported by the tree-sitter based `map` and `edit` checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageId {
    Rust,
    Java,
    Python,
    TypeScript,
    Tsx,
    JavaScript,
}

impl LanguageId {
    /// Resolve a supported language from a file path's extension.
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "rs" => Some(Self::Rust),
            "java" => Some(Self::Java),
            "py" | "pyi" => Some(Self::Python),
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            "js" | "jsx" | "mjs" | "cjs" => Some(Self::JavaScript),
            _ => None,
        }
    }

    /// Human-readable language name used in map output.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Java => "java",
            Self::Python => "python",
            Self::TypeScript => "typescript",
            Self::Tsx => "tsx",
            Self::JavaScript => "javascript",
        }
    }

    pub fn ts_language(self) -> Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Java => tree_sitter_java::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
        }
    }

    /// Parse UTF-8 source reusing a caller-owned tree-sitter parser.
    pub fn parse_with_parser(self, parser: &mut Parser, source: &str) -> Option<Tree> {
        parser.set_language(&self.ts_language()).ok()?;
        parser.parse(source, None)
    }

    /// Parse UTF-8 source into a tree-sitter syntax tree.
    pub fn parse(self, source: &str) -> Option<Tree> {
        let mut parser = Parser::new();
        self.parse_with_parser(&mut parser, source)
    }

    /// Line numbers (1-based) containing `ERROR` nodes in the parsed source.
    pub fn error_lines(self, source: &str) -> Vec<usize> {
        let Some(tree) = self.parse(source) else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        collect_error_lines(tree.root_node(), &mut lines);
        lines.sort_unstable();
        lines.dedup();
        lines
    }
}

fn collect_error_lines(node: Node<'_>, lines: &mut Vec<usize>) {
    if node.is_error() {
        lines.push(node.start_position().row + 1);
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_error_lines(child, lines);
    }
}

/// Collapse runs of whitespace in a declaration header into one line.
pub fn normalize_signature(raw: &str) -> String {
    let mut signature = collapse_whitespace(raw);
    // Strip a trailing body opener / terminator / Python colon that belongs to
    // the block, not the signature.
    while let Some(stripped) = signature.strip_suffix(['{', ';', ':']) {
        let trimmed = stripped.trim_end();
        if trimmed.len() == signature.len() {
            break;
        }
        signature = trimmed.to_string();
    }
    signature
}

/// Collapse whitespace in an import statement while keeping its terminator.
pub fn normalize_import_signature(raw: &str) -> String {
    collapse_whitespace(raw)
}

fn collapse_whitespace(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn maps_extensions_to_languages() {
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("a.rs")),
            Some(LanguageId::Rust)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("A.JAVA")),
            Some(LanguageId::Java)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("x.py")),
            Some(LanguageId::Python)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("x.pyi")),
            Some(LanguageId::Python)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("x.ts")),
            Some(LanguageId::TypeScript)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("x.tsx")),
            Some(LanguageId::Tsx)
        );
        assert_eq!(
            LanguageId::from_path(&PathBuf::from("x.jsx")),
            Some(LanguageId::JavaScript)
        );
        assert_eq!(LanguageId::from_path(&PathBuf::from("x.toml")), None);
        assert_eq!(LanguageId::from_path(&PathBuf::from("README")), None);
    }

    #[test]
    fn all_grammars_parse_without_errors() {
        let samples = [
            (LanguageId::Rust, "fn main() {}\n"),
            (LanguageId::Java, "class A { void run() {} }\n"),
            (LanguageId::Python, "def run():\n    pass\n"),
            (
                LanguageId::TypeScript,
                "function run(x: number): number { return x; }\n",
            ),
            (LanguageId::Tsx, "const App = () => <div />;\n"),
            (LanguageId::JavaScript, "function run(x) { return x; }\n"),
        ];
        for (language, source) in samples {
            let tree = language.parse(source).expect("grammar loads");
            assert!(
                !tree.root_node().has_error(),
                "{language:?} sample should parse cleanly"
            );
            assert!(language.error_lines(source).is_empty());
        }
    }

    #[test]
    fn reports_error_lines() {
        let lines = LanguageId::Rust.error_lines("fn main() {\n    let x = ;\n}\n");
        assert!(!lines.is_empty(), "expected an ERROR node");
        assert!(lines.contains(&2), "{lines:?}");
    }

    #[test]
    fn signatures_collapse_whitespace_and_strip_terminators() {
        assert_eq!(normalize_signature("pub fn  main( ) {"), "pub fn main( )");
        assert_eq!(normalize_signature("def run(self):\n    "), "def run(self)");
        assert_eq!(normalize_signature("impl Foo for Bar "), "impl Foo for Bar");
        assert_eq!(normalize_signature("void run();"), "void run()");
    }
}
