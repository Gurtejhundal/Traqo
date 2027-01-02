import { useEffect, useLayoutEffect, useRef } from 'react'
import { createPillState, nearestItemIndex, stepPill } from './magneticPill'

// Single persistent, dual-edge spring pill shared across nav links, tabs, and segmented controls.
// Supports rapid interruptible reversals and pointer drag-to-scrub between items.
export function useSlidingIndicator(activeKey) {
    const ref = useRef(null)
    const stateRef = useRef(null)
    const rafRef = useRef(0)
    const lastTimeRef = useRef(0)
    const draggingRef = useRef(false)

    const paint = (container, left, right, top, height, opacity = 1) => {
        container.style.setProperty('--pill-x', `${left}px`)
        container.style.setProperty('--pill-y', `${top}px`)
        container.style.setProperty('--pill-w', `${Math.max(0, right - left)}px`)
        container.style.setProperty('--pill-h', `${height}px`)
        container.style.setProperty('--pill-opacity', String(opacity))
    }

    const animate = (container, top, height) => {
        if (rafRef.current) return
        lastTimeRef.current = performance.now()
        const tick = (now) => {
            const s = stateRef.current
            if (!s) { rafRef.current = 0; return }
            const { next, settled } = stepPill(s, (now - lastTimeRef.current) / 1000)
            lastTimeRef.current = now
            stateRef.current = next
            paint(container, next.left, next.right, top, height, 1)
            if (settled) {
                rafRef.current = 0
                return
            }
            rafRef.current = window.requestAnimationFrame(tick)
        }
        rafRef.current = window.requestAnimationFrame(tick)
    }

    useLayoutEffect(() => {
        const container = ref.current
        if (!container || draggingRef.current) return
        const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches

        const sync = (instant = false) => {
            const active = container.querySelector('.active')
            if (!active) {
                container.style.setProperty('--pill-opacity', '0')
                return
            }
            const tLeft = active.offsetLeft
            const tRight = active.offsetLeft + active.offsetWidth
            const tTop = active.offsetTop
            const tHeight = active.offsetHeight

            if (!stateRef.current || instant || prefersReduced) {
                if (rafRef.current) { window.cancelAnimationFrame(rafRef.current); rafRef.current = 0 }
                stateRef.current = createPillState(tLeft, tRight)
                paint(container, tLeft, tRight, tTop, tHeight, 1)
                container.setAttribute('data-pill-ready', 'true')
                return
            }

            stateRef.current.targetLeft = tLeft
            stateRef.current.targetRight = tRight
            animate(container, tTop, tHeight)
        }

        sync(false)
        const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(() => sync(true)) : null
        ro?.observe(container)
        return () => ro?.disconnect()
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [activeKey])

    useEffect(() => {
        const container = ref.current
        if (!container) return
        let pointerId = null
        let startX = 0
        let lastX = 0
        let lastT = 0
        let velocity = 0
        let dragged = false
        let suppressClick = false
        let items = []
        let rect = null
        let top = 0
        let height = 0

        const onPointerDown = (event) => {
            if (!event.isPrimary || event.button !== 0) return
            items = Array.from(container.querySelectorAll('a, button:not(:disabled)'))
            if (items.length < 2) return
            const active = container.querySelector('.active') || items[0]
            rect = container.getBoundingClientRect()
            top = active.offsetTop
            height = active.offsetHeight
            pointerId = event.pointerId
            startX = event.clientX
            lastX = event.clientX
            lastT = event.timeStamp
            velocity = 0
            dragged = false
        }

        const onPointerMove = (event) => {
            if (pointerId === null || event.pointerId !== pointerId || !rect) return
            const dx = event.clientX - startX
            if (!dragged && Math.abs(dx) < 6) return
            const dt = Math.max(1, event.timeStamp - lastT)
            velocity = ((event.clientX - lastX) / dt) * 1000
            lastX = event.clientX
            lastT = event.timeStamp
            if (!dragged) {
                dragged = true
                draggingRef.current = true
                container.setAttribute('data-pill-dragging', 'true')
            }
            const localX = event.clientX - rect.left
            const centers = items.map(el => el.offsetLeft + el.offsetWidth / 2)
            const idx = nearestItemIndex(localX, centers)
            const target = items[idx]
            if (!target) return
            const magnetCenter = target.offsetLeft + target.offsetWidth / 2
            const blended = localX * 0.28 + magnetCenter * 0.72
            const half = target.offsetWidth / 2
            if (!stateRef.current) stateRef.current = createPillState(target.offsetLeft, target.offsetLeft + target.offsetWidth)
            stateRef.current.targetLeft = blended - half
            stateRef.current.targetRight = blended + half
            animate(container, top, height)
        }

        const onPointerEnd = (event) => {
            if (pointerId === null || event.pointerId !== pointerId) return
            const wasDragged = dragged
            pointerId = null
            dragged = false
            draggingRef.current = false
            container.removeAttribute('data-pill-dragging')
            if (!wasDragged || !rect) return
            const projected = (event.clientX - rect.left) + (event.type === 'pointerup' ? velocity * 0.08 : 0)
            const centers = items.map(el => el.offsetLeft + el.offsetWidth / 2)
            const committed = container.querySelector('.active')
            const target = event.type === 'pointerup' ? items[nearestItemIndex(projected, centers)] : committed
            if (target) {
                if (stateRef.current) {
                    stateRef.current.targetLeft = target.offsetLeft
                    stateRef.current.targetRight = target.offsetLeft + target.offsetWidth
                    animate(container, top, height)
                }
                if (event.type === 'pointerup' && !target.classList.contains('active')) {
                    suppressClick = true
                    target.click()
                    suppressClick = false
                }
            }
        }

        const onClickCapture = (event) => {
            if (!suppressClick) return
            event.preventDefault()
            event.stopPropagation()
        }

        const mq = window.matchMedia?.('(prefers-reduced-motion: reduce)')
        const onMotionChange = () => {
            if (!mq.matches || !stateRef.current) return
            if (rafRef.current) { window.cancelAnimationFrame(rafRef.current); rafRef.current = 0 }
            const active = container.querySelector('.active')
            if (!active) return
            stateRef.current = createPillState(active.offsetLeft, active.offsetLeft + active.offsetWidth)
            paint(container, active.offsetLeft, active.offsetLeft + active.offsetWidth, active.offsetTop, active.offsetHeight, 1)
        }

        container.addEventListener('pointerdown', onPointerDown)
        container.addEventListener('click', onClickCapture, true)
        window.addEventListener('pointermove', onPointerMove)
        window.addEventListener('pointerup', onPointerEnd)
        window.addEventListener('pointercancel', onPointerEnd)
        mq?.addEventListener?.('change', onMotionChange)
        return () => {
            if (rafRef.current) { window.cancelAnimationFrame(rafRef.current); rafRef.current = 0 }
            container.removeEventListener('pointerdown', onPointerDown)
            container.removeEventListener('click', onClickCapture, true)
            window.removeEventListener('pointermove', onPointerMove)
            window.removeEventListener('pointerup', onPointerEnd)
            window.removeEventListener('pointercancel', onPointerEnd)
            mq?.removeEventListener?.('change', onMotionChange)
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [])

    return ref
}
