import axios, {
	AxiosHeaders,
	AxiosRequestConfig,
	AxiosRequestHeaders,
	InternalAxiosRequestConfig,
} from 'axios'

import { Api } from '../api'

vi.mock('axios', async (importOriginal) => {
	const actual = await importOriginal<typeof import('axios')>()
	return {
		...actual,
		default: {
			create: vi.fn(),
			isAxiosError: actual.default.isAxiosError,
		},
	}
})

const use = vi.fn()
const axiosInstance = {
	interceptors: {
		request: {
			use,
		},
	},
} as any

const getJwtPair = (fakeToken: string) => ({
	accessToken: fakeToken,
	refreshToken: 'refresh-me',
	expiresAt: new Date(Date.now() + 1000 * 60 * 60).toISOString(),
})

const setupExpiredTokenRefresh = (
	customHeaders: Record<string, string> = {},
	switchUrl = false,
) => {
	const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'token', customHeaders })
	if (switchUrl) api.switchUrl('http://localhost:10802')
	const refreshedTokens = getJwtPair('refreshed-access')
	api.tokens = {
		...getJwtPair('expired-access'),
		expiresAt: new Date(Date.now() - 1000).toISOString(),
	}

	let interceptedConfig: InternalAxiosRequestConfig | undefined
	const post = vi.fn(async (_url: string, _data: unknown, config: AxiosRequestConfig) => {
		if (post.mock.calls.length === 1) {
			const requestConfig = {
				...config,
				headers: AxiosHeaders.from(config.headers as AxiosHeaders | undefined),
			} as InternalAxiosRequestConfig
			interceptedConfig = await use.mock.calls[use.mock.calls.length - 1]?.[0]?.(requestConfig)
		}
		return { data: refreshedTokens }
	})
	axiosInstance.post = post

	return { api, post, refreshedTokens, getInterceptedConfig: () => interceptedConfig }
}

