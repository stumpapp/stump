import { useRoutePath } from 'expo-router'

import { Card } from '~/components/ui'
import { useTranslate } from '~/lib/hooks'

import AppLanguage from './AppLanguage'
import AppPrimaryColor from './AppPrimaryColor'
import AppTheme from './AppTheme'
import DefaultServer from './DefaultServer'
import TextCasePreference from './TextCasePreference'
import ThumbnailPlaceholder from './ThumbnailPlaceholder'
import ThumbnailRatio from './ThumbnailRatio'
import ThumbnailResizeMode from './ThumbnailResizeMode'
import TintListBackground from './TintListBackground'

export function UiPreferences() {
	const { t } = useTranslate()

	const path = useRoutePath()
	const isServerSettings = !path.match(/^\/settings$/)

	return (
		<Card label={t(getSectionLabelKey('preferences'))}>
			<AppTheme />
			<AppPrimaryColor />
			<AppLanguage />
			<TextCasePreference />
			{!isServerSettings && <DefaultServer />}
			<ThumbnailRatio />
			<ThumbnailPlaceholder />
			<ThumbnailResizeMode />
			<TintListBackground />
		</Card>
	)
}

const getSectionKey = (section: string, key: string) => `settings.${section}.${key}`
const getSectionLabelKey = (section: string) => `${getSectionKey(section, 'label')}`
