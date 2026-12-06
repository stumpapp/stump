import * as Sentry from '@sentry/react-native'
import { ARCHIVE_EXTENSION, EBOOK_EXTENSION, PDF_EXTENSION } from '@stump/client'
import { PagedProgressInput } from '@stump/graphql'
import { useMutation } from '@tanstack/react-query'
import { and, eq, isNull } from 'drizzle-orm'
import { useLiveQuery } from 'drizzle-orm/expo-sqlite'
import { useKeepAwake } from 'expo-keep-awake'
import { useLocalSearchParams } from 'expo-router'
import { useCallback, useEffect, useMemo, useState } from 'react'
import urlJoin from 'url-join'

import { ImageBasedReader, PdfReader, ReadiumReader } from '~/components/book/reader'
import { ImageReaderBookRef } from '~/components/book/reader/image/context'
import { ServerErrorBoundary } from '~/components/error'
import {
	annotationLocator,
	annotations as annotationsTable,
	bookmarkLocations,
	bookmarks as bookmarksTable,
	db,
	downloadedFiles,
	epubProgress,
	epubToc,
	readProgress,
	syncStatus,
} from '~/db'
import {
	booksDirectory,
	ensureDirectoryExists,
	thumbnailsDirectory,
	toAbsolutePath,
	unpackedBookDirectory,
} from '~/lib/filesystem'
import {
	useLocalAnnotationMutations,
	useLocalBookmarkMutations,
	useReadingTimer,
} from '~/lib/hooks'
import type { ReadiumLocator } from '~/modules/readium'
import { intoReadiumLocator } from '~/modules/readium'
import StumpStreamer from '~/modules/streamer'
import { useBookPreferences, useReaderStore } from '~/stores/reader'

type Params = {
	fileId: string
	incognito?: string
}

// TODO: Follow https://github.com/dexie/Dexie.js/pull/2205

export default function Screen() {
	useKeepAwake()

	const { fileId, incognito: localIncognito } = useLocalSearchParams<Params>()

	const disableProgressTracking = useReaderStore((state) => state.disableProgressTracking)
	const incognito = disableProgressTracking || localIncognito === 'true'

	const {
		data: [record],
		updatedAt,
	} = useLiveQuery(
		db
			.select()
			.from(downloadedFiles)
			.where(eq(downloadedFiles.id, fileId))
			.leftJoin(readProgress, eq(downloadedFiles.id, readProgress.bookId))
			.limit(1),
		[fileId],
	)

	const { data: bookmarkRecords } = useLiveQuery(
		db
			.select()
			.from(bookmarksTable)
			.where(and(eq(bookmarksTable.bookId, fileId), isNull(bookmarksTable.deletedAt))),
		[fileId],
	)

	const { data: annotationRecords } = useLiveQuery(
		db.select().from(annotationsTable).where(eq(annotationsTable.bookId, fileId)),
		[fileId],
	)

	if (!record && !!updatedAt) {
		throw new Error('Downloaded file not found')
	}

	if (!record) {
		return null
	}

	return (
		<Reader
			key={record.downloaded_files.id}
			record={record}
			bookmarks={bookmarkRecords || []}
			annotations={annotationRecords || []}
			incognito={incognito}
		/>
	)
}

type ReaderProps = {
	record: {
		downloaded_files: typeof downloadedFiles.$inferSelect
		read_progress: typeof readProgress.$inferSelect | null
	}
	bookmarks: (typeof bookmarksTable.$inferSelect)[]
	annotations: (typeof annotationsTable.$inferSelect)[]
	incognito: boolean
}

