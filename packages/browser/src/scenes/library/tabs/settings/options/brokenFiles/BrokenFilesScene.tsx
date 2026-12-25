import { formatBytes, useGraphQL } from '@stump/client'
import { Badge, Button, Card, Heading, NativeSelect, Text } from '@stump/components'
import { graphql, ScanFailure, ScanFailureKind } from '@stump/graphql'
import { ColumnDef, createColumnHelper } from '@tanstack/react-table'
import { CircleSlash2, Download } from 'lucide-react'
import { useCallback, useMemo, useState } from 'react'

import { Table } from '@/components/table'
import { useTranslate } from '@/hooks/useTranslate'

import { useLibraryManagement } from '../../context'

const query = graphql(`
	query LibraryScanFailures($libraryId: ID!) {
		libraryScanFailures(libraryId: $libraryId) {
			path
			libraryId
			kind
			detail
			size
			firstSeen
			lastSeen
		}
	}
`)

const KINDS = [
	ScanFailureKind.NotAnArchive,
	ScanFailureKind.InvalidArchive,
	ScanFailureKind.Unreadable,
] as const

export default function BrokenFilesScene() {
	const { t } = useTranslate()
	const {
		library: { id, name },
	} = useLibraryManagement()

	const [kind, setKind] = useState<ScanFailureKind | ''>('')
	const [pagination, setPagination] = useState({ pageIndex: 0, pageSize: 25 })

	const { data, isLoading } = useGraphQL(query, ['libraryScanFailures', id], { libraryId: id })

	const failures = useMemo(() => data?.libraryScanFailures ?? [], [data])
	const filtered = useMemo(
		() => (kind ? failures.filter((f) => f.kind === kind) : failures),
		[failures, kind],
	)
	const page = useMemo(
		() =>
			filtered.slice(
				pagination.pageIndex * pagination.pageSize,
				(pagination.pageIndex + 1) * pagination.pageSize,
			),
		[filtered, pagination],
	)

	const countByKind = useMemo(
		() =>
			failures.reduce<Partial<Record<ScanFailureKind, number>>>(
				(acc, f) => ({ ...acc, [f.kind]: (acc[f.kind] ?? 0) + 1 }),
				{},
			),
		[failures],
	)

	const exportCsv = useCallback(() => {
		const escape = (value: unknown) => `"${String(value ?? '').replaceAll('"', '""')}"`
		const header = ['path', 'kind', 'detail', 'size', 'first_seen', 'last_seen']
		const rows = filtered.map((f) =>
			[
				f.path,
				f.kind,
				f.detail,
				f.size,
				new Date(f.firstSeen * 1000).toISOString(),
				new Date(f.lastSeen * 1000).toISOString(),
			]
				.map(escape)
				.join(','),
		)
		const blob = new Blob([[header.join(','), ...rows].join('\n')], {
			type: 'text/csv;charset=utf-8',
		})
		const url = URL.createObjectURL(blob)
		const link = document.createElement('a')
		link.href = url
		link.download = `${name} - broken files.csv`
		link.click()
		URL.revokeObjectURL(url)
	}, [filtered, name])

	const columns = useMemo(
		() =>
			[
				columnHelper.accessor('path', {
					cell: ({ getValue }) => <Text className="text-sm break-all">{getValue()}</Text>,
					header: t(getKey('columns.path')),
					size: 500,
				}),
				columnHelper.accessor('kind', {
					cell: ({ getValue }) => <Badge size="sm">{t(getKey(`kinds.${getValue()}`))}</Badge>,
					header: t(getKey('columns.kind')),
				}),
				columnHelper.accessor('detail', {
					cell: ({ getValue }) => (
						<Text size="sm" variant="muted" className="line-clamp-2 break-all">
							{getValue()}
						</Text>
					),
					header: t(getKey('columns.detail')),
				}),
				columnHelper.accessor('size', {
					cell: ({ getValue }) => <Text size="sm">{formatBytes(getValue()) ?? '-'}</Text>,
					header: t(getKey('columns.size')),
				}),
				columnHelper.accessor('lastSeen', {
					cell: ({ getValue }) => (
						<Text size="sm">{new Date(getValue() * 1000).toLocaleString()}</Text>
					),
					header: t(getKey('columns.lastSeen')),
				}),
			] as ColumnDef<ScanFailure>[],
		[t],
	)

	return (
		<div className="gap-4 flex flex-col">
			<div className="gap-2 flex flex-wrap items-center justify-between">
				<NativeSelect
					value={kind}
					onChange={(e) => {
						setKind(e.target.value as ScanFailureKind | '')
						setPagination((p) => ({ ...p, pageIndex: 0 }))
					}}
					emptyOption={{ label: `${t(getKey('all'))} (${failures.length})`, value: '' }}
					options={KINDS.map((k) => ({
						label: `${t(getKey(`kinds.${k}`))} (${countByKind[k] ?? 0})`,
						value: k,
					}))}
					className="w-auto"
				/>
				<Button size="sm" variant="secondary" onClick={exportCsv} disabled={!filtered.length}>
					<Download className="mr-2 h-4 w-4" />
					{t(getKey('export'))}
				</Button>
			</div>

			<Card>
				<Table
					columns={columns}
					options={{
						manualPagination: true,
						onPaginationChange: setPagination,
						pageCount: Math.max(1, Math.ceil(filtered.length / pagination.pageSize)),
						state: { pagination },
					}}
					data={page}
					fullWidth
					totalCount={filtered.length}
					emptyRenderer={() =>
						isLoading ? null : (
							<div className="gap-2 flex min-h-[150px] flex-col items-center justify-center">
								<CircleSlash2 className="h-10 w-10 pb-2 pt-1 text-muted-foreground" />
								<Heading size="sm">{t(getKey('emptyHeading'))}</Heading>
								<Text size="sm" variant="muted">
									{t(getKey('emptySubtitle'))}
								</Text>
							</div>
						)
					}
					isZeroBasedPagination
				/>
			</Card>
		</div>
	)
}

const LOCALE_BASE = 'librarySettingsScene.options/broken-files'
const getKey = (key: string) => `${LOCALE_BASE}.${key}`

const columnHelper = createColumnHelper<ScanFailure>()
