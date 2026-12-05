import type { TypedDocumentString } from '@stump/graphql'
import axios, { AxiosInstance, AxiosRequestConfig, InternalAxiosRequestConfig } from 'axios'

import { AuthenticationMethod, Configuration } from './configuration'
import { cacheKeys } from './constants'
import {
	AuthAPI,
	EpubAPI,
	JwtTokenPair,
	LibraryAPI,
	MediaAPI,
	OPDSLegacyAPI,
	OPDSV2API,
	SeriesAPI,
	ServerAPI,
} from './controllers'
import {
	attemptWebsocketConnect,
	GraphQLWebsocketConnectEventHandlers,
	GraphQLWebsocketConnectReturn,
} from './socket'
import { GraphQLResponse } from './types/graphql'
import { formatApiURL } from './utils'

declare module 'axios' {
	interface AxiosRequestConfig {
		/** if present will skip the auto-refresh auth when configuring headers for a request */
		skipAuthRefresh?: boolean
		// ^ added because it can infinite recurse when each request triggers auto refresh
	}
}

export type ApiVersion = 'v1' | 'v2'

export type ApiParams = {
	baseURL: string
	customHeaders?: Record<string, string>
	shouldFormatURL?: boolean
} & (
	| {
			authMethod?: AuthenticationMethod
			apiKey?: never
	  }
	| {
			authMethod: 'api-key'
			apiKey: string
	  }
)

/**
 * A class representing the Stump API
 */
export class Api {
	/**
	 * The raw base URL for the API. This will be used to construct the service URL, and
	 * may not be a fully valid API URL on its own.
	 */
	private baseURL: string
	/**
	 * The configuration for the API, including the authentication method and API version
	 */
	private configuration: Configuration
	/**
	 * The Axios instance used to make requests to the API
	 */
	private axiosInstance: AxiosInstance

	private _tokens?: JwtTokenPair
	/** an active refresh auth promise held until it completes to prevent duplicate calls */
	private _refreshPromise?: Promise<JwtTokenPair | undefined>
	private _apiKey?: string

	/**
	 * The basic auth string for the API, if any. This will be encoded and sent as an
	 * Authorization header, if present.
	 */
	// TODO: encode
	private _basicAuth?: { username: string; password: string }
	/**
	 * Custom headers to be sent with every request
	 */
	private _customHeaders: Record<string, string> = {}

	private _shouldFormatURL = true

	/**
	 * An abort controller for the current axios instance. Aborted (and replaced)
	 * by `switchUrl` so that any active requests against an old base URL
	 * are cancelled immediately, otherwise you'll hit network errors (after
	 * an annoyingly long timeout)
	 */
	private _abortController: AbortController = new AbortController()

	private async applyRequestHeaders(config: InternalAxiosRequestConfig): Promise<void> {
		if (config.skipAuthRefresh) {
			const authorizationHeader = config.headers.get('Authorization')
			config.headers = config.headers.concat(this.customHeaders)
			if (authorizationHeader) config.headers.set('Authorization', authorizationHeader)
			// ^ typed as AxiosHeaderValue which includes null and false
		} else {
			config.headers = config.headers.concat(await this.getHeaders())
		}
	}

	/**
	 * Create a new instance of the API
	 * @param baseURL The base URL to the Stump server
	 */
	constructor({ baseURL, authMethod = 'session', apiKey, ...params }: ApiParams) {
		this.baseURL = baseURL
		this.configuration = new Configuration(authMethod)

		if (apiKey) {
			this._apiKey = apiKey
		}

		if (params.customHeaders) {
			this._customHeaders = params.customHeaders
		}

		if (params.shouldFormatURL !== undefined) {
			this._shouldFormatURL = params.shouldFormatURL
		}

		const instance = axios.create({
			baseURL: this.serviceURL,
			withCredentials: this.configuration.authMethod === 'session',
			// Note: Keeping this here for posterity. I went down a DEEP rabbit hole on this one.
			// If you read through https://github.com/ajslater/codex/issues/524 basically Stump
			// was stripping trailing slashes from OPDS urls which caused issues with Codex, it would
			// redirect to a url and axios wasn't preserving the Authorization header on the redirect for iOS.
			// It _does_ on Android, though. From what I can tell about how axios works in the context of iOS in
			// a react-native app, it uses native networking (i.e., CFNetwork/NSURLSession) which doesn't seem to
			// adhere to _this_ beforeRedirect config. From what I understand, I'd need to hook into maybe
			// https://developer.apple.com/documentation/foundation/urlsessiontaskdelegate/urlsession(_:task:willperformhttpredirection:newrequest:completionhandler:)
			// which would mean a native module to handle it. That is a pretty sizable effort so for now I am just
			// going to accept it as a limitation for iOS. A little unfortunate, but as long as there aren't servers
			// which put feeds behind layers of redirects it should be fine.
			// beforeRedirect: (config) => {
			// 	config.headers = config.headers.concat(this.getHeaders())
			// 	if (this._basicAuth) {
			// 		config.auth = this._basicAuth
			// 	}
			// 	return config
			// },
		})

		instance.interceptors.request.use(async (config) => {
			await this.applyRequestHeaders(config)
			if (this._basicAuth) {
				config.auth = this._basicAuth
			}
			// only manage our own signal if caller has not supplied one
			if (!config.signal) {
				config.signal = this._abortController.signal
			}
			return config
		})
		this.axiosInstance = instance
	}

