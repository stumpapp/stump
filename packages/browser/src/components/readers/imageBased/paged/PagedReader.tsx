import { renderScaleForZoom } from '@stump/sdk'
import clsx from 'clsx'
import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useHotkeys } from 'react-hotkeys-hook'
import { Hotkey } from 'react-hotkeys-hook/dist/types'
import { useMediaMatch, useWindowSize } from 'rooks'

import { useBookPreferences } from '@/scenes/book/reader/useBookPreferences'

import { useImageBaseReaderContext } from '../context'
import PageSet from './PageSet'
import { usePanZoom } from './usePanZoom'

const svgCursor = (svg: string, x: number, y: number) =>
	`url("data:image/svg+xml,${encodeURIComponent(svg)}") ${x} ${y}, pointer`

const LEFT_ARROW_CURSOR = svgCursor(
	`<svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 28 28"><path d="M18 5 L8 14 L18 23 Z" fill="white" stroke="black" stroke-width="2.5" stroke-linejoin="round"/></svg>`,
	8,
	14,
)

const RIGHT_ARROW_CURSOR = svgCursor(
	`<svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 28 28"><path d="M10 5 L20 14 L10 23 Z" fill="white" stroke="black" stroke-width="2.5" stroke-linejoin="round"/></svg>`,
	20,
	14,
)

export type PagedReaderProps = {
	/** The current page which the reader should render */
	currentPage: number
	/** A callback that is called in order to change the page */
	onPageChange: (page: number) => void
}

