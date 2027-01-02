import { describe, expect, it } from 'vitest';

import { PromiseFlightGuard } from './flight';

describe('PromiseFlightGuard', () => {
	it('shares one in-flight promise per key and removes it after settling', async () => {
		const guard = new PromiseFlightGuard<number>();
		let calls = 0;
		const work = () => {
			calls += 1;
			return Promise.resolve(7);
		};

		const first = guard.run('key', work);
		const second = guard.run('key', work);
		expect(second).toBe(first);
		expect(await first).toBe(7);
		expect(calls).toBe(1);

		expect(await guard.run('key', () => Promise.resolve(9))).toBe(9);
		expect(calls).toBe(1);
	});
});
