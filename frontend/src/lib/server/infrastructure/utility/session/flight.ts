import type { FlightGuard } from '../../../domain/contracts/utility/flight';

/** A promise held per key while it runs. */
export class PromiseFlightGuard<T> implements FlightGuard<T> {
	private readonly flights = new Map<string, Promise<T>>();

	run(key: string, work: () => Promise<T>): Promise<T> {
		const running = this.flights.get(key);
		if (running !== undefined) {
			return running;
		}

		const flight = Promise.resolve()
			.then(work)
			.finally(() => {
				this.flights.delete(key);
			});

		this.flights.set(key, flight);
		return flight;
	}
}
