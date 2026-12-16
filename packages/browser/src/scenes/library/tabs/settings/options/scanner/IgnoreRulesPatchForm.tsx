import { zodResolver } from '@hookform/resolvers/zod'
import { Form } from '@stump/components'
import { useCallback, useMemo } from 'react'
import { useForm } from 'react-hook-form'

import {
	buildSchema,
	CreateOrUpdateLibrarySchema,
	formDefaults,
	IgnoreRulesConfig,
} from '@/components/library/createOrUpdate'

import { useLibraryManagement } from '../../context'

export default function IgnoreRulesPatchForm() {
	const { library, patch } = useLibraryManagement()

	const schema = useMemo(() => buildSchema([], library), [library])
	const form = useForm({
		defaultValues: formDefaults(library),
		reValidateMode: 'onChange',
		resolver: zodResolver(schema),
	})

	const handleSubmit = useCallback(
		({ ignoreRules }: CreateOrUpdateLibrarySchema) => {
			patch({
				config: { ignoreRules: ignoreRules?.map(({ glob }) => glob) },
				scanAfterPersist: false,
			})
		},
		[patch],
	)

	return (
		<Form form={form} onSubmit={handleSubmit}>
			<IgnoreRulesConfig />
		</Form>
	)
}
