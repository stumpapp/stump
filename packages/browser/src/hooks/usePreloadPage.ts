import { useCallback, useEffect, useRef, useState } from 'react'

import { ImagePageDimensionRef } from '@/components/readers/imageBased/context'

type Params = {
	/**
	 * The pages to preload
	 */
	pages: number[]
	/**
	 * A function to build the url for a given page
	 */
	urlBuilder: (page: number) => string
	/**
	 * A callback to store the dimensions of a page after it has been preloaded
	 */
	onStoreDimensions?: (page: number, dimensions: ImagePageDimensionRef) => void
	/**
	 * Additional pages to preload at a higher quality, typically the currently displayed
	 * page(s) at a scaled (zoomed) quality so that they are sharp as soon as the user zooms
	 * in. When the reader displays a double page spread, both pages of the spread are
	 * preloaded here.
	 *
	 * These pages are preloaded *independently* of the other pages, so that they are never
	 * held back by them.
	 */
	scaledPages?: number[]
	/**
	 * A function to build the url for a scaled page. This should produce a url with a higher
	 * render quality than the one produced by `urlBuilder`.
	 */
	scaledUrlBuilder?: (page: number) => string
}
/**
 * A hook to preload a list of pages, provided a function to build the url for each page
 *
 * TODO: handle errors a bit better?
 */
export function usePreloadPage({
	pages,
	urlBuilder,
	onStoreDimensions,
	scaledPages,
	scaledUrlBuilder,
}: Params) {
	const [isPreloading, setIsPreloading] = useState(false)

	/**
	 * The pages which have already been preloaded, keyed by their url. Keying by url (rather
	 * than by page number) ensures that pages are re-preloaded when the url changes, e.g.
	 * when the requested render quality changes because the user has zoomed in.
	 */
	const preloadRef = useRef<Record<string, boolean>>({})

	/**
	 * Preload a single page by creating an image element and setting its src.
	 *
	 * @param page - The page being preloaded
	 * @param src - The url to load
	 * @param storeDimensions - Whether the dimensions of the image should be stored. This
	 * is disabled for scaled renders, since the natural dimensions of the page should
	 * always be preferred when laying out the reader.
	 */
	const preloadPage = useCallback(
		(page: number, src: string, storeDimensions: boolean) => {
			const image = new Image()
			return new Promise<void>((resolve, reject) => {
				image.src = src
				image.onload = () => {
					if (storeDimensions && image.width && image.height) {
						onStoreDimensions?.(page, {
							height: image.height,
							ratio: image.width / image.height,
							width: image.width,
						})
					}
					resolve()
				}
				image.onerror = (error) => reject(error)
			})
		},
		[onStoreDimensions],
	)

	/**
	 * This effect will attempt to preload all pages by creating an image element
	 * for each page and setting the src to the urlBuilder function.
	 *
	 * The `scaledPages` (if provided) are preloaded *independently* of the other pages, so
	 * that the pages the user is looking at are sharp as soon as they zoom in. They are
	 * never held back by the adjacent pages.
	 *
	 * It currently does not handle errors, but it could be extended to do so.
	 */
	useEffect(() => {
		const pageUrls = new Map(pages.map((page) => [page, urlBuilder(page)] as const))
		const filteredPages = pages.filter((page) => !preloadRef.current[pageUrls.get(page)!])

		const scaledUrls = new Map(
			(scaledPages ?? [])
				.map((page) => [page, scaledUrlBuilder ? scaledUrlBuilder(page) : undefined] as const)
				.filter(([, url]) => !!url),
		)
		const shouldPreloadScaled = [...scaledUrls.values()].some(
			(url) => url && !preloadRef.current[url!],
		)

		if (!filteredPages.length && !shouldPreloadScaled) return

		filteredPages.forEach((page) => {
			preloadRef.current[pageUrls.get(page)!] = true
		})
		for (const url of scaledUrls.values()) {
			if (url) {
				preloadRef.current[url] = true
			}
		}

		/**
		 * Preload the scaled pages at higher quality. This is done independently of the
		 * other pages so that the displayed page(s) are sharp as soon as the user zooms
		 * in, rather than waiting for the adjacent pages.
		 */
		const preloadScaledPages = async () => {
			await Promise.allSettled(
				[...scaledUrls.entries()].map(([page, url]) =>
					url ? preloadPage(page, url, false) : Promise.resolve(),
				),
			)
		}

		const preloadPages = async () => {
			setIsPreloading(true)

			const scaledPromise = preloadScaledPages()
			const pagesPromise = Promise.allSettled(
				filteredPages.map((page) => preloadPage(page, pageUrls.get(page)!, true)),
			)

			const [results] = await Promise.all([pagesPromise, scaledPromise])
			const errors = results.filter((result) => result.status === 'rejected')
			if (errors.length) {
				console.error(errors)
			}

			setIsPreloading(false)
		}

		preloadPages()
	}, [pages, urlBuilder, onStoreDimensions, scaledPages, scaledUrlBuilder, preloadPage])

	return { isPreloading }
}
