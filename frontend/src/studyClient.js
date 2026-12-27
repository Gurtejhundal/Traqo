import { createStudy } from '../../desktop/study.mjs'

const desktop = window.traqoStudy
const key = 'traqo.study.v1'
let saved = {}
if (!desktop) {
    try { saved = JSON.parse(localStorage.getItem(key)) || {} } catch { /* Storage may be disabled. */ }
    if (saved.session) saved.session.paused = true
}
const listeners = new Set()
let current = null
function publish(state) {
    current = state
    for (const listener of listeners) listener()
}
const web = !desktop && createStudy(saved, data => {
    try { localStorage.setItem(key, JSON.stringify(data)) } catch { /* Continue in memory. */ }
})
if (desktop) desktop.subscribe(publish)
else {
    publish(web.tick(Date.now()))
    setInterval(() => publish(web.tick(Date.now())), 1000)
}
export function studyAction(type, value) {
    if (desktop) desktop.action(type, value)
    else {
        web.action(type, value)
        publish(web.tick(Date.now()))
    }
}
export function subscribe(listener) {
    listeners.add(listener)
    return () => listeners.delete(listener)
}
export function snapshot() { return current }
