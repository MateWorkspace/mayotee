import packageJson from '../../../../package.json';

import type { App as AppModel } from '../domain/models/app/app';

/** Project metadata from `package.json`. */
export const App: AppModel = {
	name: packageJson.name,
	version: packageJson.version
};
