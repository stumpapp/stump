import { expect, test } from '@playwright/test'

import { executeGql } from '../../fixtures/gql'
import { createLibrary, LibraryFixture } from '../../fixtures/library'
import { runAsAdmin } from '../../users/factory'
import { oidcLogin } from '../../users/oidc'

test.skip(!process.env.STUMP_BASE_URL, 'requires a running Stump server with OIDC configured')

test.describe.configure({ mode: 'serial' })

const LIBRARY_NAME = 'oidc-managed'
const ALLOWED_GROUP = 'readers'

let library: LibraryFixture

test.beforeAll(async ({ browser }) => {
	library = await createLibrary(browser, { name: LIBRARY_NAME })
	await runAsAdmin(browser, (page) =>
		executeGql(
			page,
			`mutation E2EUpdateLibraryOidcGroups($id: ID!, $oidcGroups: [String!]!) {
				updateLibraryOidcGroups(id: $id, oidcGroups: $oidcGroups) { id }
			}`,
			{ id: library.id, oidcGroups: [ALLOWED_GROUP] },
		),
	)
})

test.afterAll(async () => {
	await library.cleanup()
})

test('a user in the configured OIDC group can see and browse the library', async ({ browser }) => {
	const user = await oidcLogin(browser, {
		sub: 'oidc-user',
		email: 'oidc-user@biz.baz',
		groups: [ALLOWED_GROUP],
	})

	try {
		await user.page.goto('/libraries')
		await expect(user.page.getByTestId(`collection-grid-item-${LIBRARY_NAME}`)).toHaveCount(1)
		await user.page.goto(`/libraries/${library.id}`)
		await expect(user.page).toHaveURL(`/libraries/${library.id}`)
	} finally {
		await user.cleanup()
	}
})

test('a user outside the configured OIDC group cannot see or browse the library', async ({
	browser,
}) => {
	const user = await oidcLogin(browser, {
		sub: 'oidc-user',
		email: 'oidc-user@biz.baz',
		groups: ['other-group'],
	})

	try {
		await user.page.goto('/libraries')
		await expect(user.page.getByText('No libraries to display')).toBeVisible()
		await expect(user.page.getByTestId(`collection-grid-item-${LIBRARY_NAME}`)).toHaveCount(0)
		await user.page.goto(`/libraries/${library.id}`)
		await expect(user.page).toHaveURL(/\/404$/)
	} finally {
		await user.cleanup()
	}
})
