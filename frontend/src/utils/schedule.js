export function localDay(now = new Date()) {
    return [now.getFullYear(), String(now.getMonth()+1).padStart(2,'0'), String(now.getDate()).padStart(2,'0')].join('-')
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