	/**
	 * Switch the base URL for the API instance. Internally this will cancel any active requests and reconstruct
	 * the axios instance
	 */
	switchUrl(url: string) {
		this._abortController.abort()
		this._abortController = new AbortController()

		this.baseURL = url
		const instance = axios.create({
			baseURL: this.serviceURL,
			withCredentials: this.configuration.authMethod === 'session',
		})
		instance.interceptors.request.use(async (config) => {
			await this.applyRequestHeaders(config)
			if (this._basicAuth) {
				config.auth = this._basicAuth
			}
			if (!config.signal) {
				config.signal = this._abortController.signal
			}
			return config
		})
		this.axiosInstance = instance
	}

	get isAuthless(): boolean {
		return this.config.authMethod === 'none'
	}

	/**
	 * Check if the current authentication method is token-based
	 */
	get isTokenAuth(): boolean {
		return this.configuration.authMethod === 'token' || this.configuration.authMethod === 'api-key'
	}

	/**
	 * A getter for the Axios instance
	 */
	get axios(): AxiosInstance {
		return this.axiosInstance
	}

	get token(): string | undefined {
		return this._tokens?.accessToken || this._apiKey
	}

	get tokens(): JwtTokenPair | undefined {
		return this._tokens
	}

	set tokens(tokens: JwtTokenPair | undefined) {
		this._tokens = tokens
	}

	get staticToken(): string | undefined {
		return this._apiKey
	}

	set staticToken(token: string | undefined) {
		this._apiKey = token
	}

	private async refreshTokens(): Promise<JwtTokenPair | undefined> {
		try {
			const newTokens = await this.auth.refreshToken()
			this.tokens = newTokens
			return newTokens
		} catch (error) {
			console.error('Failed to exchange token!', { error })
			if (
				axios.isAxiosError(error) &&
				(error.response?.status === 401 || error.response?.status === 403)
			) {
				this.tokens = undefined
			}
			return this._tokens
		} finally {
			this._refreshPromise = undefined
		}
	}

	/**
	 * Returns the JWT pair if set and not soon-expiring, otherwise attempts to reauthenticate
	 * via the refresh token
	 */
	async getOrRefreshTokens(): Promise<JwtTokenPair | undefined> {
		const tokens = this._tokens

		if (!tokens) return undefined

		// Let's exchange the token if the expiry is <= 5 minute
		const expiresAt = new Date(tokens.expiresAt)
		if (expiresAt <= new Date(Date.now() + 5 * 60 * 1000)) {
			if (!this._refreshPromise) {
				this._refreshPromise = this.refreshTokens()
			}
			// ^ should prevent concurrent invocations

			return this._refreshPromise
		}

		return this._tokens
	}

	async accessToken(): Promise<string | undefined> {
		return (await this.getOrRefreshTokens())?.accessToken
	}

	/**
	 * Set the basic auth string for the API using a username and password
	 */
	set basicAuth({ username, password }: { username: string; password: string }) {
		this._basicAuth = { username, password }
	}

	/**
	 * Get the basic auth string for the API
	 */
	get basicAuthHeader(): string | undefined {
		return this._basicAuth
			? Buffer.from(`${this._basicAuth.username}:${this._basicAuth.password}`).toString('base64')
			: undefined
	}

