import { useEffect, useRef } from 'react'

/**
 * Returns the previous value of a variable.
 */
export function usePrevious<T>(value: T) {
	const ref = useRef<T>(undefined as unknown as T)
	useEffect(() => {
		ref.current = value
	})
	// oxlint-disable-next-line react/refs
	return ref.current
}
