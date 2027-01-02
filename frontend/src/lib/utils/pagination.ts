/**
 * The page numbers to show, with `null` standing in for an ellipsis.
 *
 * Includes the first and last pages, the current page, and its immediate neighbors.
 */
export function page_window(current: number, lastPage: number): (number | null)[] {
	if (lastPage < 1) {
		return [];
	}

	const wanted = new Set<number>([1, lastPage]);
	for (let offset = -1; offset <= 1; offset += 1) {
		const page = current + offset;
		if (page >= 1 && page <= lastPage) {
			wanted.add(page);
		}
	}

	const sorted = [...wanted].sort((a, b) => a - b);
	const result: (number | null)[] = [];
	for (const page of sorted) {
		const previous = result.at(-1);
		if (typeof previous === 'number' && page - previous > 1) {
			result.push(null);
		}
		result.push(page);
	}
	return result;
}

/** How many pages a total of `total` rows needs, at `limit` per page. */
export function page_count(total: number, limit: number): number {
	if (limit <= 0) {
		return 1;
	}
	return Math.max(1, Math.ceil(total / limit));
}

/** The 1-based page a given offset falls on. */
export function page_of(offset: number, limit: number): number {
	if (limit <= 0) {
		return 1;
	}
	return Math.floor(offset / limit) + 1;
}
