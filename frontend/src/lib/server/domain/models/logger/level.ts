/** Maximum verbosity, ordered from disabled to most verbose. */
export const Level = {
	None: 'NONE',
	Error: 'ERROR',
	Warn: 'WARN',
	Info: 'INFO',
	Debug: 'DEBUG'
} as const;

export type Level = (typeof Level)[keyof typeof Level];

const SEVERITY: Record<Level, number> = {
	[Level.None]: 0,
	[Level.Error]: 1,
	[Level.Warn]: 2,
	[Level.Info]: 3,
	[Level.Debug]: 4
};

/** NONE is a configuration value and never an emitted severity. */
export function levelAllows(threshold: Level, severity: Level): boolean {
	return severity !== Level.None && SEVERITY[severity] <= SEVERITY[threshold];
}

export class ParseLevelError extends Error {
	constructor() {
		super('logger level must be NONE, ERROR, WARN, INFO, or DEBUG');
		this.name = 'ParseLevelError';
	}
}

export function parseLevel(value: string): Level {
	switch (value) {
		case Level.None:
		case Level.Error:
		case Level.Warn:
		case Level.Info:
		case Level.Debug:
			return value;
		default:
			throw new ParseLevelError();
	}
}
