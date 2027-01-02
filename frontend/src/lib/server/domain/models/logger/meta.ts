/** Owned structured metadata, independent of any output library. */
export type MetaValue =
	null | boolean | number | string | readonly MetaValue[] | { readonly [key: string]: MetaValue };

export type Meta = Readonly<Record<string, MetaValue>>;

/**
 * Capture diagnostic text without retaining or serializing an error object.
 * Callers must ensure this text contains no sensitive data.
 */
export function metaValueFromError(error: unknown): MetaValue {
	return error instanceof Error ? error.message : String(error);
}
