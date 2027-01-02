import type { ServerInit } from '@sveltejs/kit/hooks';

import { startup } from './lib/server/composition';

export const init: ServerInit = async () => {
	await startup();
};
