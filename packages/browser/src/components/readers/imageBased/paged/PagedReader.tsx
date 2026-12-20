import Panzoom from '@panzoom/panzoom'
import { renderScaleForZoom } from '@stump/sdk'
import clsx from 'clsx'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { useHotkeys } from 'react-hotkeys-hook'
import { Hotkey } from 'react-hotkeys-hook/dist/types'
import { useMediaMatch, useWindowSize } from 'rooks'

import { useBookPreferences } from '@/scenes/book/reader/useBookPreferences'

import { useImageBaseReaderContext } from '../context'
import PageSet from './PageSet'

const ZOOM_EPSILON = 0.1
const TOOLBAR_TOGGLE_DELAY = 400

export type PagedReaderProps = {
	/** The current page which the reader should render */
	currentPage: number
	/** A callback that is called in order to change the page */
	onPageChange: (page: number) => void
}

/**
 * A reader component for image-based media. Images are displayed one at a time,
 * however preloading is done to reduce wait times for consecutive pages.
 *
 * Note: This component lacks animations between pages. The `AnimatedPagedReader` component
 * will have animations between pages, but is currently a WIP
 */
function PagedReader({ currentPage, onPageChange }: PagedReaderProps) {
	const { pageSets, book, getPageUrl, setRenderScale } = useImageBaseReaderContext()
	const {
		bookPreferences: {
			tapSidesToNavigate,

			panzoomWithoutCtrl,
			doubleTapZoom,
		},
		settings: { showToolBar },
		setSettings,
	} = useBookPreferences({ book })

	const { innerWidth } = useWindowSize()

	const isMobile = useMediaMatch('(max-width: 768px)')

	const pageSetRef = useRef<HTMLDivElement | null>(null)
	const panzoomRef = useRef<ReturnType<typeof Panzoom> | null>(null)
	const toolbarToggleTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null)

	/**
	 * Whether the user has panned (as opposed to tapped) since the last check. Used to
	 * suppress the click handler which toggles the toolbar.
	 */
	const panningDetected = useRef(false)

	/**
	 * Current zoom level, tracked in a ref (not React state) so that panning/zooming does
	 * not cause re-renders. Only the bucketed render scale is pushed to React state.
	 */
	const scaleRef = useRef(1)
	const lastRenderScaleRef = useRef<number | undefined>(undefined)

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

	const [isZoomed, setIsZoomed] = useState(false)

	useEffect(() => {
		const pageSetElement = pageSetRef.current
		if (!pageSetElement) return

		const parentElement = pageSetElement.parentElement
		if (!parentElement) return

		/**
		 * Track the current zoom level. When the bucketed render scale changes, request a
		 * higher quality render from the server so the page stays sharp when zoomed in.
		 */
		const handleChange = (event: Event) => {
			const s = (event as CustomEvent<{ scale: number }>).detail.scale
			scaleRef.current = s
			setIsZoomed(Math.abs(s - 1) > ZOOM_EPSILON)
			const nextRenderScale = renderScaleForZoom(s)
			if (nextRenderScale !== lastRenderScaleRef.current) {
				lastRenderScaleRef.current = nextRenderScale
				setRenderScale(nextRenderScale)
			}
		}

		/**
		 * Wheel zooming. Gated behind ctrl/cmd unless the user opted out (panzoomWithoutCtrl).
		 */
		const handleWheel = (event: WheelEvent) => {
			if (event.ctrlKey || panzoomWithoutCtrl) {
				event.preventDefault()
				panzoomRef.current?.zoomWithWheel(event)
			}
		}

		// Check panning vs clicking
		let startX = 0
		let startY = 0
		const handlePointerDown = (event: PointerEvent) => {
			if (event.button === 2) return

			startX = event.clientX
			startY = event.clientY

			const isSidebarClicked = !!(event.target as HTMLElement).closest('.z-50')

			if (!isSidebarClicked) {
				panzoomRef.current?.handleDown(event)
				parentElement.style.cursor = 'move'
				pageSetElement.style.cursor = 'move'
				event.preventDefault()
			}
		}
		const handlePointerUp = (event: PointerEvent) => {
			const deltaX = event.clientX - startX
			const deltaY = event.clientY - startY
			panzoomRef.current?.handleUp(event)
			parentElement.style.cursor = 'default'
			pageSetElement.style.cursor = 'default'
			panningDetected.current = Math.abs(deltaX) > 2 || Math.abs(deltaY) > 2
			setTimeout(() => {
				panningDetected.current = false
			}, 100)
		}
		const handleMove = (event: PointerEvent) => {
			panzoomRef.current?.handleMove(event)
		}

		/**
		 * Double tap: zoom in on the tapped point, or return to fit-to-screen when already
		 * zoomed in. Also cancels any pending toolbar toggle from a preceding single click.
		 */
		const zoomLevel = doubleTapZoom ?? 0
		const handleDoubleClick = (event: MouseEvent) => {
			if (zoomLevel === 0) return
			if (event.defaultPrevented) return

			event.preventDefault()

			// Cancel any pending single-click toolbar toggle
			if (toolbarToggleTimeoutRef.current) {
				clearTimeout(toolbarToggleTimeoutRef.current)
				toolbarToggleTimeoutRef.current = null
			}

			const currentScale = panzoomRef.current?.getScale() ?? 1
			const zoomed = Math.abs(currentScale - 1) > ZOOM_EPSILON
			if (zoomed) {
				panzoomRef.current?.reset({ animate: false })
			} else {
				panzoomRef.current?.zoomToPoint(
					zoomLevel,
					{ clientX: event.clientX, clientY: event.clientY },
					{ animate: false },
				)
			}
		}

		/**
		 * A function that manually calculates the correct panzoom origin due to the default origin X value being wrong
		 *
		 * Because we do not set pageSet imagesHolder to use w-full (for SideBarControl to expand up to the pageSet), then
		 * for some reason '50%' from the left is marked as where this is: pageSetWidth / 2 to the left of the right side of the viewport.
		 *
		 * But the real center is at the center of the viewport so we must do the origin calculation with respect to this weird coordinate system.
		 *
		 * Hence we:
		 * 1. Calculate the stretch factor required -> viewportWidth / pageSetWidth
		 * 2. Calculate the fraction it is from the right side of the viewport -> 50% * viewportWidth / pageSetWidth
		 * 3. Calculate the fraction it is from the left side of the viewport -> 1 - 50% * viewportWidth / pageSetWidth
		 * 4. Convert to a percentage
		 */
		const panzoomOriginCalculation = () => {
			const viewportWidth = window.innerWidth
			const xOrigin = (1 - viewportWidth / (2 * pageSetWidth)) * 100
			const origin = `${xOrigin}% 50%`
			return origin
		}

		const createPanzoom = () => {
			if (panzoomRef.current) {
				panzoomRef.current.destroy()
			}

			/**
			 * Pan & zoom for the page set. `maxScale: 4` allows the double-tap
			 * zoom levels (2x, 2.5x, 3x, 4x) without being clamped down to 2.5x
			 * immediately after zooming. The default '50% 50%' transform origin
			 * is correct here (pageSet holder is centered by the flex layout).
			 * No manual origin calculation, which would clamp the content to the
			 * right edge when pageSetWidth is 0 on first render.
			 */
			const pz = Panzoom(pageSetElement, {
				noBind: true,
				cursor: 'default',
				minScale: 0.8,
				maxScale: 2.5,
				origin: panzoomOriginCalculation(),
				//contain: 'outside',
			})
			panzoomRef.current = pz

			pageSetElement.addEventListener('panzoomchange', handleChange as EventListener)
			pageSetElement.addEventListener('panzoomreset', handleChange as EventListener)
			pageSetElement.addEventListener('dblclick', handleDoubleClick)
		}

		createPanzoom()

		parentElement.addEventListener('wheel', handleWheel)
		parentElement.addEventListener('pointerdown', handlePointerDown)
		document.addEventListener('pointermove', handleMove)
		document.addEventListener('pointerup', handlePointerUp)
		window.addEventListener('resize', createPanzoom)

		return () => {
			panzoomRef.current?.destroy()
			pageSetElement.removeEventListener('panzoomchange', handleChange as EventListener)
			pageSetElement.removeEventListener('panzoomreset', handleChange as EventListener)
			pageSetElement.removeEventListener('dblclick', handleDoubleClick)
			parentElement.removeEventListener('wheel', handleWheel)
			parentElement.removeEventListener('pointerdown', handlePointerDown)
			document.removeEventListener('pointermove', handleMove)
			document.removeEventListener('pointerup', handlePointerUp)
			window.removeEventListener('resize', createPanzoom)
		}
	}, [currentPage, panzoomWithoutCtrl, doubleTapZoom, setRenderScale])

	/**
	 * Reset the zoom whenever the page changes, since the new page has different dimensions
	 */
	const resetPanZoom = useCallback(() => {
		panzoomRef.current?.reset({ animate: false })
	}, [])

	const currentSetIdx = useMemo(
		() => pageSets.findIndex((set) => set.includes(currentPage - 1)),
		[currentPage, pageSets],
	)

	/**
	 * If the image parts are collective >= 86% of the screen width, we want to fix the side navigation
	 */
	const fixSideNavigation = useMemo(() => {
		return (!!innerWidth && pageSetWidth >= innerWidth * 0.86) || isMobile
	}, [pageSetWidth, innerWidth, isMobile])

	/**
	 * Record previous scroll position to restore if backtracked within 3 seconds
	 */
	const scrollPositionMap = useRef(new Map<number, { scrollTop: number; timestamp: number }>())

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
	 * A callback to actually change the page. This should not be called directly, but rather
	 * through `handleLeftwardPageChange` and `handleRightwardPageChange` callbacks to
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

		if (!nextSet || endOfNextSet == null || panningDetected.current) {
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

		if (!nextSet || startOfNextSet == null || panningDetected.current) {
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

	/**
	 * When the content is zoomed in, the side navigation zones are disabled: the user must
	 * unzoom first before being able to change page.
	 */
	const canChangeLeft = !isZoomed
	const canChangeRight = !isZoomed

	return (
		<div className="relative m-auto flex w-screen justify-center">
			{!showToolBar && tapSidesToNavigate && (
				<SideBarControl
					disabled={!canChangeLeft}
					fixed={fixSideNavigation}
					position="left"
					onClick={() => handleLeftwardPageChange()}
				/>
			)}

			<PageSet
				ref={pageSetRef}
				currentPage={currentPage}
				getPageUrl={getPageUrl}
				isZoomed={isZoomed}
				onPageClick={() => {
					if (panningDetected.current) return

					// If double-tap zoom is disabled, toggle immediately (no delay)
					// If enabled, defer to allow double-click to cancel
					const zoomLevel = doubleTapZoom ?? 0
					if (zoomLevel === 0) {
						setSettings({ showToolBar: !showToolBar })
					} else {
						if (toolbarToggleTimeoutRef.current) {
							clearTimeout(toolbarToggleTimeoutRef.current)
						}
						toolbarToggleTimeoutRef.current = setTimeout(() => {
							if (!panningDetected.current) {
								setSettings({ showToolBar: !showToolBar })
							}
							toolbarToggleTimeoutRef.current = null
						}, TOOLBAR_TOGGLE_DELAY)
					}
				}}
				onPageDoubleClick={() => {
					// Cancel toolbar toggle on double-click
					if (toolbarToggleTimeoutRef.current) {
						clearTimeout(toolbarToggleTimeoutRef.current)
						toolbarToggleTimeoutRef.current = null
					}
				}}
			/>

			{!showToolBar && tapSidesToNavigate && (
				<SideBarControl
					disabled={!canChangeRight}
					fixed={fixSideNavigation}
					position="right"
					onClick={() => handleRightwardPageChange()}
				/>
			)}
		</div>
	)
}

function cursorFromIcon(Icon: React.ComponentType<{ className?: string }>): string {
	const svg = renderToStaticMarkup(
		<Icon color="white" strokeWidth={4} style={{ filter: 'drop-shadow(0 0 2px black)' }} />,
	)
	const encoded = encodeURIComponent(svg)
	return `url('data:image/svg+xml;utf8,${encoded}') 16 16, auto`
}

const CURSOR_LEFT = cursorFromIcon(ChevronLeft)
const CURSOR_RIGHT = cursorFromIcon(ChevronRight)

type SideBarControlProps = {
	/** A callback that is called when the sidebar is clicked */
	onClick: () => void
	/** The position of the sidebar control */
	position: 'left' | 'right'
	/** Whether the sidebar should be fixed to the screen */
	fixed: boolean
	/** Whether the control is disabled (e.g. when zoomed in) */
	disabled?: boolean
}

/**
 * A component that renders an invisible div on either the left or right side of the screen that, when
 * clicked, will call the onClick callback. This is used in the `PagedReader` component for
 * navigating to the next/previous page.
 */
function SideBarControl({ onClick, position, fixed, disabled }: SideBarControlProps) {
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
				pointerEvents: disabled ? 'none' : undefined,
				cursor: position === 'left' ? CURSOR_LEFT : CURSOR_RIGHT,
			}}
		/>
	)
}

export default memo(PagedReader)