function Reader({ record, bookmarks, annotations, incognito }: ReaderProps) {
	const downloadedFile = useMemo(() => record.downloaded_files, [record])

	const unsyncedProgress = useMemo(() => record.read_progress, [record])

	const extension = useMemo(
		() => downloadedFile.filename.split('.').pop()?.toLowerCase(),
		[downloadedFile.filename],
	)

	const book = useMemo(
		() => buildBook(downloadedFile, unsyncedProgress, bookmarks, annotations),
		[downloadedFile, unsyncedProgress, bookmarks, annotations],
	)

	const [initialReadiumLocator] = useState(() => {
		const locator = book.readProgress?.locator
		return incognito || !locator ? undefined : intoReadiumLocator(locator)
	})

	const [isStreamerInitialized, setIsStreamerInitialized] = useState(false)
	const [isStreamerReady, setIsStreamerReady] = useState(false)
	const [streamerError, setStreamerError] = useState<Error | null>(null)

	const initializeStreamer = useCallback(async () => {
		const filePath = toAbsolutePath(downloadedFile.uri)

		const cacheDir = unpackedBookDirectory(downloadedFile.serverId, book.id)
		const cacheDirPath = cacheDir.startsWith('file://')
			? decodeURIComponent(cacheDir.replace('file://', ''))
			: cacheDir

		ensureDirectoryExists(cacheDir)

		try {
			const { success } = await StumpStreamer.initializeBook(book.id, filePath, cacheDirPath)
			setIsStreamerReady(success)
			setIsStreamerInitialized(success)
		} catch (error) {
			Sentry.withScope((scope) => {
				scope.setTag('action', 'initialize streamer')
				scope.setExtra('bookID', book.id)
				scope.setExtra('filePath', filePath)
				scope.setExtra('cacheDirPath', cacheDirPath)
				Sentry.captureException(error)
			})
			console.error('Failed to initialize streamer:', error)
			setStreamerError(
				error instanceof Error
					? error
					: new Error('Failed to initialize streamer. Please reach out for support'),
			)
		}
	}, [book.id, downloadedFile.serverId, downloadedFile.uri])

	useEffect(
		() => {
			if (isStreamerInitialized) return

			if (book.extension.match(ARCHIVE_EXTENSION)) {
				initializeStreamer()

				return () => {
					if (isStreamerInitialized) {
						StumpStreamer.cleanupBook(book.id)
					}
				}
			}
		},
		// eslint-disable-next-line react-hooks/exhaustive-deps
		[isStreamerInitialized],
	)

	const {
		preferences: { trackElapsedTime },
	} = useBookPreferences({ book, serverId: downloadedFile.serverId })

	const timer = useReadingTimer({
		databaseSeconds: book?.readProgress?.elapsedSeconds,
		enabled: trackElapsedTime && !incognito,
	})

	const { mutate: resetElapsedSeconds } = useMutation({
		retry: (attempts) => attempts < 3,
		onError: (error) => {
			console.error('Failed to reset reading time:', error)
		},
		mutationFn: async ({ bookId, serverId }: { bookId: string; serverId: string }) => {
			await db
				.insert(readProgress)
				.values({
					bookId,
					elapsedSeconds: 0,
					lastModified: new Date(),
					serverId,
				})
				.onConflictDoUpdate({
					target: readProgress.bookId,
					set: {
						elapsedSeconds: 0,
						lastModified: new Date(),
						syncStatus: syncStatus.enum.UNSYNCED,
						pendingReset: true,
					},
				})
		},
	})

	const { mutate: updatePagedProgress } = useMutation({
		retry: (attempts) => attempts < 3,
		onError: (error) => {
			console.error('Failed to update read progress:', error)
		},
		mutationFn: async ({
			bookId,
			serverId,
			totalPages,
			...input
		}: PagedProgressInput & { bookId: string; serverId: string; totalPages: number }) => {
			timer.popDeltaSeconds()
			const totalSeconds = timer.getTotalSeconds()
			const percentage = totalPages > 0 ? (input.page / totalPages).toString() : null

			const result = await db
				.insert(readProgress)
				.values({
					bookId,
					page: input.page,
					percentage,
					elapsedSeconds: totalSeconds,
					lastModified: new Date(),
					serverId,
				})
				.onConflictDoUpdate({
					target: readProgress.bookId,
					set: {
						page: input.page,
						percentage,
						elapsedSeconds: totalSeconds,
						lastModified: new Date(),
						syncStatus: syncStatus.enum.UNSYNCED,
					},
				})
				.returning()

			return result
		},
	})

	const onPageChanged = useCallback(
		(page: number) => {
			if (incognito) return
			updatePagedProgress({
				bookId: book.id,
				serverId: downloadedFile.serverId,
				page,
				totalPages: book.pages,
			})
		},
		[book.id, book.pages, downloadedFile.serverId, updatePagedProgress, incognito],
	)

	const resetTimer = useCallback(() => {
		if (incognito) return
		resetElapsedSeconds({ bookId: book.id, serverId: downloadedFile.serverId })
		timer.clearTotalSeconds()
	}, [book.id, downloadedFile.serverId, resetElapsedSeconds, timer, incognito])

	const { mutate: updateEbookProgress } = useMutation({
		retry: (attempts) => attempts < 3,
		onError: (error) => {
			console.error('Failed to update read progress:', error)
		},
		mutationFn: async ({
			bookId,
			serverId,
			percentage,
			...epubProgress
		}: ReadiumLocator & { bookId: string; serverId: string; percentage: number }) => {
			timer.popDeltaSeconds()
			const totalSeconds = timer.getTotalSeconds()

			const result = await db
				.insert(readProgress)
				.values({
					bookId,
					epubProgress,
					elapsedSeconds: totalSeconds,
					percentage: percentage.toString(),
					lastModified: new Date(),
					serverId,
				})
				.onConflictDoUpdate({
					target: readProgress.bookId,
					set: {
						epubProgress: epubProgress,
						elapsedSeconds: totalSeconds,
						percentage: percentage.toString(),
						syncStatus: syncStatus.enum.UNSYNCED,
						lastModified: new Date(),
					},
				})
				.returning()

			return result
		},
	})

	const onLocationChanged = useCallback(
		(locator: ReadiumLocator, percentage: number) => {
			if (incognito) return
			updateEbookProgress({
				bookId: book.id,
				serverId: downloadedFile.serverId,
				percentage,
				...locator,
			})
		},
		[book.id, downloadedFile.serverId, updateEbookProgress, incognito],
	)

	const onReachedEnd = useCallback(
		(locator: ReadiumLocator) => {
			if (incognito) return
			updateEbookProgress({
				bookId: book.id,
				serverId: downloadedFile.serverId,
				percentage: 1.0,
				...locator,
			})
		},
		[book.id, downloadedFile.serverId, updateEbookProgress, incognito],
	)

	const { createBookmark, deleteBookmark } = useLocalBookmarkMutations({
		bookId: book.id,
		serverId: downloadedFile.serverId,
	})

	const { createAnnotation, updateAnnotation, deleteAnnotation } = useLocalAnnotationMutations({
		bookId: book.id,
		serverId: downloadedFile.serverId,
	})

	const pageURL = useCallback(
		(page: number) => StumpStreamer.getPageURL(book.id, page) || '',
		[book.id],
	)

	const setIsReading = useReaderStore((state) => state.setIsReading)
	const setShowControls = useReaderStore((state) => state.setShowControls)
	useEffect(
		() => {
			setIsReading(true)
			return () => {
				setIsReading(false)
				setShowControls(false)
			}
		},
		// eslint-disable-next-line react-hooks/exhaustive-deps
		[],
	)

	if (extension?.match(EBOOK_EXTENSION)) {
		return (
			<ReadiumReader
				book={book}
				timer={timer}
				initialLocator={initialReadiumLocator}
				incognito={incognito}
				onLocationChanged={onLocationChanged}
				onReachedEnd={onReachedEnd}
				onBookmark={incognito ? undefined : createBookmark}
				onDeleteBookmark={deleteBookmark}
				onCreateAnnotation={incognito ? undefined : createAnnotation}
				onUpdateAnnotation={updateAnnotation}
				onDeleteAnnotation={deleteAnnotation}
				offlineUri={`${booksDirectory(downloadedFile.serverId)}/${downloadedFile.filename}`}
				serverId={downloadedFile.serverId}
			/>
		)
	} else if (extension?.match(ARCHIVE_EXTENSION)) {
		if (!isStreamerReady && streamerError) {
			return <ServerErrorBoundary error={streamerError} />
		}

		if (!isStreamerReady) return null

		return (
			<ImageBasedReader
				initialPage={incognito ? 1 : book.readProgress?.page || 1}
				incognito={incognito}
				book={book}
				pageURL={pageURL}
				onPageChanged={onPageChanged}
				timer={timer}
				resetTimer={resetTimer}
				serverId={downloadedFile.serverId}
			/>
		)
	} else if (extension?.match(PDF_EXTENSION)) {
		return (
			<PdfReader
				book={book}
				onPageChanged={onPageChanged}
				offlineUri={`${booksDirectory(downloadedFile.serverId)}/${downloadedFile.filename}`}
				initialPage={incognito ? 1 : book.readProgress?.page || 1}
				timer={timer}
				serverId={downloadedFile.serverId}
				incognito={incognito}
			/>
		)
	}

	return null
}

