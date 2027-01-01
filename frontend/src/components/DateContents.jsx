import { useState } from 'react'
import { weekGroups } from '../utils/schedule'
import './dated.css'

export function DateContents({ plan, today, active, open, search }) {
    const query = search.trim().toLowerCase()
    const matches = day => (day.title + ' ' + day.date).toLowerCase().includes(query)
    const past = plan.past.filter(matches)
    const upcoming = plan.days.filter(day => (!day.date || day.date >= today) && matches(day))
    const item = day => {
        const isToday = day.date === today
        const text = day.label || day.title
        const meta = isToday ? 'Today' : day.date && !text.includes(day.date) ? day.date : ''
        return (
            <button key={day.group} type="button" className={`toc-item ${day.group === active ? 'active' : ''} ${isToday ? 'is-today' : ''}`}
                onClick={() => open(day.group)}>
                <span>{text}</span>
                {meta && <small className={isToday ? 'today-badge' : ''}>{meta}</small>}
            </button>
        )
    }
    const renderWeeks = (days, isPastSection) => weekGroups(days).map(week => {
        if (!week.title) return week.days.map(day => (
            <div key={day.group} className={!isPastSection && day.date > today ? 'later-day' : ''}>{item(day)}</div>
        ))
        const hasToday = week.days.some(day => day.date === today)
        const hasActive = week.days.some(day => day.group === active)
        const futureWeek = !isPastSection && week.days.every(day => day.date > today)
        return (
            <details key={`${query}:${week.key}`} className={`toc-week ${hasToday ? 'is-current-week' : ''} ${futureWeek ? 'later-day' : ''}`}
                open={!!query || hasToday || hasActive}>
                <summary>
                    <span>{week.title}</span>
                    <small className={hasToday ? 'today-badge' : ''}>{hasToday ? 'Current' : `${week.doneCount}/${week.taskCount}`}</small>
                </summary>
                <div className="toc-week-items">{week.days.map(item)}</div>
            </details>
        )
    })
    return <>
        {!!past.length && <details key={`past:${query}`} className="toc-past" open={!!query || past.some(day => day.group === active)}>
            <summary><span>Past ({past.length})</span></summary>
            <div className="toc-week-items">{renderWeeks(past, true)}</div>
        </details>}
        {!plan.current && !query && <button className="toc-item is-today" onClick={() => open('')}>
            <span>Today · No tasks</span>
            <small className="today-badge">Today</small>
        </button>}
        {renderWeeks(upcoming, false)}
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
