import raw from './benchmarks.json';

export interface BenchmarkRow {
	id: string;
	tool: string;
	mode: string;
	command?: string[] | string;
	family?: string;
	baseline?: boolean;
	compareTo?: string;
	note?: string;
	ok?: boolean;
	medianMs?: number | null;
	minMs?: number | null;
	maxMs?: number | null;
	runsMs?: number[];
	peakMemoryMb?: number | null;
	exitCode?: number | null;
	errors?: string[];
	relative?: string;
}

export interface CorpusLanguage {
	files: number;
	lines: number;
	bytes: number;
}

export interface CorpusSummary {
	name: string;
	generatedAt?: string;
	sourceFiles: number;
	sourceLines: number;
	sourceBytes: number;
	configFiles: number;
	ignoredFiles: number;
	ignoredBytes: number;
	largeFiles: number;
	largeBytes: number;
	binaryFiles: number;
	binaryBytes: number;
	totalFiles: number;
	totalBytes: number;
	maxDepth: number;
	lineRange: string;
	largeFileSize: string;
	languages: Record<string, CorpusLanguage>;
	quick?: boolean;
}

export interface EnvironmentInfo {
	os?: string;
	runner?: string;
	platform?: string;
	machine?: string;
	cpu?: string;
	cpuCount?: number;
	rustc?: string;
	fastfind?: string;
	python?: string;
	generatedAt?: string;
	runUrl?: string | null;
	commit?: string | null;
}

export interface MeasuredEnvironment {
	status: 'measured';
	os: string;
	label: string;
	runner: string;
	environment: EnvironmentInfo;
	corpus?: CorpusSummary;
	startup: BenchmarkRow[];
	search: BenchmarkRow[];
	map: BenchmarkRow[];
	read: BenchmarkRow[];
	runs?: number;
	startupRuns?: number;
	generatedAt?: string;
}

export interface PendingEnvironment {
	status: 'pending';
	os: string;
	label: string;
	runner: string;
}

export interface LegacyRow {
	tool: string;
	mode: string;
	time: string;
	comparison: string;
}

export interface LegacyEnvironment {
	os: string;
	label: string;
	rows: LegacyRow[];
}

export interface LegacyBenchmark {
	label: string;
	workflow: string;
	runUrl?: string;
	corpus: string;
	environments: LegacyEnvironment[];
}

export interface BenchmarksData {
	schemaVersion: number;
	generatedAt: string;
	corpus: CorpusSummary;
	environments: Array<MeasuredEnvironment | PendingEnvironment>;
	legacy?: LegacyBenchmark | null;
}

export const benchmarksData = raw as unknown as BenchmarksData;

export const measuredEnvironments = benchmarksData.environments.filter(
	(env): env is MeasuredEnvironment => env.status === 'measured',
);

export const pendingEnvironments = benchmarksData.environments.filter(
	(env): env is PendingEnvironment => env.status === 'pending',
);

export const windowsEnvironment =
	measuredEnvironments.find((env) => env.os === 'windows') ?? measuredEnvironments[0];

export const legacyBenchmark = benchmarksData.legacy ?? null;

export const formatMs = (value: number | null | undefined): string => {
	if (typeof value !== 'number') return '—';
	const formatted = value.toLocaleString('en-US', {
		minimumFractionDigits: 2,
		maximumFractionDigits: 2,
	});
	return `${formatted} ms`;
};

export const formatMb = (value: number | null | undefined): string => {
	if (typeof value !== 'number') return '—';
	const formatted = value.toLocaleString('en-US', {
		minimumFractionDigits: 1,
		maximumFractionDigits: 1,
	});
	return `${formatted} MB`;
};

export const formatInt = (value: number): string => value.toLocaleString('en-US');

export const formatCorpusSize = (bytes: number): string => `${(bytes / (1024 * 1024)).toFixed(1)} MB`;

export const formatDate = (value: string | null | undefined): string => {
	if (!value) return 'unknown date';
	const parsed = new Date(value);
	if (Number.isNaN(parsed.getTime())) return value;
	return parsed.toISOString().replace('T', ' ').replace(/\.\d+Z$/, ' UTC');
};

export const rowById = (rows: BenchmarkRow[] | undefined, id: string): BenchmarkRow | undefined =>
	rows?.find((row) => row.id === id);

export const fasterFactor = (
	slowMs: number | null | undefined,
	fastMs: number | null | undefined,
): string => {
	if (typeof slowMs !== 'number' || typeof fastMs !== 'number' || fastMs <= 0) return '—';
	const ratio = slowMs / fastMs;
	return `${ratio.toLocaleString('en-US', {
		minimumFractionDigits: 1,
		maximumFractionDigits: 1,
	})}×`;
};

export const barWidth = (value: number | null | undefined, max: number): number => {
	if (typeof value !== 'number' || max <= 0) return 0;
	return Math.max(1.5, Math.min(100, (value / max) * 100));
};
