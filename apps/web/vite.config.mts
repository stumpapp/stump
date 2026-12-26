import { fileURLToPath } from 'node:url'
import { constants as zlibConstants } from 'node:zlib'

import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { compression, defineAlgorithm } from 'vite-plugin-compression2'
import { VitePWA } from 'vite-plugin-pwa'
import reactFallbackThrottlePlugin from 'vite-plugin-react-fallback-throttle'
import tsconfigPaths from 'vite-plugin-tsconfig-paths'

// https://www.npmjs.com/package/vite-plugin-node-polyfills
import { name, version } from './package.json'

// https://vitejs.dev/config/
export default defineConfig({
	base: './',
	build: {
		assetsDir: './assets',
		manifest: true,
		outDir: '../dist',
		emptyOutDir: true,
		rollupOptions: {
			output: {
				manualChunks(id) {
					const path = id.replaceAll('\\', '/')
					if (!path.includes('/node_modules/')) {
						return
					}

					if (path.includes('/node_modules/lucide-react/')) {
						return 'vendor-lucide'
					}
					if (path.includes('/node_modules/@tanstack/')) {
						return 'vendor-tanstack'
					}
					if (path.includes('/node_modules/lodash/')) {
						return 'vendor-lodash'
					}
					if (path.includes('/node_modules/framer-motion/')) {
						return 'vendor-framer'
					}
					if (path.includes('/node_modules/overlayscrollbars/')) {
						return 'vendor-overlayscrollbars'
					}
					if (
						path.includes('/node_modules/react/') ||
						path.includes('/node_modules/react-dom/') ||
						path.includes('/node_modules/scheduler/')
					) {
						return 'vendor-react'
					}
				},
			},
		},
	},
	resolve: {
		alias: {
			'@/': fileURLToPath(new URL('../../packages/browser/src/', import.meta.url)),
		},
	},
	clearScreen: false,
	define: {
		pkgJson: { name, version },
	},
	plugins: [
		tailwindcss(),
		react({ compiler: true }),
		tsconfigPaths({
			tsConfigPath: [
				fileURLToPath(new URL('../../tsconfig.base.json', import.meta.url)),
				'tsconfig.json',
				'../../packages/browser/tsconfig.json',
			],
		}),
		compression({
			include: [/\.(js|mjs|json|css|html|svg|xml|wasm)$/i],
			exclude: [/\.(png|jpe?g|gif|webp|avif|woff2?|mp4|webm)$/i],
			threshold: 1024,
			algorithms: [
				defineAlgorithm('gzip', { level: 9 }),
				defineAlgorithm('brotliCompress', {
					params: {
						[zlibConstants.BROTLI_PARAM_QUALITY]: 11,
					},
				}),
			],
		}),
		VitePWA({
			// Register at runtime so the worker URL and scope follow the configured base path.
			injectRegister: null,
			registerType: 'autoUpdate',
			devOptions: {
				enabled: false,
			},
			workbox: {
				inlineWorkboxRuntime: true,
				// Navigations go to the network and fall back to the precached app shell only when the
				// network fails. Serving the shell from cache first would keep reloads from ever reaching
				// an auth proxy in front of Stump, so an expired proxy session could not be renewed
				navigateFallback: null,
				// otherwise the precache route answers `/` with the cached index.html before ours runs
				directoryIndex: null,
				runtimeCaching: [
					{
						urlPattern: ({ request, url }) =>
							request.mode === 'navigate' &&
							!/\/(?:api|opds|kobo|koreader)(?:\/|$)/.test(url.pathname),
						handler: 'NetworkOnly',
						options: { precacheFallback: { fallbackURL: 'index.html' } },
					},
				],
				maximumFileSizeToCacheInBytes: 6 * 1024 * 1024, // 6MB
			},
			outDir: '../dist',
			base: './',
			// TODO(pwa): Add more manifest definitions for better overall experience
			manifest: {
				id: '../',
				scope: '../',
				start_url: '../',
				name: 'Stump PWA',
				short_name: 'Stump',
				theme_color: '#161719',
				icons: [
					{
						src: './favicon-16x16.png',
						sizes: '16x16',
						type: 'image/png',
					},
					{
						src: './favicon-192x192.png',
						sizes: '192x192',
						type: 'image/png',
					},
					{
						src: './favicon-512x512.png',
						sizes: '512x512',
						type: 'image/png',
						purpose: 'any maskable',
					},
				],
			},
			manifestFilename: 'assets/manifest.webmanifest',
		}),
		reactFallbackThrottlePlugin(),
	],
	publicDir: '../../../packages/browser/public',
	root: 'src',
	server: {
		port: 3000,
	},
})
