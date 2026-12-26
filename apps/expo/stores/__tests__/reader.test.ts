import { describe, expect, it, vi } from 'vitest'

const mocks = vi.hoisted(() => ({
	storage: new Map<string, string>(),
}))

vi.mock('../store', () => ({
	ZustandMMKVStorage: {
		getItem: (name: string) => mocks.storage.get(name) ?? null,
		setItem: (name: string, value: string) => void mocks.storage.set(name, value),
		removeItem: (name: string) => void mocks.storage.delete(name),
	},
}))
vi.mock('~/modules/readium', () => ({}))
vi.mock('~/providers/ActiveServerProvider', () => ({ useActiveServerSafe: () => null }))
vi.mock('~/components/book/reader/image/context', () => ({}))

const loadStore = async (persistedGlobalSettings: Record<string, unknown>) => {
	vi.resetModules()
	mocks.storage.set(
		'stump-reader-store',
		JSON.stringify({ state: { globalSettings: persistedGlobalSettings }, version: 1 }),
	)
	return (await import('../reader')).useReaderStore
}

describe('useReaderStore rehydration', () => {
	it('fills settings missing from persisted globalSettings with their defaults', async () => {
		// persisted before volumeButtonsNavigate existed
		const store = await loadStore({ fontSize: 20 })

		const { globalSettings } = store.getState()
		expect(globalSettings.volumeButtonsNavigate).toBe(false)
		expect(globalSettings.tapSidesToNavigate).toBe(true)
		expect(globalSettings.fontSize).toBe(20)
	})

	it('keeps persisted values over the defaults', async () => {
		const store = await loadStore({ volumeButtonsNavigate: true })

		expect(store.getState().globalSettings.volumeButtonsNavigate).toBe(true)
	})
})
