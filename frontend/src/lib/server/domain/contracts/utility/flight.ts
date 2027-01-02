/**
 * Single-flight guard interface for operations that must not run twice with the
 * same key, such as a rotating refresh token.
 */
export interface FlightGuard<T> {
	run(key: string, work: () => Promise<T>): Promise<T>;
}