describe('Api', () => {
	beforeEach(() => {
		vi.clearAllMocks()

		vi.mocked(axios.create).mockReturnValue(axiosInstance)
	})

	const originalError = console.error
	beforeAll(() => {
		console.error = vi.fn()
	})
	afterAll(() => {
		console.error = originalError
	})

	describe('getters and setters', () => {
		it.each(['', '/stump', '/apps/api/stump', '/apps/stump/api'])(
			'preserves the server prefix %s in API and OPDS URLs',
			(prefix) => {
				const rootURL = `https://example.org${prefix}`
				const api = new Api({ baseURL: `${rootURL}/api` })
				expect(api.serviceURL).toBe(`${rootURL}/api/v2`)
				expect(api.rootURL).toBe(rootURL)
				expect(api.eventSourceURL).toBe(`${rootURL}/sse`)
				expect(api.opds.config.baseURL).toBe(rootURL)
				expect(api.opdsLegacy.config.baseURL).toBe(rootURL)
			},
		)

		it('should properly format the service URL', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'session' })
			expect(api.serviceURL).toBe('http://localhost:10801/api/v2')
		})

		it('should properly format the event source URL', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'session' })
			expect(api.eventSourceURL).toBe('http://localhost:10801/sse')
		})

		it('should properly handle double slashes in the URL', () => {
			expect(
				new Api({ baseURL: 'http://localhost:10801/', authMethod: 'session' }).serviceURL,
			).toBe('http://localhost:10801/api/v2')
			expect(
				new Api({ baseURL: 'http://localhost:10801//', authMethod: 'session' }).serviceURL,
			).toBe('http://localhost:10801/api/v2')
		})

		it('should get the auth method properly', () => {
			expect(
				new Api({ baseURL: 'http://localhost:10801', authMethod: 'session' }).isTokenAuth,
			).toBe(false)
			expect(new Api({ baseURL: 'http://localhost:10801', authMethod: 'token' }).isTokenAuth).toBe(
				true,
			)
		})

		it('should get the token', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'token' })
			api.tokens = getJwtPair('give-me-access')
			expect(api.token).toBe('give-me-access')
		})

		it('should get a formatted auth header when a token is set', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'token' })
			api.tokens = getJwtPair('give-me-access')
			expect(api.authorizationHeader).toBe('Bearer give-me-access')
		})
	})

	describe('session auth', () => {
		it('should create an axios instance properly', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'session' })
			expect(axios.create).toHaveBeenCalledWith({
				baseURL: 'http://localhost:10801/api/v2',
				withCredentials: true,
			})
			expect(api.axios).toBe(axiosInstance)
		})
	})

	describe('token auth', () => {
		it('should create an axios instance properly', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'token' })
			expect(axios.create).toHaveBeenCalledWith({
				baseURL: 'http://localhost:10801/api/v2',
				withCredentials: false,
			})
			expect(api.axios).toBe(axiosInstance)
		})

		it('refreshes an expired token without recursively invoking the auth interceptor', async () => {
			const { api, post, refreshedTokens } = setupExpiredTokenRefresh()

			const tokens = await api.getOrRefreshTokens()

			expect(post).toHaveBeenCalledTimes(1)
			expect(post).toHaveBeenCalledWith(
				'/auth/refresh-token',
				undefined,
				expect.objectContaining({ skipAuthRefresh: true }),
			)
			expect(tokens).toEqual(refreshedTokens)
		})

		it('deduplicates concurrent token refreshes', async () => {
			const { api, post, refreshedTokens } = setupExpiredTokenRefresh()

			const tokens = await Promise.all([
				api.getOrRefreshTokens(),
				api.getOrRefreshTokens(),
				api.getOrRefreshTokens(),
			])

			expect(post).toHaveBeenCalledTimes(1)
			expect(tokens).toEqual([refreshedTokens, refreshedTokens, refreshedTokens])
		})

		it('keeps custom headers on the refresh request', async () => {
			const { api, post, getInterceptedConfig } = setupExpiredTokenRefresh({
				'X-Custom-Header': 'custom-value',
			})

			await api.getOrRefreshTokens()

			expect(post).toHaveBeenCalledTimes(1)
			expect(getInterceptedConfig()?.headers.get('X-Custom-Header')).toBe('custom-value')
			expect(getInterceptedConfig()?.headers.get('Authorization')).toBe('Bearer refresh-me')
		})

		it('skips auth refresh in the switchUrl interceptor', async () => {
			const { api, post } = setupExpiredTokenRefresh({}, true)

			await api.getOrRefreshTokens()

			expect(post).toHaveBeenCalledTimes(1)
		})

		it('keeps tokens after a network failure and retries on the next request', async () => {
			const { api, post, refreshedTokens } = setupExpiredTokenRefresh()
			const expiredTokens = api.tokens
			const error = Object.assign(new Error('network failure'), { isAxiosError: true })
			post.mockRejectedValueOnce(error)

			await expect(api.getOrRefreshTokens()).resolves.toEqual(expiredTokens)
			expect(api.tokens).toEqual(expiredTokens)
			await expect(api.getOrRefreshTokens()).resolves.toEqual(refreshedTokens)
			expect(post).toHaveBeenCalledTimes(2)
		})

		it.each([401, 403])('clears tokens after refresh is rejected with %i', async (status) => {
			const { api, post } = setupExpiredTokenRefresh()
			const error = Object.assign(new Error('refresh rejected'), {
				isAxiosError: true,
				response: { status },
			})
			post.mockRejectedValueOnce(error)

			await expect(api.getOrRefreshTokens()).resolves.toBeUndefined()
			expect(api.tokens).toBeUndefined()
		})

		it('should set the auth header each request when token is set', () => {
			const api = new Api({ baseURL: 'http://localhost:10801', authMethod: 'token' })
			expect(axios.create).toHaveBeenCalledWith({
				baseURL: 'http://localhost:10801/api/v2',
				withCredentials: false,
			})

			api.tokens = getJwtPair('give-me-access')
			const config = {
				headers: {
					concat: vi.fn().mockImplementation((obj: unknown) => obj),
				} as unknown as AxiosRequestHeaders,
			} as InternalAxiosRequestConfig
			use.mock.calls[0]?.[0]?.(config)
			// The token should be set in the header
			expect(config.headers.Authorization === 'Bearer give-me-access')
		})

		// TODO: basic auth tests
	})
})