const buildBook = (
	downloadedFile: typeof downloadedFiles.$inferSelect,
	unsyncedProgress: typeof readProgress.$inferSelect | null,
	bookmarkRecords: (typeof bookmarksTable.$inferSelect)[] = [],
	annotationRecords: (typeof annotationsTable.$inferSelect)[] = [],
): ImageReaderBookRef => {
	const thumbnail = {
		// TODO: Don't assume JPG
		url: urlJoin(thumbnailsDirectory(downloadedFile.serverId), downloadedFile.id + '.jpg'),
	}

	const extension = downloadedFile.filename.split('.').pop() || ''

	let readProgress: ImageReaderBookRef['readProgress'] | undefined = unsyncedProgress
		? {
				__typename: 'ResumeReadingCursor',
				page: unsyncedProgress.page,
				elapsedSeconds: unsyncedProgress.elapsedSeconds ?? 0,
				percentageCompleted: unsyncedProgress.percentage,
			}
		: undefined

	const epubData = unsyncedProgress?.epubProgress
		? epubProgress.safeParse(unsyncedProgress.epubProgress)
		: null

	if (epubData?.success && readProgress) {
		readProgress = {
			...readProgress,
			locator: {
				__typename: 'ReadiumLocator',
				...epubData.data,
			},
		}
	}

	const bookmarks = bookmarkRecords.map((b) => ({
		__typename: 'Bookmark' as const,
		id: String(b.id),
		mediaId: b.bookId,
		previewContent: b.previewContent,
		locator: {
			chapterTitle: b.chapterTitle ?? '',
			href: b.href,
			locations: bookmarkLocations.safeParse(b.locations).data,
		},
		createdAt: b.createdAt.toISOString(),
	}))

	const annotations = annotationRecords
		.filter((a) => !a.deletedAt)
		.map((a) => {
			return {
				__typename: 'MediaAnnotationModel' as const,
				id: String(a.id),
				annotationText: a.annotationText,
				createdAt: a.createdAt.toISOString(),
				updatedAt: a.updatedAt.toISOString(),
				locator: annotationLocator.safeParse(a.locator).data,
			}
		})
		// Note: cast should be safe, too lazy to impl a guard, which ts was smarter sometimes
		.filter((a) => a.locator != null) as NonNullable<ImageReaderBookRef['ebook']>['annotations']

	return {
		__typename: 'Media',
		id: downloadedFile.id,
		extension,
		name: downloadedFile.bookName || downloadedFile.filename.replace(`.${extension}`, ''),
		nextInSeries: {
			nodes: [],
			__typename: 'PaginatedMediaResponse',
		},
		pages: downloadedFile.pages ?? 0,
		thumbnail,
		metadata: downloadedFile.bookMetadata as ImageReaderBookRef['metadata'] | undefined,
		readProgress,
		ebook: extension.match(EBOOK_EXTENSION)
			? {
					toc: epubToc.safeParse(downloadedFile.toc).data || [],
					spine: [],
					bookmarks,
					annotations,
				}
			: undefined,
	}
}
