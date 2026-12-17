export interface ReleaseItem {
	slug: string;
	version: string;
	date: string;
	title: string;
	description: string;
	highlights: string[];
	content: string;
}

export const releasesData: ReleaseItem[] = [
	{
		slug: 'v1-0-0',
		version: 'v1.0.0',
		date: '2026-12-16',
		title: 'fastfind v1.0.0 — 5-in-1 AI Coding Toolkit',
		description:
			'Adds tree-sitter AST structure mapping (map), batch multi-file reading (read), atomic JSON editing (edit), and compiler error condensing (err) alongside fastfind search.',
		highlights: [
			'fastfind map: tree-sitter outlines for Rust, Java, Python, TypeScript, and JavaScript',
			'fastfind read: zero-allocation memchr line-range reader',
			'fastfind edit: atomic JSON search-and-replace + tree-sitter syntax verification',
			'fastfind err: strips ANSI/progress noise and deduplicates compiler errors',
		],
		content: `## What's New in v1.0.0\n\n- **AST Structure Map (map)**: Parses Rust, Java, Python, TypeScript, and JavaScript with tree-sitter in parallel, stripping function bodies and keeping imports, classes, structs, traits, and signatures.\n- **Batch Line Reader (read)**: Reads multiple files and 1-indexed line slices in a single 10.23 ms invocation on the mixed benchmark corpus using memory-mapped reads and line-range output.\n- **Atomic Batch Edit (edit)**: Validates unique search matches across all files before writing, commits atomically via temp file + rename, and runs a tree-sitter syntax check.\n- **Error Condenser (err)**: Wraps cargo, mvn, gradle, or npm, strips ANSI noise, and outputs deduplicated actionable errors with 2 lines of context.\n- **Hybrid Release Profile**: Compiles fastfind at opt-level = 3 for maximum search speed while keeping tree-sitter grammar crates compact with opt-level = "z".\n`,
	},
	{
		slug: 'v0-1-0',
		version: 'v0.1.0',
		date: '2026-12-14',
		title: 'fastfind v0.1.0 — Multi-Core Search & Benchmarks',
		description:
			'Initial modular Rust CLI with parallel ignore traversal, memchr SIMD literal matching, automatic memmap2 above 64 KiB, and the original 100k-file Windows & macOS benchmarks.',
		highlights: [
			'Parallel .gitignore-aware traversal across all CPU cores',
			'Built-in --agent (-a) compact output, --max-tokens budget, and --outline',
			'Historical 100,000+ file Windows & macOS GitHub Actions benchmarks',
		],
		content: `## Highlights in v0.1.0\n\n- **Multi-Core Engine**: Parallel directory traversal via ignore::WalkBuilder, memchr SIMD literal matching, and automatic memmap2 above 64 KiB.\n- **Agent Mode (-a)**: Outputs compact filepath:line:trimmed_code lines capped at 100 results by default, with match-centered truncation for long/minified lines.\n- **Historical Benchmarks**: The original 100,000-file corpus measured 3,028 ms vs 45,237 ms findstr (14.9x faster) for a full count on Windows, and 11.82 ms in agent mode. These older runs used a different corpus and are kept for historical reference only; see BENCHMARKS.md for the current mixed-corpus methodology.\n`,
	},
];
