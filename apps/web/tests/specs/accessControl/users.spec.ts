import { Browser, type Page } from '@playwright/test'
import { UserPermission } from '@stump/graphql'

import { expect, test } from '../../fixtures'
import { executeGql } from '../../fixtures/gql'
import { createTestUser, deleteUserByUsername, runAsAdmin } from '../../users/factory'

const CREATED_USERNAME = 'ui-created-test-user'
const MANAGER_USERNAME = 'manager'

test.describe.configure({ mode: 'serial' })
// ^ these tests share hardcoded usernames

function userRow(page: Page, username: string) {
	return page.getByRole('table').first().getByRole('row').filter({ hasText: username })
}

async function gotoUsers(page: Page) {
	await page.goto('/settings/users')
}

async function createManager(browser: Browser) {
	await runAsAdmin(browser, (page) => deleteUserByUsername(page, CREATED_USERNAME))
	const manager = await createTestUser(browser, {
		username: MANAGER_USERNAME,
		password: 'password',
		permissions: [UserPermission.ManageUsers],
	})
	return manager
}

test('a user with ManageUsers can create a user through the form', async ({ browser }) => {
	const manager = await createManager(browser)

	try {
		await gotoUsers(manager.page)
		await manager.page.getByRole('link', { name: 'Create user' }).click()
		await expect(manager.page).toHaveURL(/\/settings\/users\/create$/)
		await manager.page.getByLabel('Username').fill(CREATED_USERNAME)
		await manager.page.getByTestId('password').fill('password')
		await manager.page.locator('#create-user-form button[type="submit"]').click()

		await expect(manager.page).toHaveURL('/settings/users')
		await expect(userRow(manager.page, CREATED_USERNAME)).toHaveCount(1)
	} finally {
		await runAsAdmin(browser, (page) => deleteUserByUsername(page, CREATED_USERNAME))
		await manager.cleanup()
	}
})

test('a user with ManageUsers cannot grant ManageServer', async ({ browser }) => {
	const manager = await createManager(browser)

	try {
		const result = await executeGql<{ createUser: { permissions: UserPermission[] } }>(
			manager.page,
			`mutation E2ECreateUser($input: CreateUserInput!) {
				createUser(input: $input) { permissions }
			}`,
			{
				input: {
					username: CREATED_USERNAME,
					password: 'password',
					permissions: [UserPermission.ManageServer],
					maxSessionsAllowed: null,
					ageRestriction: null,
				},
			},
		)

		expect(result.createUser.permissions).not.toContain(UserPermission.ManageServer)
	} finally {
		await runAsAdmin(browser, (page) => deleteUserByUsername(page, CREATED_USERNAME))
		await manager.cleanup()
	}
})

// TODO:
// - lock assertions
// - delete assertions
