import { Host, Image } from '@expo/ui/swift-ui'
import { View } from 'react-native'

import { cn } from '~/lib/utils'

import { SyncIconProps } from './types'

export function SyncIcon({ status, size = 16 }: SyncIconProps) {
	const isAttemptingSync = status === 'SYNCING'

	return (
		<View className={cn({ 'animate-spin': isAttemptingSync })}>
			<Host matchContents>
				<Image systemName={ICONS[status] ?? 'icloud.slash'} size={size} />
			</Host>
		</View>
	)
}

// Note: i don't really like these but cannot use icloud bc apple is annoying. i hope you see this apple!!
const ICONS: Record<SyncIconProps['status'], React.ComponentProps<typeof Image>['systemName']> = {
	CONFLICT: 'exclamationmark.triangle.fill',
	ERROR: 'xmark.octagon.fill',
	SYNCED: 'checkmark.circle.fill',
	SYNCING: 'arrow.triangle.2.circlepath',
	UNSYNCED: 'clock.arrow.trianglehead.2.counterclockwise.rotate.90',
}