	/**
	 * Check if the API is currently *has* what it needs for auth (e.g., tokens), or if the API
	 * is operating explicitly without auth (i.e., authMethod is `none`).
	 */
	get isAuthed(): boolean {
		return !!this._tokens || !!this._basicAuth || !!this._apiKey || this.isAuthless
	}

	/**
	 * Set custom headers to be sent with every request
	 */
	set customHeaders(headers: Record<string, string>) {
		this._customHeaders = headers
	}

	get customHeaders(): Record<string, string> {
		return this._customHeaders
	}

	/**
	 * Get the URL of the Stump service
	 */
	get serviceURL(): string {
		return this._shouldFormatURL
			? formatApiURL(this.baseURL, this.configuration.apiVersion)
			: this.baseURL
	}

	get config(): Configuration {
		return this.configuration
	}

	/**
	 * Set the URL of the Stump service
	 */
	set serviceURL(url: string) {
		this.baseURL = url
		this.axiosInstance = axios.create({
			baseURL: this.serviceURL,
			withCredentials: this.configuration.authMethod === 'session',
		})
	}

	get eventSourceURL(): string {
		return `${this.baseURL.replace(/\/api(\/v\d)?$/, '')}/sse`
	}

	get rootURL(): string {
		return `${this.baseURL.replace(/\/api(\/v\d)?$/, '')}`
	}

	async getAuthorizationHeader(): Promise<string | undefined> {
		const bearerToken = this._apiKey || (await this.accessToken())
		if (bearerToken) {
			return `Bearer ${bearerToken}`
		} else if (this.basicAuthHeader) {
			return `Basic ${this.basicAuthHeader}`
		} else {
			return undefined
		}
	}

	/**
	 * Get the current access token for the API formatted as a Bearer token. This
	 * has the potential to return an expired token
	 */
	get authorizationHeader(): string | undefined {
		const bearerToken = this._tokens?.accessToken || this._apiKey
		if (bearerToken) {
			return `Bearer ${bearerToken}`
		} else if (this.basicAuthHeader) {
			return `Basic ${this.basicAuthHeader}`
		} else {
			return undefined
		}
	}

	async getHeaders(): Promise<Record<string, string>> {
		const headers: Record<string, string> = {
			...this.customHeaders,
		}

		const authHeader = await this.getAuthorizationHeader()
		if (authHeader) {
			headers.Authorization = authHeader
		}

		return headers
	}

	/**
	 * Get the headers to be sent with every request
	 */
	get headers(): Record<string, string> {
		return {
			...this.customHeaders,
			...(this.authorizationHeader ? { Authorization: this.authorizationHeader } : {}),
		}
	}

	async execute<TResult, TVariables>(
		query: TypedDocumentString<TResult, TVariables>,
		variables?: TVariables extends Record<string, never> ? never : TVariables,
	): Promise<TResult> {
		const response = await this.axiosInstance.post<GraphQLResponse<TResult>>(
			'/api/graphql',
			{
				query,
				variables,
			},
			{
				headers: {
					...this.headers,
				},
				baseURL: this.rootURL,
			},
		)

		const { data, errors } = response.data

		if (errors) {
			const firstExtensionError = errors.find((error) => error.extensions?.error)?.extensions?.error
			if (firstExtensionError && typeof firstExtensionError === 'string') {
				throw new Error(firstExtensionError)
			}
			throw new Error(errors.map((error) => error.message).join(', '))
		}

		return data
	}

	/**
	 * Execute a GraphQL mutation with file uploads using the multipart request spec
	 */
	async executeUpload<TResult, TVariables>(
		query: TypedDocumentString<TResult, TVariables>,
		variables?: TVariables extends Record<string, never> ? never : TVariables,
		config?: Pick<AxiosRequestConfig, 'onUploadProgress'>,
	): Promise<TResult> {
		const formData = new FormData()

		if (!variables) {
			throw new Error('Variables are required for file uploads')
		}

		const operations = { query: query.toString(), variables: {} as Record<string, unknown> }
		const map: Record<string, string[]> = {}
		const files: File[] = []

		const processedVariables = this.extractFiles(variables, files, map)
		operations.variables = processedVariables as Record<string, unknown>

		formData.append('operations', JSON.stringify(operations))
		formData.append('map', JSON.stringify(map))

		files.forEach((file, index) => {
			formData.append(index.toString(), file)
		})

		const response = await this.axiosInstance.post<GraphQLResponse<TResult>>(
			'/api/graphql',
			formData,
			{
				headers: {
					...this.headers,
					'Content-Type': 'multipart/form-data',
				},
				baseURL: this.rootURL,
				...config,
			},
		)

		const { data, errors } = response.data

		if (errors) {
			const firstExtensionError = errors.find((error) => error.extensions?.error)?.extensions?.error
			if (firstExtensionError && typeof firstExtensionError === 'string') {
				throw new Error(firstExtensionError)
			}
			throw new Error(errors.map((error) => error.message).join(', '))
		}

		return data
	}

