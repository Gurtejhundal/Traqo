import { GripVertical } from 'lucide-react'
import { useEffect, useRef } from 'react'
import { haptic } from '../utils/haptic'

export default function TaskGrip({ task, tasks, disabled, move }) {
    const drag = useRef(null)
    const latest = useRef({ task, tasks, move })
    useEffect(() => { latest.current = { task, tasks, move } }, [task, tasks, move])

    function clearRowStyles(rows) {
        for (const item of rows) {
            item.classList.remove('drag-source', 'drag-sibling', 'drop-before', 'drop-after')
            item.style.transform = ''
            item.style.zIndex = ''
        }
    }

    function applyLayout(state, clientY) {
        const { rows, originIndex, rowHeight, mids, startY, startScroll } = state
        const scrollDelta = window.scrollY - startScroll
        const dy = clientY - startY + scrollDelta
        const pointerY = clientY + scrollDelta

        let targetIndex = originIndex
        for (let i = 0; i < mids.length; i++) {
            if (pointerY > mids[i]) targetIndex = i
        }
        if (pointerY < mids[0]) targetIndex = 0

        state.targetIndex = targetIndex
        for (let i = 0; i < rows.length; i++) {
            const item = rows[i]
            if (i === originIndex) {
                item.style.transform = `translate3d(0, ${dy}px, 0) scale(1.015)`
                item.style.zIndex = '4'
            } else {
                let shift = 0
                if (originIndex < targetIndex && i > originIndex && i <= targetIndex) shift = -rowHeight
                else if (originIndex > targetIndex && i >= targetIndex && i < originIndex) shift = rowHeight
                item.style.transform = shift ? `translate3d(0, ${shift}px, 0)` : ''
            }
        }
    }

    function cleanupListeners(state) {
        window.removeEventListener('pointermove', state.onMove)
        window.removeEventListener('pointerup', state.onEnd)
        window.removeEventListener('pointercancel', state.onEnd)
    }

    useEffect(() => () => {
        if (!drag.current) return
        const state = drag.current
        drag.current = null
        if (state.raf) window.cancelAnimationFrame(state.raf)
        cleanupListeners(state)
        clearRowStyles(state.rows)
    }, [])

    function start(event) {
        if (!event.isPrimary || event.button !== 0 || drag.current) return
        event.preventDefault()
        const handle = event.currentTarget
        const row = handle.closest('.task-item')
        const rows = Array.from(row.parentElement.querySelectorAll(':scope > .task-item'))
        const originIndex = rows.indexOf(row)
        const startScroll = window.scrollY
        const rects = rows.map(item => item.getBoundingClientRect())
        const mids = rects.map(rect => rect.top + startScroll + rect.height / 2)
        const rowHeight = rects[originIndex].height
        const state = {
            pointer: event.pointerId,
            rows,
            originIndex,
            targetIndex: originIndex,
            rowHeight,
            mids,
            startY: event.clientY,
            startScroll,
            active: false,
            raf: 0,
            lastY: event.clientY,
            onMove: null,
            onEnd: null,
        }
        state.onMove = (moveEvent) => {
            if (drag.current !== state || moveEvent.pointerId !== state.pointer) return
            const y = moveEvent.clientY
            state.lastY = y
            if (!state.active && Math.abs(y - state.startY) < 4) return
            if (!state.active) {
                state.active = true
                state.rows[state.originIndex].classList.add('drag-source')
                state.rows.forEach((item, i) => {
                    if (i !== state.originIndex) item.classList.add('drag-sibling')
                })
            }
            if (y < 64 || y > window.innerHeight - 48) window.scrollBy(0, y < 64 ? -12 : 12)
            if (!state.raf) {
                state.raf = window.requestAnimationFrame(() => {
                    state.raf = 0
                    if (drag.current === state) applyLayout(state, state.lastY)
                })
            }
        }
        state.onEnd = (endEvent) => {
            if (drag.current !== state || endEvent.pointerId !== state.pointer) return
            drag.current = null
            if (state.raf) window.cancelAnimationFrame(state.raf)
            cleanupListeners(state)
            const active = state.active || Math.abs(endEvent.clientY - state.startY) >= 4
            if (active) applyLayout(state, endEvent.clientY)
            const target = active ? state.targetIndex : state.originIndex
            clearRowStyles(state.rows)
            if (endEvent.type === 'pointerup' && target !== state.originIndex) {
                haptic('selection')
                latest.current.move(latest.current.task, latest.current.tasks[target])
            }
        }
        drag.current = state
        window.addEventListener('pointermove', state.onMove)
        window.addEventListener('pointerup', state.onEnd)
        window.addEventListener('pointercancel', state.onEnd)
    }

    return <button type="button" className="task-grip" disabled={disabled}
        title="Drag to reorder or use the arrow keys" aria-label={`Reorder ${task.title}`}
        onPointerDown={start}
        onKeyDown={event => {
            if (!['ArrowUp', 'ArrowDown'].includes(event.key)) return
            event.preventDefault()
            move(task, tasks[tasks.indexOf(task) + (event.key === 'ArrowUp' ? -1 : 1)])
        }}>
        <GripVertical size={16} aria-hidden="true" />
    </button>
}
