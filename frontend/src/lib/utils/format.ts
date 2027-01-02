/** Date and status formatting shared by the tables. */

/** An RFC 3339 timestamp as a short local date, or an em dash when absent. */
export function format_date(value: string | null): string {
	if (value === null || value === '') {
		return '—';
	}
	const date = new Date(value);
	if (Number.isNaN(date.getTime())) {
		return '—';
	}
	return date.toLocaleDateString(undefined, {
		year: 'numeric',
		month: 'short',
		day: 'numeric'
	});
}

/** True when a suspension is set and still in the future. */
export function is_suspended(value: string | null): boolean {
	if (value === null || value === '') {
		return false;
	}
	const until = new Date(value);
	return !Number.isNaN(until.getTime()) && until.getTime() > Date.now();
}

/**
 * Build a query string from filter values, dropping anything unset.
 *
 * An empty value must not be sent: the API would parse it as a filter rather
 * than applying its default.
 */
export function build_query(values: Record<string, string | number | boolean | undefined>): string {
	const params = new URLSearchParams();
	for (const [key, value] of Object.entries(values)) {
		if (value === undefined || value === '') {
			continue;
		}
		params.set(key, String(value));
	}
	const encoded = params.toString();
	return encoded === '' ? '' : `?${encoded}`;
}

/** Read a string filter from the URL. */
export function search_param(url: URL, name: string): string | undefined {
	const value = url.searchParams.get(name)?.trim();
	return value === undefined || value === '' ? undefined : value;
}

/** Read a boolean filter from the URL; anything else is unset. */
export function bool_param(url: URL, name: string): boolean | undefined {
	const value = url.searchParams.get(name);
	if (value === 'true') {
		return true;
	}
	if (value === 'false') {
		return false;
	}
	return undefined;
}

/** Read a number filter from the URL. */
export function number_param(url: URL, name: string): number | undefined {
	const value = url.searchParams.get(name);
	if (value === null || value === '') {
		return undefined;
	}
	const parsed = Number(value);
	return Number.isInteger(parsed) && parsed >= 0 ? parsed : undefined;
}
