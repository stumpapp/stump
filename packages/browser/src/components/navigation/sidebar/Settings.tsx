import { Settings } from 'lucide-react'
import { useLocation } from 'react-router'

import { useTranslate } from '@/hooks/useTranslate'
import { usePaths } from '@/paths'

import SideBarButtonLink from './SideBarButtonLink'

export default function SettingsButton() {
	const location = useLocation()
	const paths = usePaths()
	const { translate } = useTranslate()

	const isActive = location.pathname.startsWith(paths.settings())
	const label = translate('shared.common.settings')

	return (
		<SideBarButtonLink
			to={paths.settings()}
			icon={Settings}
			label={label}
			isActive={isActive}
		>
			{label}
		</SideBarButtonLink>
	)
}
