import { GripVertical } from 'lucide-react'
import { useRef } from 'react'

export default function TaskGrip({ task, tasks, disabled, move }) {
    const drag = useRef(null)

    function start(event) {
        if (!event.isPrimary || event.button !== 0 || drag.current) return
        const handle = event.currentTarget
        const row = handle.closest('.task-item')
        const rows = Array.from(row.parentElement.querySelectorAll(':scope > .task-item'))
        handle.setPointerCapture(event.pointerId)
        drag.current = { pointer: event.pointerId, row, rows, start: event.clientY }
    }

    function track(event) {
        const state = drag.current
        if (!state || event.pointerId !== state.pointer) return
        const y = event.clientY
        if (!state.target && Math.abs(y - state.start) < 4) return
        const { row, rows } = state
        row.classList.add('drag-source')
        if (y < 64 || y > window.innerHeight - 48) window.scrollBy(0, y < 64 ? -14 : 14)
        const index = rows.findIndex(item => item.getBoundingClientRect().bottom > y)
        const target = rows[index < 0 ? rows.length - 1 : index]
        state.target?.classList.remove('drop-before', 'drop-after')
        state.target = target
        if (target !== row) target.classList.add(rows.indexOf(target) < rows.indexOf(row) ? 'drop-before' : 'drop-after')
    }

    function finish(event) {
        const state = drag.current
        if (!state || state.pointer !== event.pointerId) return
        drag.current = null
        state.row.classList.remove('drag-source')
        state.target?.classList.remove('drop-before', 'drop-after')
        if (event.type === 'pointerup' && state.target && state.target !== state.row) {
            move(task, tasks[state.rows.indexOf(state.target)])
        }
    }

    return <button type="button" className="task-grip" disabled={disabled}
        title="Drag to reorder or use the arrow keys" aria-label={`Reorder ${task.title}`}
        onPointerDown={start} onPointerMove={track} onPointerUp={finish}
        onPointerCancel={finish} onLostPointerCapture={finish}
        onKeyDown={event => {
            if (!['ArrowUp', 'ArrowDown'].includes(event.key)) return
            event.preventDefault()
            move(task, tasks[tasks.indexOf(task) + (event.key === 'ArrowUp' ? -1 : 1)])
        }}>
        <GripVertical size={16} aria-hidden="true" />
    </button>
}
