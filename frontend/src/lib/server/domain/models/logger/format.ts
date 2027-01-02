export const Format = {
	Plain: 'plain',
	Json: 'json'
} as const;

export type Format = (typeof Format)[keyof typeof Format];

export class ParseFormatError extends Error {
	constructor() {
		super('logger format must be plain or json');
		this.name = 'ParseFormatError';
	}
}

export function parseFormat(value: string): Format {
	switch (value) {
		case Format.Plain:
		case Format.Json:
			return value;
		default:
			throw new ParseFormatError();
	}
}
