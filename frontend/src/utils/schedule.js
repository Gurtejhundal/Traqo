export function localDay(now = new Date()) {
    return [now.getFullYear(), String(now.getMonth()+1).padStart(2,'0'), String(now.getDate()).padStart(2,'0')].join('-')
}

export function weekGroups(days) {
    const groups = []
    const byKey = new Map()
    for (const day of days) {
        const match = /^(.+?)\s*\/\s*(.+)$/.exec(day.title || '')
        const heading = match ? match[1].trim() : ''
        const label = match ? match[2].trim() : day.title
        const key = heading ? heading.toLowerCase() : `__day__${day.group}`
        let entry = byKey.get(key)
        if (!entry) {
            entry = { key, title: heading, days: [], taskCount: 0, doneCount: 0 }
            byKey.set(key, entry)
            groups.push(entry)
        }
        entry.days.push({ ...day, label })
        entry.taskCount += day.tasks?.length || 0
        entry.doneCount += (day.tasks || []).filter(t => t.is_done).length
    }
    return groups
}

export function schedule(entries, today) {
    const days = entries.map(([group, tasks]) => ({
        group, tasks, date: tasks[0]?.scheduled_date || '',
        title: tasks[0]?.timeframe_label,
    })).sort((a,b) => (a.date || 'z').localeCompare(b.date || 'z'))
    if (!days.some(day => day.date)) return null
    const past = days.filter(day => day.date && day.date < today)
    const next = days.find(day => day.date > today)
    return {
        days, past, next,
        current: days.find(day => day.date === today),
        tomorrow: Date.parse(next?.date) - Date.parse(today) === 86400000 ? next : null,
        pending: past.filter(day => Date.parse(today) - Date.parse(day.date) <= 3 * 86400000)
            .flatMap(day => day.tasks.filter(task => !task.is_done && !task.carry_reviewed)),
    }
}
