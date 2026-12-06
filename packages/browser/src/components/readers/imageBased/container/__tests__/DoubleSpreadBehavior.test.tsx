import { LocaleProvider } from '@stump/i18n'
import { fireEvent, render, screen, within } from '@testing-library/react'

import { silenceConsoleWarn } from '@/__mocks__/console'

import DoubleSpreadBehavior from '../DoubleSpreadBehavior'

describe('DoubleSpreadBehavior', () => {
	const renderSubject = (onChange = vi.fn()) =>
		render(
			<LocaleProvider locale="en-US">
				<DoubleSpreadBehavior behavior="off" onChange={onChange} />
			</LocaleProvider>,
		)

	silenceConsoleWarn()

	it('renders the localized label and options', async () => {
		renderSubject()
		const select = await screen.findByRole('combobox', { name: 'Double paged' })

		expect(
			within(select)
				.getAllByRole('option')
				.map(({ textContent }) => textContent),
		).toEqual(['Auto', 'Always', 'Off'])
	})

	it('updates the double-page behavior', async () => {
		const onChange = vi.fn()
		renderSubject(onChange)
		await screen.findByRole('combobox')

		fireEvent.change(screen.getByRole('combobox'), { target: { value: 'always' } })

		expect(onChange).toHaveBeenCalledWith('always')
	})

	it('ignores invalid double-page behavior values', async () => {
		const onChange = vi.fn()
		renderSubject(onChange)
		await screen.findByRole('combobox')

		fireEvent.change(screen.getByRole('combobox'), { target: { value: 'invalid' } })

		expect(onChange).not.toHaveBeenCalled()
	})
})
