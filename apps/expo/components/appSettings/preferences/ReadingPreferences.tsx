import { Platform } from 'react-native'

import { Card } from '~/components/ui'
import { useTranslate } from '~/lib/hooks'

import DisableDismissGesture from './DisableDismissGesture'
import DisableProgressTracking from './DisableProgressTracking'
import EpubSettings from './EpubSettings'
import ImageReaderSettings from './ImageReaderSettings'
import MaxPageViewingSeconds from './MaxPageViewingSeconds'
import PreferMinimalReader from './PreferMinimalReader'
import PreferNativePdf from './PreferNativePdf'

export function ReadingPreferences() {
	const { t } = useTranslate()

	return (
		<Card label={t(getSectionLabelKey('reading'))}>
			<PreferNativePdf />
			<PreferMinimalReader />
			{Platform.OS === 'ios' && <DisableDismissGesture />}
			<MaxPageViewingSeconds />
			<DisableProgressTracking />

			<ImageReaderSettings />
			<EpubSettings />
		</Card>
	)
}

const getSectionKey = (section: string, key: string) => `settings.${section}.${key}`
const getSectionLabelKey = (section: string) => `${getSectionKey(section, 'label')}`
