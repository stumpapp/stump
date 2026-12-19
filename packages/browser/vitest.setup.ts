import '@testing-library/jest-dom/vitest'
import 'cross-fetch/polyfill'
import './src/__mocks__/pointerCapture'

Object.defineProperty(window, 'matchMedia', {
	writable: true,
	value: (query: string) => ({
		matches: false,
		media: query,
		onchange: null,
		addEventListener: () => {},
		removeEventListener: () => {},
		addListener: () => {},
		removeListener: () => {},
		dispatchEvent: () => false,
	}),
})
