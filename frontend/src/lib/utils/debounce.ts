/**
 * Delay a callback until its input has been quiet for `wait` milliseconds.
 *
 * Returns `schedule` to feed it and `cancel` to drop a pending call — call it on
 * teardown so a timer does not fire after the component is gone, and before a
 * navigation so a stale value cannot overwrite the new one.
 */
export function debounce<T>(callback: (value: T) => void, wait = 300) {
	let timer: ReturnType<typeof setTimeout> | null = null;
	let latest = callback;

	return {
		/** Replace the callback without resetting the timer, for a changing closure. */
		update(next: (value: T) => void): void {
			latest = next;
		},
		schedule(value: T): void {
			if (timer !== null) {
				clearTimeout(timer);
			}
			timer = setTimeout(() => {
				timer = null;
				latest(value);
			}, wait);
		},
		cancel(): void {
			if (timer !== null) {
				clearTimeout(timer);
				timer = null;
			}
		}
	};
}
