import { afterAll, beforeAll, vi } from 'vitest'

export function silenceConsoleError() {
	const originalError = console.error
	beforeAll(() => {
		console.error = vi.fn()
	})
	afterAll(() => {
		console.error = originalError
	})
}

export function silenceConsoleWarn() {
	const originalWarn = console.warn
	beforeAll(() => {
		console.warn = vi.fn()
	})
	afterAll(() => {
		console.warn = originalWarn
	})
}
