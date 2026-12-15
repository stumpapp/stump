const { getDefaultConfig } = require('@expo/metro-config')
const { withNativeWind } = require('nativewind/metro')
const { wrapWithReanimatedMetroConfig } = require('react-native-reanimated/metro-config')
const path = require('path')

// Find the project and workspace directories
const projectRoot = __dirname
const workspaceRoot = path.resolve(projectRoot, '../..')

const config = getDefaultConfig(projectRoot)

// 1. Watch all files within the monorepo
config.watchFolders = [workspaceRoot]
// 2. Let Metro know where to resolve packages and in what order
config.resolver.nodeModulesPaths = [
	path.resolve(projectRoot, 'node_modules'),
	path.resolve(workspaceRoot, 'node_modules'),
]
config.resolver.blockList = [...config.resolver.blockList, /target\/.*/]

// we hoist expo so it gets its own node_modules, but we do use other packages in the workspace and
// can run into issues with multiple copies of certain libs.
// TODO: explore NOT hoisting, it was something that, once upon a time, fixed a lot of issues but perhaps
// with yarn v4 that isn't quite the case anymore
const singletons = ['@tanstack/react-query', '@tanstack/query-core', 'react', 'react-native']
config.resolver.resolveRequest = (context, moduleName, platform) => {
	const match = singletons.find((name) => moduleName === name || moduleName.startsWith(`${name}/`))
	if (match) {
		return context.resolveRequest(
			{ ...context, originModulePath: path.join(projectRoot, 'package.json') },
			moduleName,
			platform,
		)
	}
	return context.resolveRequest(context, moduleName, platform)
}

// 3. Force Metro to resolve (sub)dependencies only from the `nodeModulesPaths`
// TODO: Needs fix - Although not ideal, this must be set to `false` in order to avoid a dependency collision on uuid
config.resolver.disableHierarchicalLookup = false

config.resolver.sourceExts.push('sql') // https://orm.drizzle.team/docs/connect-expo-sqlite

module.exports = wrapWithReanimatedMetroConfig(
	withNativeWind(config, { input: './global.css', projectRoot }),
)
