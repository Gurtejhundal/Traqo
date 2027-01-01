import { useState } from 'react'
import './dated.css'

export function DateContents({ plan, today, active, open, search }) {
    const query = search.trim().toLowerCase()
    const matches = day => (day.title + ' ' + day.date).toLowerCase().includes(query)
    const past = plan.past.filter(matches)
    const item = day => (
        <button key={day.group} type="button" className={`toc-item ${day.group === active ? 'active' : ''}`}
            onClick={() => open(day.group)}>
            <span>{day.title}</span>
            <small>{day.date === today ? 'Today' : day.date && !day.title.includes(day.date) ? day.date : ''}</small>
        </button>
    )
    return <>
        {!!past.length && <details key={query} open={!!query || past.some(day => day.group === active)}>
            <summary>Past ({past.length})</summary>
            {past.map(item)}
        </details>}
        {!plan.current && !query && <button className="toc-item" onClick={() => open('')}>Today · No tasks</button>}
        {plan.days.filter(day => (!day.date || day.date >= today) && matches(day)).map(day =>
            <div key={day.group} className={day.date > today ? 'later-day' : ''}>{item(day)}</div>)}
    </>
}

export function CarryCard({ tasks, today, save }) {
    const [excluded, setExcluded] = useState([])
    const [choosing, setChoosing] = useState(false)
    const [destination, setDestination] = useState(today)
    const [busy, setBusy] = useState(false)
    const selected = tasks.map(t => t.id).filter(id => !excluded.includes(id))
    async function submit(ids) {
        setBusy(true)
        try {
            await save({ today, destination: ids.length ? destination : today, reviewed: tasks.map(t => t.id), selected: ids })
        } finally { setBusy(false) }
    }
    return <section className="daily-card" data-html2canvas-ignore>
        <details>
            <summary>{tasks.length} unfinished {tasks.length === 1 ? 'task' : 'tasks'} from the last 3 days</summary>
            {tasks.map(task => <label key={task.id}>
                <input type="checkbox" disabled={busy} checked={!excluded.includes(task.id)}
                    onChange={e => setExcluded(e.target.checked ? excluded.filter(id => id !== task.id) : [...excluded,task.id])} />
                {task.title} · {task.scheduled_date}
            </label>)}
        </details>
        <div>
            {choosing && <input type="date" aria-label="Move to date" min={today} value={destination}
                disabled={busy} onChange={e => setDestination(e.target.value)} />}
            <button className="btn-primary btn-small" disabled={busy || !selected.length || destination < today}
                onClick={() => choosing ? submit(selected) : setChoosing(true)}>
                {choosing ? 'Move selected' : 'Add to…'}
            </button>
            <button className="btn-secondary btn-small" disabled={busy} onClick={() => submit([])}>Skip</button>
        </div>
    </section>
}

export function DayPreview({ day, open, label }) {
    return <button className="daily-card day-preview" onClick={() => open(day.group)}>
        <strong>{label} · {day.date}</strong>
        <span>{day.title} · {day.tasks.length} {day.tasks.length === 1 ? 'task' : 'tasks'}</span>
        <span>{day.tasks[0].title}</span>
    </button>
}
