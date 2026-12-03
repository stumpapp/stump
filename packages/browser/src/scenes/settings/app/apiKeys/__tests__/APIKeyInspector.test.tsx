import { UserPermission } from '@stump/graphql'
import { useCreateTranslate } from '@stump/i18n'
import { AuthUser } from '@stump/sdk'
import { render, screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router'

import { useAppContext } from '@/context'

import APIKeyInspector from '../APIKeyInspector'
import { APIKey } from '../APIKeyTable'

vi.mock('@/context', () => ({
	useAppContext: vi.fn(),
}))
const useAppContextRet = {
	user: {
		id: 'user-id',
		isServerOwner: false,
		permissions: {
			__typename: 'UserPermissionStruct',
			value: [UserPermission.AccessApiKeys],
		},
	} as unknown as AuthUser,
} as any

vi.mock('@stump/i18n', () => ({
	useCreateTranslate: vi.fn(),
}))
const translate = vi.fn().mockImplementation((key: string) => key)

const createKey = (overrides: Partial<APIKey> = {}): APIKey => ({
	id: 1,
	name: 'key-name',
	permissions: {
		__typename: 'UserPermissionStruct',
		value: [],
	},
	createdAt: '2021-01-01',
	expiresAt: null,
	lastUsedAt: null,
	...overrides,
})

type SubjectProps = {
	apiKey: APIKey | null
}

const Subject = ({ apiKey }: SubjectProps) => {
	return (
		<MemoryRouter>
			<APIKeyInspector apiKey={apiKey} onClose={vi.fn()} />
		</MemoryRouter>
	)
}

describe('APIKeyInspector', () => {
	const originalConsoleError = console.error
	beforeAll(() => {
		console.error = vi.fn()
	})

	afterAll(() => {
		console.error = originalConsoleError
	})

	beforeEach(() => {
		vi.clearAllMocks()
		vi.mocked(useAppContext).mockReturnValue(useAppContextRet)
		vi.mocked(useCreateTranslate).mockReturnValue({ t: translate, translate } as any)
	})

	it('should render a key with explicit permissions properly', () => {
		render(
			<Subject
				apiKey={createKey({
					permissions: {
						__typename: 'UserPermissionStruct',
						value: [UserPermission.AccessApiKeys, UserPermission.CreateBookClub],
					},
				})}
			/>,
		)

		expect(screen.getByTestId('permissions-meta')).toBeInTheDocument()
		expect(screen.getByText('Permissions')).toBeInTheDocument()
		expect(screen.getAllByTestId('permission-badge')).toHaveLength(2)
	})

	it('should render an implicit key properly', () => {
		vi.mocked(useAppContext).mockReturnValue({
			...useAppContextRet,
			user: {
				...useAppContextRet.user,
				permissions: [UserPermission.AccessApiKeys, UserPermission.CreateBookClub],
			},
		})

		render(
			<Subject
				apiKey={createKey({
					permissions: {
						__typename: 'InheritPermissionStruct',
					},
				})}
			/>,
		)

		expect(screen.getByTestId('permissions-meta')).toBeInTheDocument()
		expect(screen.getByText('Permissions')).toBeInTheDocument()
		expect(screen.getAllByTestId('permission-badge')).toHaveLength(2)
	})

	it('should render an unrestricted key properly', () => {
		vi.mocked(useAppContext).mockReturnValue({
			...useAppContextRet,
			user: { ...useAppContextRet.user, isServerOwner: true },
		})
		render(
			<Subject apiKey={createKey({ permissions: { __typename: 'InheritPermissionStruct' } })} />,
		)

		expect(screen.getByTestId('unrestricted-meta')).toBeInTheDocument()
		expect(translate).toHaveBeenCalledWith(expect.stringContaining('unrestrictedKey.heading'))
		expect(translate).toHaveBeenCalledWith(expect.stringContaining('unrestrictedKey.description'))
	})
})