	// Note: This feels fragile but does work for basic uploads. If it breaks down probably best to see what is
	// out there instead of reinventing the wheel
	private extractFiles(
		obj: unknown,
		files: File[],
		map: Record<string, string[]>,
		path: string = 'variables',
	): unknown {
		if (obj instanceof File) {
			const index = files.length
			files.push(obj)
			map[index.toString()] = [path]
			return null
		}

		if (Array.isArray(obj)) {
			return obj.map((item, index) => this.extractFiles(item, files, map, `${path}.${index}`))
		}

		if (obj && typeof obj === 'object') {
			const result: Record<string, unknown> = {}
			for (const [key, value] of Object.entries(obj)) {
				result[key] = this.extractFiles(value, files, map, `${path}.${key}`)
			}
			return result
		}

		return obj
	}

	async executeRaw<TResult = unknown, TVariables = Record<string, unknown> | never>(
		queryString: string,
		variables?: TVariables extends Record<string, never> ? never : TVariables,
		config?: Omit<AxiosRequestConfig, 'headers'>,
	): Promise<TResult> {
		const response = await this.axiosInstance.post<GraphQLResponse<TResult>>(
			'/api/graphql',
			{
				query: queryString,
				variables,
			},
			{
				headers: {
					...this.headers,
				},
				baseURL: this.rootURL,
				...config,
			},
		)

		const { data, errors } = response.data

		if (errors) {
			// TODO: Create specialized error to handle this better
			throw new Error(errors.map((error) => error.message).join(', '))
		}

		return data
	}

	async connect<TResult, TVariables>(
		query: TypedDocumentString<TResult, TVariables>,
		variables?: TVariables extends Record<string, never> ? never : TVariables,
		options: Partial<GraphQLWebsocketConnectEventHandlers<TResult>> = {},
	): Promise<GraphQLWebsocketConnectReturn> {
		return attemptWebsocketConnect<TResult, TVariables>({
			query,
			variables,
			sdk: this,
			...options,
		})
	}

	get cacheKeys(): typeof cacheKeys {
		return cacheKeys
	}

	/**
	 * A convenience method to generate a cache key for a given API call. This is intended to be used
	 * with `@tanstack/react-query` to ensure that cache keys are consistent across the application
	 *
	 * @param key The prefix key for the cache key
	 * @param args Any additional arguments to be included in the cache key
	 */
	cacheKey(key: keyof typeof cacheKeys, args?: unknown[]): readonly unknown[] {
		return [cacheKeys[key], ...(args || [])]
	}

	/**
	 * Get an instance for the AuthAPI
	 */
	get auth(): AuthAPI {
		return new AuthAPI(this)
	}

	/**
	 * Get an instance for the EpubAPI
	 */
	get epub(): EpubAPI {
		return new EpubAPI(this)
	}

	/**
	 * Get an instance for the LibraryAPI
	 */
	get library(): LibraryAPI {
		return new LibraryAPI(this)
	}

	/**
	 * Get an instance for the MediaAPI
	 */
	get media(): MediaAPI {
		return new MediaAPI(this)
	}

	get opds(): OPDSV2API {
		return new OPDSV2API(this)
	}

	get opdsLegacy(): OPDSLegacyAPI {
		return new OPDSLegacyAPI(this)
	}

	/**
	 * Get an instance for the SeriesAPI
	 */
	get series(): SeriesAPI {
		return new SeriesAPI(this)
	}

	/**
	 * Get an instance for the ServerAPI
	 */
	get server(): ServerAPI {
		return new ServerAPI(this)
	}
}
