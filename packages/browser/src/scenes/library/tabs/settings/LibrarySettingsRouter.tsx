import { useGraphQLMutation } from '@stump/client'
import { extractErrorMessage, graphql, useFragment, UserPermission } from '@stump/graphql'
import { useQueryClient } from '@tanstack/react-query'
import { lazy, Suspense, useCallback } from 'react'
import { Navigate, Route, Routes } from 'react-router'
import { toast } from 'sonner'

import { useAppContext } from '@/context'
import { useTranslate } from '@/hooks/useTranslate'
import { usePaths } from '@/paths'

import { useLibraryContext } from '../../../../components/library/context'
import { LibraryManagementContext, LibraryPatchParams } from './context'
import { ScanOptions } from './options/scanner/history/ScanHistoryTable'

const BasicSettingsScene = lazy(() => import('./basics/BasicSettingsScene'))
const ThumbnailSettingsScene = lazy(() => import('./options/thumbnails/ThumbnailSettingsScene'))
const ScannerBehaviorScene = lazy(() => import('./options/scanner'))
const LibraryAnalysisScene = lazy(() => import('./integrations/analysis'))
const LibraryMetadataScene = lazy(() => import('./integrations/metadata'))
const LibraryReadingDefaultsScene = lazy(() => import('./options/readingDefaults'))

const AccessControlScene = lazy(() => import('./danger/AccessControlScene'))
const DeletionScene = lazy(() => import('./danger/deletion'))

export const LibrarySettingsConfig = graphql(`
	fragment LibrarySettingsConfig on Library {
		config {
			id
			convertRarToZip
			hardDeleteConversions
			defaultReadingDir
			defaultReadingMode
			defaultReadingImageScaleFit
			defaultLibraryViewMode
			hideSeriesView
			skipBookOverview
			generateFileHashes
			generateKoreaderHashes
			processMetadata
			watch
			libraryPattern
			organizationMode
			libraryType
			thumbnailConfig {
				__typename
				resizeMethod {
					__typename
					... on ScaleEvenlyByFactor {
						factor
					}
					... on ExactDimensionResize {
						width
						height
					}
					... on ScaledDimensionResize {
						dimension
						size
					}
				}
				format
				quality
				page
			}
			processThumbnailColorsEvenWithoutConfig
			ignoreRules
			oneshotsDirectory
		}
	}
`)

const patchMutation = graphql(`
	mutation LibrarySettingsRouterPatchLibraryMutation($id: ID!, $input: PatchLibraryInput!) {
		patchLibrary(id: $id, input: $input) {
			id
		}
	}
`)

const scanMutation = graphql(`
	mutation LibrarySettingsRouterScanLibraryMutation($id: ID!, $options: JSON) {
		scanLibrary(id: $id, options: $options)
	}
`)

// Note: library:manage permission is enforced in the parent router
export default function LibrarySettingsRouter() {
	const { t } = useTranslate()
	const { checkPermission } = useAppContext()
	const { library } = useLibraryContext()
	const { config } = useFragment(LibrarySettingsConfig, library)

	const client = useQueryClient()

	const { mutate: patchLibrary, isPending } = useGraphQLMutation(patchMutation, {
		onSuccess: async () => {
			client.invalidateQueries({
				predicate: ({ queryKey }) =>
					queryKey.some(
						(key) =>
							typeof key === 'string' &&
							[
								'libraryById',
								// sdk.job.keys.get,
								// sdk.library.keys.getByID,
							].includes(key),
					),
			})
		},
		onError: (error) => {
			toast.error(t('createOrUpdateLibraryForm.errors.failedToUpdate'), {
				description: extractErrorMessage(error),
			})
		},
	})

	const { mutate: scan } = useGraphQLMutation(scanMutation, {
		onError: (error) => {
			toast.error(t('createOrUpdateLibraryForm.errors.failedToScan'), {
				description: extractErrorMessage(error),
			})
		},
	})

	const scanLibrary = useCallback(
		(options?: ScanOptions) => scan({ id: library.id, options }),
		[library.id, scan],
	)

	const canScan = checkPermission(UserPermission.ScanLibrary)
	const canAccessMetadata = checkPermission(UserPermission.MetadataFetchRecordRead)
	const canReadUsers = checkPermission(UserPermission.ReadUsers)

	const patch = useCallback(
		(updates: LibraryPatchParams) => {
			if (isPending) return
			patchLibrary({ id: library.id, input: updates })
		},
		[patchLibrary, library.id, isPending],
	)

	const redirectTo = usePaths().libraryManage(library.id)

	return (
		<LibraryManagementContext.Provider
			value={{
				library: {
					...library,
					config,
				},
				patch,
				scan: canScan ? scanLibrary : undefined,
			}}
		>
			<Suspense>
				<Routes>
					<Route path="" element={<Navigate to="basics" replace />} />
					<Route path="basics" element={<BasicSettingsScene />} />

					<Route path="reading" element={<LibraryReadingDefaultsScene />} />
					<Route path="scanning" element={<ScannerBehaviorScene />} />
					<Route path="thumbnails" element={<ThumbnailSettingsScene />} />
					<Route path="analysis" element={<LibraryAnalysisScene />} />
					{canAccessMetadata && <Route path="metadata" element={<LibraryMetadataScene />} />}

					{canReadUsers && <Route path="access-control" element={<AccessControlScene />} />}
					<Route path="delete" element={<DeletionScene />} />

					{/* must be absolute or it will append `/basics` infinite */}
					<Route path="*" element={<Navigate to={`${redirectTo}/basics`} replace />} />
				</Routes>
			</Suspense>
		</LibraryManagementContext.Provider>
	)
}
