import type { Snippet } from 'svelte';
import type { Icon } from 'lucide-svelte';

/** A table column: the header it shows and how a row becomes a cell. */
export type BadgeTone = 'neutral' | 'success' | 'danger' | 'warn' | 'accent';

export interface Column<T> {
	key: string;
	header: string;
	align?: 'left' | 'right';
	/** Width hint, e.g. '8rem' or 'auto'. */
	width?: string;
	/**
	 * Plain text or a number for the cell.
	 *
	 * A `snippet` is the escape hatch: a cell that needs more than text — a name
	 * with a chip beside it, a control — renders through it. Kept on the same
	 * column rather than as a separate component list so a table still has one
	 * definition of its columns.
	 */
	cell?: (row: T) => unknown;
	/**
	 * Composed content for the cell.
	 *
	 * Takes precedence over `cell`. Declared as a snippet the page supplies, so the
	 * table owns the frame and the page owns the content.
	 */
	render?: Snippet<[T]>;
	/**
	 * Clip a long text cell to one line, ending it with an ellipsis.
	 *
	 * A cell is one line by default only because its neighbours are short. A full
	 * postal address is several times wider than the column it belongs in, and
	 * wrapping it turns one row into a paragraph. The width is the column's own
	 * `width`, so a truncated column must name one.
	 */
	truncate?: boolean;
	/**
	 * Render a text cell in the mono face.
	 *
	 * For identifiers — a slug, a key, a code — which are read character by
	 * character rather than as words, and whose case and punctuation matter.
	 */
	mono?: boolean;
	/**
	 * A status chip instead of text.
	 *
	 * Declared as data rather than markup so a table cannot drift into rendering
	 * arbitrary components per column, and so the status reads the same here as it
	 * does in a detail view.
	 */
	badge?: (row: T) => { tone: BadgeTone; label: string };
}

/**
 * A lucide-svelte icon.
 *
 * Taken from the package's own `Icon` export rather than hand-written: its named
 * icons are Svelte 4 components and a shape declared here would drift from them.
 */
export type IconComponent = typeof Icon;

/** One icon-only row action. */
export interface Action {
	label: string;
	icon: IconComponent;
	tone?: 'default' | 'danger';
	on_click: () => void;
}
