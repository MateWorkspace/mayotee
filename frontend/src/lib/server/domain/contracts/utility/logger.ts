import type { AppContext } from '../../models/app/context';
import type { Level, Meta } from '../../models/logger';

/**
 * Best-effort structured logging without a process-global logger dependency.
 *
 * Metadata is borrowed and never mutated. An omitted meta is emitted as an
 * empty object. Filtered calls do not touch the output. Emission failures are
 * silently ignored.
 */
export interface Logger {
	log(context: AppContext, level: Level, tag: string, message: string, meta?: Meta): void;

	error(context: AppContext, tag: string, message: string, meta?: Meta): void;
	warn(context: AppContext, tag: string, message: string, meta?: Meta): void;
	info(context: AppContext, tag: string, message: string, meta?: Meta): void;
	debug(context: AppContext, tag: string, message: string, meta?: Meta): void;
}
