import { BookImageScaling } from '@stump/client'
import { cn } from '@stump/components'
import { ReadingDirection, ReadingImageScaleFit } from '@stump/graphql'
import React, { forwardRef, useCallback, useMemo, useRef, useState, useEffect } from 'react'

import { EntityImage } from '@/components/entity'
import { useBookPreferences } from '@/scenes/book/reader/useBookPreferences'
import { publicUrl } from '@/utils/publicUrl'

import { ImagePageDimensionRef, useImageBaseReaderContext } from '../context'

type Props = {
	currentPage: number
	getPageUrl: (page: number) => string
	onPageClick: (e: React.MouseEvent) => void
	onPageDoubleClick: () => void
	isZoomed?: boolean
}

const PageSet = forwardRef<HTMLDivElement, Props>(
	({ currentPage, getPageUrl, onPageClick, onPageDoubleClick, isZoomed }, ref) => {
		const { setPageSize, book, pageSets } = useImageBaseReaderContext()
		const {
			bookPreferences: { imageScaling, brightness, readingDirection },
		} = useBookPreferences({ book })

		/**
		 * A memoized callback to set the dimensions of a given page
		 */
		const upsertDimensions = useCallback(
			(page: number, dimensions: ImagePageDimensionRef) => {
				setPageSize(page - 1, dimensions)
			},
			[setPageSize],
		)

		const currentSetIdx = useMemo(
			() => pageSets.findIndex((set) => set.includes(currentPage - 1)),
			[currentPage, pageSets],
		)
		const currentSet = pageSets[currentSetIdx] || [currentPage - 1]

		const nextSetIdx = currentSetIdx + (readingDirection === ReadingDirection.Ltr ? 1 : -1)
		const nextSet = pageSets[nextSetIdx] || []

		// When zoomed, clip overflow so the holder stays at screen size while the pan/zoom
		// scale() enlarges the view on the already-high-resolution image.
		const zoomedHolderStyle = isZoomed ? { overflow: 'hidden' } : {}

		return (
			<div
				ref={ref}
				className="flex h-full shrink-0 touch-none justify-center will-change-transform"
				style={{
					...styles[imageScaling.scaleToFit].imagesHolder,
					filter: `brightness(${brightness * 100}%)`,
					// The pan/zoom transform is applied about the center of the page
					transformOrigin: 'center center',
					touchAction: 'none',
					cursor: isZoomed ? 'grab' : 'default',
					...zoomedHolderStyle,
				}}
			>
				<div
					className={cn('relative flex w-full justify-center', {
						'gap-0 mx-auto flex-row': currentSet.length > 1,
					})}
				>
					{currentSet.map((idx) => (
						<Page
							key={`page-${idx + 1}`}
							page={idx + 1}
							getPageUrl={getPageUrl}
							onPageClick={onPageClick}
							onPageDoubleClick={onPageDoubleClick}
							upsertDimensions={upsertDimensions}
							imageScaling={imageScaling}
							isZoomed={isZoomed}
							style={styles[imageScaling.scaleToFit].image}
						/>
					))}
					{nextSet.map((idx) => (
						<Page
							key={`page-${idx + 1}`}
							page={idx + 1}
							getPageUrl={getPageUrl}
							onPageClick={() => {}}
							onPageDoubleClick={() => {}}
							upsertDimensions={() => {}}
							imageScaling={imageScaling}
							style={{
								position: 'fixed',
								maxWidth: 'max-content',
								maxHeight: '100%',
								zIndex: -1,
								opacity: 0,
							}}
						/>
					))}
				</div>
			</div>
		)
	},
)
PageSet.displayName = 'PageSet'

export default PageSet

type PageProps = Omit<Props, 'currentPage'> & {
	page: number
	upsertDimensions: (page: number, dimensions: ImagePageDimensionRef) => void
	imageScaling: BookImageScaling
	style?: React.CSSProperties
	isZoomed?: boolean
}

// TODO(readers): consider exporting/relocating and sharing with the continuous reader(s)
const _Page = ({
	page,
	getPageUrl,
	onPageClick,
	onPageDoubleClick,
	upsertDimensions,
	imageScaling: { scaleToFit },
	style,
	isZoomed,
}: PageProps) => {
	// When zoomed, remove max constraints and object-contain so the image renders at its
	// native resolution (already high via renderScale from server). The holder clips with
	// overflow: hidden and scale() pans over the full-res image. No double zoom.
	const zoomedStyle: React.CSSProperties = isZoomed
		? {
				maxWidth: 'none',
				maxHeight: 'none',
				height: 'auto',
				width: 'auto',
			}
		: {}

	const imageClassName = isZoomed ? 'z-30' : 'z-30 object-contain'

	/**
	 * Keeps the previous image displayed while the new one (e.g. higher quality after zoom)
	 * loads, avoiding a blank screen between render quality tiers.
	 */
	const [displaySrc, setDisplaySrc] = useState(getPageUrl(page))
	const prevSrcRef = useRef(getPageUrl(page))

	useEffect(() => {
		const newSrc = getPageUrl(page)
		if (newSrc === prevSrcRef.current) return

		const img = new Image()
		img.onload = () => {
			setDisplaySrc(newSrc)
			prevSrcRef.current = newSrc
		}
		img.src = newSrc

		return () => {
			img.onload = null
		}
	}, [page, getPageUrl])

	return (
		<EntityImage
			key={`page-${page}-scaled-${scaleToFit}`}
			className={imageClassName}
			style={{ touchAction: 'none', ...style, ...zoomedStyle }}
			draggable={false}
			src={displaySrc}
			onLoad={({ height, width }) => {
				upsertDimensions(page, {
					height,
					width,
					ratio: width / height,
				})
			}}
			onError={(err) => {
				// @ts-expect-error: is oke
				err.target.src = publicUrl('/assets/favicon.png')
			}}
			onClick={onPageClick}
			onDoubleClick={onPageDoubleClick}
		/>
	)
}
const Page = React.memo(_Page)

/**
 * Styles for the image and page set holder
 */
const styles = {
	[ReadingImageScaleFit.Auto]: {
		imagesHolder: {
			// no min width
			maxWidth: '100%',
			// no width
			// no min height
			height: '100vh',
		} as React.CSSProperties,

		image: {
			minWidth: '0%',
			maxWidth: '100%',
			minHeight: '0%',
			// no width
			maxHeight: '100%',
			height: '100%',
		} as React.CSSProperties,
	},

	[ReadingImageScaleFit.Height]: {
		imagesHolder: {
			minWidth: 'max-content',
			// no max width
			// no width
			// no min height
			height: '100vh',
		} as React.CSSProperties,

		image: {
			// no min width
			// no max width
			// no width
			// no min height
			// no max height
			height: '100%',
		} as React.CSSProperties,
	},

	[ReadingImageScaleFit.Width]: {
		imagesHolder: {
			// no min width
			// no max width
			width: '100vw',
			minHeight: '100vh',
			// no neight
		} as React.CSSProperties,

		image: {
			minWidth: '0%',
			maxWidth: '100%',
			width: '100%',
			minHeight: '0%',
			maxHeight: '100%',
			// no height
		} as React.CSSProperties,
	},

	[ReadingImageScaleFit.None]: {
		imagesHolder: {
			minWidth: 'max-content',
			// no max width
			// no width
			minHeight: '100vh',
			// no height
			alignItems: 'center', // add vertical alignment
		} as React.CSSProperties,

		image: {
			// no min width
			// no max width
			width: 'max-content',
			// no min height
			// no max height
			height: 'max-content',
		} as React.CSSProperties,
	},
}