function PagedReader({ currentPage, onPageChange }: PagedReaderProps) {
	const { pageSets, book, getPageUrl, setRenderScale } = useImageBaseReaderContext()
	const {
		bookPreferences: { tapSidesToNavigate, panzoomWithoutCtrl, doubleTapZoom },
		settings: { showToolBar },
		setSettings,
	} = useBookPreferences({ book })

	const { innerWidth } = useWindowSize()

	const isMobile = useMediaMatch('(max-width: 768px)')

	const pageSetRef = useRef<HTMLDivElement | null>(null)
	const viewportRef = useRef<HTMLDivElement | null>(null)
	const toolbarToggleTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null)

	const [pageSetWidth, setPageSetWidth] = useState(0)
	useEffect(() => {
		const pageSetElement = pageSetRef.current
		if (!pageSetElement) return

		const resizeObserver = new ResizeObserver((entries) => {
			if (!entries[0]) return
			const newWidth = entries[0].contentRect.width
			setPageSetWidth(newWidth)
		})
		resizeObserver.observe(pageSetElement)
		return () => {
			resizeObserver.disconnect()
		}
	}, [])

	/**
	 * Pan & zoom for the page set. Double tapping zooms in on the tapped point, and double
	 * tapping while zoomed in returns the page to its "fit to screen" state.
	 */
	const {
		reset: resetPanZoom,
		consumeDidPan,
		edges,
		isZoomed,
		scale,
	} = usePanZoom({
		targetRef: pageSetRef,
		viewportRef,
		doubleTapScale: doubleTapZoom ?? 0,
		requireModifier: !panzoomWithoutCtrl,
	})

	/**
	 * Whether the page-change zones should be actionable. When the content is zoomed in,
	 * the zones are completely disabled: the user must unzoom first before being able to
	 * change page. Zoomed image edges do not align with screen edges, so screen-edge based
	 * zones would be wrong.
	 */
	const canChangeLeft = !isZoomed || edges.left
	const canChangeRight = !isZoomed || edges.right

	/**
	 * Request a higher quality render when the user zooms in, so that the page image stays
	 * sharp instead of being blurry.
	 *
	 * The zoom level is bucketed into discrete quality tiers to avoid requesting a new
	 * render for every step of a pinch gesture.
	 */
	const targetRenderScale = useMemo(() => renderScaleForZoom(scale), [scale])
	useEffect(() => {
		setRenderScale(targetRenderScale)
	}, [setRenderScale, targetRenderScale])

	/**
	 * Reset the zoom whenever the page changes, since the new page has different dimensions
	 */
	useEffect(() => {
		resetPanZoom()
	}, [currentPage, resetPanZoom])

	/**
	 * Record previous scroll position to restore if backtracked within 3 seconds
	 */
	const scrollPositionMap = useRef(new Map<number, { scrollTop: number; timestamp: number }>())

	/**
	 * The pages currently being displayed (the current set).
	 */
	const currentSetIdx = useMemo(
		() => pageSets.findIndex((set) => set.includes(currentPage - 1)),
		[currentPage, pageSets],
	)

	useEffect(() => {
		const scrollElement = pageSetRef.current?.parentElement?.parentElement?.parentElement
		const storedScrollState = scrollPositionMap.current.get(currentSetIdx)
		let scrollTop = 0
		if (storedScrollState && Date.now() - storedScrollState.timestamp < 3000) {
			scrollTop = storedScrollState.scrollTop
		}
		scrollElement?.scrollTo({ top: scrollTop, behavior: 'smooth' })
	}, [currentSetIdx])

	/**
	 * If the image parts are collective >= 86% of the screen width, we want to fix the side navigation
	 */
	const fixSideNavigation = useMemo(() => {
		return (!!innerWidth && pageSetWidth >= innerWidth * 0.86) || isMobile
	}, [pageSetWidth, innerWidth, isMobile])

	/**
	 * A callback to actually change the page. This should not be called directly, but rather
	 * through the `handleLeftwardPageChange` and `handleRightwardPageChange` callbacks to
	 * ensure that the reading direction is respected.
	 *
	 * @param newPage The new page to navigate to (1-indexed)
	 */
	const doChangePage = useCallback(
		(newPage: number) => {
			const scrollElement = pageSetRef.current?.parentElement?.parentElement?.parentElement
			const scrollTop = scrollElement?.scrollTop ?? 0
			scrollPositionMap.current.set(currentSetIdx, { scrollTop: scrollTop, timestamp: Date.now() })

			if (newPage <= book.pages && newPage > 0) {
				// Reset the zoom before navigating, so that the new page is shown at its
				// "fit to screen" size rather than inheriting the previous zoom level.
				resetPanZoom()
				onPageChange(newPage)
			}
		},
		[book.pages, onPageChange, currentSetIdx, resetPanZoom],
	)

	/**
	 * A callback to change the page to the left. This will respect the reading direction
	 * and the double spread setting.
	 */
	const handleLeftwardPageChange = useCallback(() => {
		const nextSetIdx = currentSetIdx - 1
		const nextSet = pageSets[nextSetIdx]
		const endOfNextSet = nextSet?.at(-1)

		if (!nextSet || endOfNextSet == null || consumeDidPan()) {
			return
		}

		if (nextSetIdx >= 0 && nextSetIdx < pageSets.length) {
			doChangePage(endOfNextSet + 1)
		}
	}, [doChangePage, currentSetIdx, pageSets])

	/**
	 * A callback to change the page to the right. This will respect the reading direction
	 * and the double spread setting.
	 */
	const handleRightwardPageChange = useCallback(() => {
		const nextSetIdx = currentSetIdx + 1
		const nextSet = pageSets[nextSetIdx]
		const startOfNextSet = nextSet?.at(0)

		if (!nextSet || startOfNextSet == null || consumeDidPan()) {
			return
		}

		if (nextSetIdx >= 0 && nextSetIdx < pageSets.length) {
			doChangePage(startOfNextSet + 1)
		}
	}, [doChangePage, currentSetIdx, pageSets])

	/**
	 * A callback handler for changing the page or toggling the toolbar visibility via
	 * keyboard shortcuts.
	 */
	const hotKeyHandler = useCallback(
		(hotkey: Hotkey) => {
			const targetKey = hotkey.keys?.at(0)
			switch (targetKey) {
				case 'right':
				case 'd':
					handleRightwardPageChange()
					break
				case 'left':
				case 'a':
					handleLeftwardPageChange()
					break
				case 'space':
					setSettings({
						showToolBar: !showToolBar,
					})
					break
				case 'escape':
					setSettings({
						showToolBar: false,
					})
					break
				default:
					break
			}
		},
		[setSettings, showToolBar, handleRightwardPageChange, handleLeftwardPageChange],
	)
	/**
	 * Register the hotkeys for the reader component
	 */
	useHotkeys('right, left, a, d, space, escape', (_, handler) => hotKeyHandler(handler))

	return (
		<div className="relative m-auto flex w-screen justify-center">
			{!showToolBar && tapSidesToNavigate && (
				<SideBarControl
					disabled={isZoomed || !canChangeLeft}
					fixed={fixSideNavigation}
					position="left"
					cursor={LEFT_ARROW_CURSOR}
					onClick={() => handleLeftwardPageChange()}
				/>
			)}

			<PageSet
				ref={pageSetRef}
				currentPage={currentPage}
				getPageUrl={getPageUrl}
				isZoomed={isZoomed}
				onPageClick={() => {
					if (consumeDidPan()) return
					// If double-tap zoom is disabled, toggle immediately (no delay)
					// If enabled, defer to allow double-click to cancel
					const delay = doubleTapZoom && doubleTapZoom > 0 ? 300 : 0
					if (delay === 0) {
						setSettings({ showToolBar: !showToolBar })
					} else {
						if (toolbarToggleTimeoutRef.current) {
							clearTimeout(toolbarToggleTimeoutRef.current)
						}
						toolbarToggleTimeoutRef.current = setTimeout(() => {
							if (!consumeDidPan()) {
								setSettings({ showToolBar: !showToolBar })
							}
							toolbarToggleTimeoutRef.current = null
						}, delay)
					}
				}}
				onPageDoubleClick={() => {
					if (consumeDidPan()) return
					// Cancel toolbar toggle on double-click
					if (toolbarToggleTimeoutRef.current) {
						clearTimeout(toolbarToggleTimeoutRef.current)
						toolbarToggleTimeoutRef.current = null
					}
				}}
			/>

			{!showToolBar && tapSidesToNavigate && (
				<SideBarControl
					disabled={isZoomed || !canChangeRight}
					fixed={fixSideNavigation}
					position="right"
					cursor={RIGHT_ARROW_CURSOR}
					onClick={() => handleRightwardPageChange()}
				/>
			)}
		</div>
	)
}

