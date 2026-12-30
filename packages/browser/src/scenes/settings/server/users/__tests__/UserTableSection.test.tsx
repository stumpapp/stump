import { UserPermission } from '@stump/graphql'
import { render, screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router'

import { type IAppContext, useAppContext } from '@/context'

import UserTableSection from '../user-table/UserTableSection'

vi.mock('@/context', () => ({ useAppContext: vi.fn() }))
vi.mock('../user-table/UserTable.tsx', () => ({
	default: () => <div data-testid="user-table" />,
}))

const buildContext = (permissions: UserPermission[]): IAppContext => ({
	checkPermission: (permission) => permissions.includes(permission),
	user: {} as any,
	logout: vi.fn(),
	enforcePermission: vi.fn(),
})

describe('UserTableSection', () => {
	beforeEach(() => {
		vi.clearAllMocks()
	})

	it('shows the user list but hides create controls from a ReadUsers-only user', () => {
		vi.mocked(useAppContext).mockReturnValue(buildContext([UserPermission.ReadUsers]))

		render(
			<MemoryRouter>
				<UserTableSection />
			</MemoryRouter>,
		)

		expect(screen.getByTestId('user-table')).toBeInTheDocument()
		expect(screen.queryByTestId('createUserLink')).not.toBeInTheDocument()
	})
})
