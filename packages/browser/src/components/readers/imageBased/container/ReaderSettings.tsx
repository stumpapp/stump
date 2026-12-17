import { BookPreferences, DEFAULT_BOOK_PREFERENCES } from '@stump/client'
import { Input, NewCard, RawSwitch, Select } from '@stump/components'
import { ReadingMode } from '@stump/graphql'
import omit from 'lodash/omit'
import { useCallback, useMemo } from 'react'
import { useSearchParams } from 'react-router'

import { useTranslate } from '@/hooks/useTranslate'
import { useReaderStore } from '@/stores'

import DoubleSpreadBehavior from './DoubleSpreadBehavior'
import ImageScalingSelect from './ImageScalingSelect'
import ReadingDirectionSelect from './ReadingDirectionSelect'
import ReadingModeSelect from './ReadingModeSelect'

const DEFAULT_DOUBLE_TAP_ZOOM = 0

// locale org is a bit fucked after years of changes but it's fine lol
const getSettingsSceneKey = (key: string) =>
	`settingsScene.app/reader.sections.imageBasedBooks.sections.${key}`

type Props = {
	forBook?: string
	currentPage?: number
}

export default function ReaderSettings({ forBook, currentPage }: Props) {
	const { t, translate } = useTranslate()
	const [search, setSearch] = useSearchParams()

	/**
	 * The zoom levels offered for double tap zooming
	 */
	const DOUBLE_TAP_ZOOM_OPTIONS = [
		{ label: translate('shared.common.disabled'), value: '0' },
		{ label: '2x', value: '2' },
		{ label: '2.5x', value: '2.5' },
		{ label: '3x', value: '3' },
		{ label: '4x', value: '4' },
	]

	const store = useReaderStore((state) => state)

	const bookSettings = useMemo(
		() => (forBook ? store.bookPreferences[forBook] : undefined),
		[store.bookPreferences, forBook],
	)

	const activeSettings = useMemo(
		() => bookSettings || store.settings,
		[bookSettings, store.settings],
	)

	const setBookPreferences = useCallback(
		(updates: Partial<BookPreferences>) => {
			if (!forBook) return

			if (!bookSettings) {
				store.setBookPreferences(forBook, {
					...omit(store.settings, ['showToolBar', 'preload']),
					...updates,
				})
			} else {
				store.setBookPreferences(forBook, { ...bookSettings, ...updates })
			}
		},
		[forBook, bookSettings, store],
	)

	const onPreferenceChange = useCallback(
		(partial: Partial<BookPreferences>) => {
			if (!forBook) {
				store.setSettings(partial)
			} else {
				setBookPreferences(partial)
			}
		},
		[forBook, setBookPreferences, store],
	)

	const currentReadingMode = activeSettings.readingMode || ReadingMode.Paged
	const onChangeReadingModeForBook = useCallback(
		(value: ReadingMode) => {
			if (currentPage != null) {
				// We need to set the page in the URL for the paged reader to start at the correct
				// page but remove the page from the URL for the continuous readers
				// const urlPage = currentReadingMode.startsWith('continuous') ? currentPage.toString() : null
				let urlPage: string | null = null
				if (currentReadingMode !== ReadingMode.Paged && !store.settings.animatedReader) {
					urlPage = currentPage?.toString()
				}
				if (urlPage) {
					search.set('page', urlPage)
				} else {
					search.delete('page')
				}
				setSearch(search, { replace: true })
			}
			setBookPreferences({ readingMode: value })
		},
		[search, setSearch, setBookPreferences, currentReadingMode, currentPage, store],
	)

	const onChangeReadingMode = useCallback(
		(value: ReadingMode) => {
			if (!forBook) {
				store.setSettings({ readingMode: value })
			} else {
				onChangeReadingModeForBook(value)
			}
		},
		[forBook, onChangeReadingModeForBook, store],
	)

	const onChangeExperimentalReader = useCallback(
		(checked: boolean) => {
			if (!forBook) {
				store.setSettings({ animatedReader: checked })
			}
		},
		[forBook, store],
	)

	const createNumberChangeHandler =
		(updater: (n: number) => void) => (e: React.ChangeEvent<HTMLInputElement>) => {
			const value = e.target.value

			if (!value) {
				return updater(0)
			}

			const parsed = parseInt(value)
			if (!isNaN(parsed) && parsed >= 0) {
				return updater(parsed)
			}
		}

	return (
		<div className="gap-8 flex flex-col" key={forBook}>
			<NewCard label={translate('shared.readerSettings.sections.mode')}>
				<NewCard.Row
					label={translate('shared.readerSettings.readingMode.label')}
					className="flex-row items-center"
				>
					<ReadingModeSelect
						value={activeSettings.readingMode || DEFAULT_BOOK_PREFERENCES.readingMode}
						onChange={onChangeReadingMode}
					/>
				</NewCard.Row>

				<NewCard.Row
					label={translate('shared.readerSettings.readingDirection.label')}
					className="flex-row items-center"
				>
					<ReadingDirectionSelect
						direction={activeSettings.readingDirection || DEFAULT_BOOK_PREFERENCES.readingDirection}
						onChange={(direction) => onPreferenceChange({ readingDirection: direction })}
					/>
				</NewCard.Row>
			</NewCard>

			<NewCard label={translate('shared.readerSettings.sections.imageOptions')}>
				<NewCard.Row
					label={translate('shared.readerSettings.doublePageBehavior.label')}
					className="flex-row items-center"
				>
					<DoubleSpreadBehavior
						behavior={
							activeSettings.doublePageBehavior || DEFAULT_BOOK_PREFERENCES.doublePageBehavior
						}
						onChange={(behavior) => onPreferenceChange({ doublePageBehavior: behavior })}
					/>
				</NewCard.Row>

				<NewCard.Row label={translate('shared.readerSettings.separateSecondPage')}>
					<RawSwitch
						checked={activeSettings.secondPageSeparate}
						onCheckedChange={(checked) => onPreferenceChange({ secondPageSeparate: checked })}
					/>
				</NewCard.Row>

				<NewCard.Row label={translate('shared.readerSettings.imageScaling.label')}>
					<ImageScalingSelect
						value={activeSettings.imageScaling?.scaleToFit}
						onChange={(value) =>
							onPreferenceChange({
								imageScaling: {
									scaleToFit: value,
								},
							})
						}
					/>
				</NewCard.Row>
			</NewCard>

			<NewCard label={translate('shared.readerSettings.sections.controls')}>
				<NewCard.Row label={translate('shared.readerSettings.panZoomWithoutCtrl')}>
					<RawSwitch
						checked={activeSettings.panzoomWithoutCtrl}
						onCheckedChange={(checked) => onPreferenceChange({ panzoomWithoutCtrl: checked })}
					/>
				</NewCard.Row>

				<NewCard.Row label={translate('shared.readerSettings.tapSidesToNavigate')}>
					<RawSwitch
						checked={activeSettings.tapSidesToNavigate}
						onCheckedChange={(checked) => onPreferenceChange({ tapSidesToNavigate: checked })}
					/>
				</NewCard.Row>

				<NewCard.Row
					label={translate('shared.readerSettings.doubleTapZoom.label')}
					description={translate('shared.readerSettings.doubleTapZoom.description')}
				>
					<div>
						<Select
							value={String(activeSettings.doubleTapZoom ?? DEFAULT_DOUBLE_TAP_ZOOM)}
							onValueChange={(value) => {
								if (value === null || value === undefined) return
								const num = Number(value)
								if (!Number.isNaN(num)) {
									onPreferenceChange({ doubleTapZoom: num })
								}
							}}
						>
							<Select.Trigger size="sm" className="w-24">
								<Select.Value />
							</Select.Trigger>
							<Select.Content className="z-500">
								{DOUBLE_TAP_ZOOM_OPTIONS.map((option) => (
									<Select.Item key={option.value} value={String(option.value)}>
										{option.label}
									</Select.Item>
								))}
							</Select.Content>
						</Select>
					</div>
				</NewCard.Row>
			</NewCard>

			<NewCard label={translate('shared.common.preferences')}>
				<NewCard.Row label={translate('shared.readerSettings.readingTimer.label')}>
					<RawSwitch
						checked={activeSettings.trackElapsedTime}
						onCheckedChange={(checked) => onPreferenceChange({ trackElapsedTime: checked })}
					/>
				</NewCard.Row>

				<NewCard.Row
					label={t(getSettingsSceneKey('preloadAheadCount.label'))}
					description={t(getSettingsSceneKey('preloadAheadCount.description'))}
				>
					<Input
						containerClassName="w-32"
						value={store.settings.preload.ahead}
						onChange={createNumberChangeHandler((n) =>
							store.setSettings({ preload: { ahead: n, behind: store.settings.preload.behind } }),
						)}
						type="number"
						min={0}
					/>
				</NewCard.Row>

				<NewCard.Row
					label={t(getSettingsSceneKey('preloadBehindCount.label'))}
					description={t(getSettingsSceneKey('preloadBehindCount.description'))}
				>
					<Input
						containerClassName="w-32"
						value={store.settings.preload.behind}
						onChange={createNumberChangeHandler((n) =>
							store.setSettings({ preload: { ahead: store.settings.preload.ahead, behind: n } }),
						)}
						type="number"
						min={0}
					/>
				</NewCard.Row>

				{/* TODO: Once UX for settings is settled remove this */}
				{!forBook && (
					<NewCard.Row label="Experimental animated reader">
						<RawSwitch
							checked={store.settings.animatedReader || false}
							onCheckedChange={(checked) => onChangeExperimentalReader(checked)}
						/>
					</NewCard.Row>
				)}
			</NewCard>
		</div>
	)
}
