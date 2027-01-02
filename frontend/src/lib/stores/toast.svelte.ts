/**
 * Transient notifications.
 *
 * One store, one viewport, mounted once. Newest first, at most three at a time, so
 * a burst of failures cannot cover the page. Each toast removes itself; the store
 * only owns the list.
 */
export type ToastTone = 'success' | 'error';

export interface Toast {
	readonly id: string;
	readonly tone: ToastTone;
	readonly message: string;
}

export const MAX_TOASTS = 3;
/** How long a toast stays before it slides away. */
export const TOAST_DURATION_MS = 2500;
/** How long the exit animation runs before the row is removed. */
export const TOAST_EXIT_MS = 220;

let nextId = 0;

class ToastStore {
	items = $state<Toast[]>([]);

	push(tone: ToastTone, message: string): string {
		const id = `toast-${nextId++}`;
		// Newest first, oldest dropped: the latest action is the one being reported.
		this.items = [{ id, tone, message }, ...this.items].slice(0, MAX_TOASTS);
		return id;
	}

	success(message: string): string {
		return this.push('success', message);
	}

	error(message: string): string {
		return this.push('error', message);
	}

	remove(id: string): void {
		this.items = this.items.filter((toast) => toast.id !== id);
	}

	clear(): void {
		this.items = [];
	}
}

export const toasts = new ToastStore();