type SideBarControlProps = {
	/** A callback that is called when the sidebar is clicked */
	onClick: () => void
	/** The position of the sidebar control */
	position: 'left' | 'right'
	/** Whether the sidebar should be fixed to the screen */
	fixed: boolean
	/** Optional cursor override */
	cursor?: string
	/**
	 * Whether the control is disabled. When disabled, the control does not capture any
	 * pointer events, so that the underlying content (e.g. a zoomed page) can be
	 * interacted with instead.
	 */
	disabled?: boolean
}

/**
 * A component that renders an invisible div on either the left or right side of the screen that, when
 * clicked, will call the onClick callback. This is used in the `PagedReader` component for
 * navigating to the next/previous page.
 */
function SideBarControl({ onClick, position, fixed, cursor, disabled }: SideBarControlProps) {
	return (
		<div
			className={clsx(
				'z-50 h-full shrink-0 border border-transparent transition-all duration-300',
				'active:border-border active:bg-muted/50',
				fixed ? 'absolute w-[10%]' : 'relative mx-[-3%] flex flex-1 grow',
				{ 'right-0': position === 'right' },
				{ 'left-0': position === 'left' },
			)}
			onClick={onClick}
			style={{
				// When disabled, the control must not swallow pointer events, otherwise it
				// would sit on top of the zoomed content and prevent panning it. The
				// cursor is reset as well so that it does not advertise an action which
				// cannot be performed.
				cursor: disabled ? 'inherit' : (cursor ?? 'inherit'),
				pointerEvents: disabled ? 'none' : undefined,
			}}
		/>
	)
}

export default memo(PagedReader)
