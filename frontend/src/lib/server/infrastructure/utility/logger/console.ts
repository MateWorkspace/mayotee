import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../domain/models/app/context';
import { Level, levelAllows } from '../../../domain/models/logger/level';
import type { Meta, MetaValue } from '../../../domain/models/logger/meta';
import type { Format } from '../../../domain/models/logger/format';
import { Format as FormatValue } from '../../../domain/models/logger/format';

export type ConsoleWriter = (line: string) => void;

/**
 * An injected, synchronous structured console logger with no global registration.
 *
 * Calls serialize a complete line, then write it through the injected writer.
 * Output can block; use an appropriate writer or offload calls from async tasks.
 * Emission failures are silently ignored.
 */
export class ConsoleLogger implements Logger {
	private readonly format: Format;
	private readonly level: Level;
	private readonly write: ConsoleWriter;

	constructor(format: Format, level: Level, write: ConsoleWriter = (line) => console.log(line)) {
		this.format = format;
		this.level = level;
		this.write = write;
	}

	log(context: AppContext, level: Level, tag: string, message: string, meta?: Meta): void {
		if (!levelAllows(this.level, level)) {
			return;
		}

		try {
			const line = this.formatLine(context, level, tag, message, meta);
			this.write(line);
		} catch {
			// Emission failures are best-effort and must not affect callers.
		}
	}

	error(context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(context, Level.Error, tag, message, meta);
	}

	warn(context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(context, Level.Warn, tag, message, meta);
	}

	info(context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(context, Level.Info, tag, message, meta);
	}

	debug(context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(context, Level.Debug, tag, message, meta);
	}

	private formatLine(
		context: AppContext,
		level: Level,
		tag: string,
		message: string,
		meta?: Meta
	): string {
		const timeUnixMs = Date.now();
		const actor = context.actor && context.actor.length > 0 ? context.actor : 'Unknown';
		const requestId = context.requestId ?? '';
		const traceId = context.traceId;
		const normalizedMeta = normalizeMeta(meta);

		switch (this.format) {
			case FormatValue.Json:
				return JSON.stringify({
					time_unix_ms: timeUnixMs,
					level,
					msg: message,
					tag,
					actor,
					request_id: requestId,
					trace_id: traceId,
					meta: normalizedMeta
				});
			case FormatValue.Plain: {
				// JSON string escaping keeps user-supplied text on one physical line.
				return (
					`time_unix_ms=${timeUnixMs} level=${level} msg=${JSON.stringify(message)} ` +
					`tag=${JSON.stringify(tag)} actor=${JSON.stringify(actor)} ` +
					`request_id=${JSON.stringify(requestId)} trace_id=${JSON.stringify(traceId)} ` +
					`meta=${JSON.stringify(normalizedMeta)}`
				);
			}
		}
	}
}

function normalizeMeta(meta?: Meta): Record<string, unknown> {
	return meta ? normalizeObject(meta) : {};
}

function normalizeObject(meta: Readonly<Record<string, MetaValue>>): Record<string, unknown> {
	const normalized: Record<string, unknown> = {};
	for (const key of Object.keys(meta).sort()) {
		normalized[key] = normalizeValue(meta[key]);
	}
	return normalized;
}

function normalizeValue(value: MetaValue): unknown {
	if (value !== null && typeof value === 'object') {
		if (Array.isArray(value)) {
			return (value as readonly MetaValue[]).map(normalizeValue);
		}
		return normalizeObject(value as Readonly<Record<string, MetaValue>>);
	}
	if (typeof value === 'number' && !Number.isFinite(value)) {
		// JSON cannot represent NaN or infinity. Match JSON's null convention.
		return null;
	}
	return value;
}
