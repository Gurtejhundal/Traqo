import { useEffect, useRef, useState, useSyncExternalStore } from 'react'
import { Check, Settings2, X } from 'lucide-react'
import { apps, durations } from '../../../desktop/study.mjs'
import { snapshot, studyAction, subscribe } from '../studyClient'
import Pip from './Pip'
import RollingNumber from './RollingNumber'
import './study.css'

const desktop = window.traqoStudy
const change = value => studyAction('settings', value)
function clock(session) {
    const seconds = Math.ceil(session.remaining)
    return Math.floor(seconds / 60) + ':' + String(seconds % 60).padStart(2, '0')
}
function message(state) {
    if (state.warning) return state.countdown ? state.warning + ' closes in ' + state.countdown + 's' : 'Back from ' + state.warning + '?'
    if (state.idle) return 'Still reading?'
    if (state.session?.paused) return 'Ready to resume?'
    if (state.distracted) return 'Focus time is on hold.'
    if (state.session) return 'I’ll keep time.'
    if (state.done) return 'You showed up today!'
    if (state.mood === 'angry') return 'Save your streak before midnight.'
    return state.streak ? 'Keep the streak going.' : 'Start with ' + state.prefs.minutes + ' minutes.'
}
function useStudy() {
    return useSyncExternalStore(subscribe, snapshot)
}
function FocusControls({ state, topic }) {
    const { prefs, session } = state
    if (state.warning || state.idle) return <button className="btn-primary" onClick={() => studyAction('snooze')}>
        {state.idle ? 'Still here · 5 min' : 'Keep open · 5 min'}
    </button>
    if (session) return <>
        <strong>{clock(session)}</strong>
        <button className="btn-primary" onClick={() => studyAction('pause')}>{session.paused ? 'Resume' : 'Pause'}</button>
        <button className="btn-quiet" onClick={() => studyAction('stop')}>End</button>
    </>
    return <>
        <select aria-label="Focus duration" value={prefs.minutes} onChange={event => change({ minutes: Number(event.target.value) })}>
            {durations.map(n => <option key={n} value={n}>{n} min</option>)}
        </select>
        <button className="btn-primary" onClick={() => studyAction('start', topic)}>Start focus</button>
    </>
}
function Settings({ prefs }) {
    function toggle(key, label) {
        return <label><input type="checkbox" checked={prefs[key]} onChange={event => change({ [key]: event.target.checked })}/>{label}</label>
    }
    return <details className="pip-settings">
        <summary><Settings2 size={16}/> Companion settings</summary>
        {toggle('floating', 'Keep Pip on the desktop')}
        {toggle('sound', 'Play alert sounds')}
        {toggle('reminders', 'Daily reminders while Traqo is open')}
        {prefs.reminders && <label>Remind me at
            <select value={prefs.hour} onChange={e => change({hour: Number(e.target.value)})}>
                {Array.from({length: 23}, (_, h) => <option key={h} value={h}>{String(h).padStart(2, '0')}:00</option>)}
            </select>
        </label>}
        <p>One final reminder at 23:00 if today is still open. After three idle minutes, focus time pauses until you return.</p>
        <fieldset>
            <legend>Browser focus</legend>
            {toggle('browser', 'Limit short videos and endless feeds')}
            <p>Load the extension in Chrome or Edge and reload your tabs. Regular YouTube videos stay open. Pip warns before closing Shorts, Reels or a rapidly scrolling social feed. WhatsApp Web gets 15 minutes.</p>
            <button className="btn-secondary" onClick={() => studyAction('extension')}>Open extension folder</button>
        </fieldset>
        {desktop.windows && <fieldset>
            <legend>Distracting Windows apps</legend>
            <p>During focus, time stops in these apps. Instagram, TikTok, and Reddit warn for 10 seconds before Pip leaps to close them. WhatsApp gets 15 minutes; other apps get 3 minutes.</p>
            <div className="pip-apps">{apps.map(name => <label key={name}>
                <input type="checkbox" checked={prefs.blocked.includes(name)} onChange={event => change({
                    blocked: event.target.checked ? [...prefs.blocked, name] : prefs.blocked.filter(app => app !== name),
                })}/>{name}
            </label>)}</div>
            {prefs.blocked.length > 0 && toggle('close', 'Close selected windows at the limit')}
            {prefs.blocked.length > 0 && !prefs.close && <small role="note">Window closing is off — turn it on so Pip leaps in and closes selected apps.</small>}
        </fieldset>}
    </details>
}
function usePipHover(sound, angry) {
    const [reaction, setReaction] = useState('')
    const recent = useRef([])
    const timer = useRef()
    const lastSound = useRef(0)
    useEffect(() => () => clearTimeout(timer.current), [])
    function hover() {
        if (angry) return
        const now = Date.now()
        recent.current = recent.current.filter(time => now - time < 1600)
        recent.current.push(now)
        const dizzy = recent.current.length >= 3
        if (sound && (recent.current.length === 3 || now - lastSound.current > 3000)) {
            playCat(dizzy ? 'chirp' : 'trill', dizzy ? .5 : .25)
            lastSound.current = now
        }
        setReaction(dizzy ? 'dizzy' : 'awake')
        clearTimeout(timer.current)
        timer.current = setTimeout(() => setReaction(''), dizzy ? 2200 : 900)
    }
    return { hover, reaction }
}

export function StudyMenu() {
    const state = useStudy()
    const dialog = useRef(null)
    const [suggestion, setSuggestion] = useState('')
    function open() {
        const detail = { topic: '' }
        window.dispatchEvent(new CustomEvent('traqo:topic', { detail }))
        setSuggestion(detail.topic)
        dialog.current?.showModal()
    }
    const timer = useRef()
    const { hover, reaction } = usePipHover(state?.prefs.sound, state?.mood === 'angry')
    useEffect(() => desktop?.onOpen(open), [])
    useEffect(() => () => clearTimeout(timer.current), [])
    function tap(event) {
        clearTimeout(timer.current)
        if (event.detail === 0) return open()
        timer.current = setTimeout(() => {
            if (state.prefs.sound) playCat('trill', .35)
            open()
        }, 300)
    }
    function wake() {
        clearTimeout(timer.current)
        if (state.prefs.sound) playCat('chirp', .5)
        if (desktop) change({ floating: true })
        else open()
    }
    if (!state) return null
    return <div className="study-menu">
        <button className="study-trigger" onClick={tap} onDoubleClick={wake}
            onMouseEnter={hover}
            onContextMenu={e => { e.preventDefault(); change({ floating: false }) }}
            title="Focus · Double-click to show Pip · Right-click to hide" aria-label="Focus and daily progress">
            <Pip mood={state.mood === 'angry' ? state.mood : reaction || state.mood}/>
        </button>
        <dialog ref={dialog} onClick={event => {
            if (event.target !== dialog.current) return
            const rect = dialog.current.getBoundingClientRect()
            if (event.clientX < rect.left || event.clientX > rect.right ||
                event.clientY < rect.top || event.clientY > rect.bottom) dialog.current.close()
        }} className="study-dialog" aria-label="Daily focus">
            <button className="icon-btn dismiss" aria-label="Close focus panel" onClick={() => dialog.current.close()}><X size={18}/></button>
            <StudyCard key={suggestion} initialTopic={suggestion} state={state}/>
            {desktop && <Settings prefs={state.prefs}/>}
        </dialog>
    </div>
}
function StudyCard({ state, initialTopic = '' }) {
    const [topic, setTopic] = useState(initialTopic)
    const tasks = state.today.tasks.length
    return <section className="study-card" aria-label="Today’s focus">
        <Pip mood={state.mood}/>
        <div className="pip-copy">
            <h2>{message(state)}</h2>
            <p>{state.done ? tasks + (tasks === 1 ? ' task · ' : ' tasks · ') + state.today.sessions + (state.today.sessions === 1 ? ' session today' : ' sessions today') : 'Finish one task or one focus session today.'}</p>
            {!state.session && <input className="study-topic" aria-label="YouTube study topic"
                placeholder="What are you studying? (optional)" maxLength={200} value={topic} onChange={e => setTopic(e.target.value)}/>}
            {state.session?.topic && <p>{state.session.topic}</p>}
            <div className="focus-controls"><FocusControls state={state} topic={topic}/></div>
            {state.issue && <small role="alert">{state.issue}</small>}
        </div>
        <div className="pip-progress">
            <strong><RollingNumber value={state.streak} /> day{state.streak === 1 ? '' : 's'} in a row</strong>
            <span><RollingNumber value={state.active} />/7 days active</span>
            <div>{state.week.map((day, i) => {
                const date = new Date(day + 'T12:00:00')
                const completed = state.marks[i]
                return <div key={day} title={day} aria-label={day + (completed ? ' complete' : ' open')}>
                    {date.toLocaleDateString(undefined, { weekday: 'narrow' })}
                    <i className={completed ? 'won' : ''}>{completed && <Check size={14}/>}</i>
                </div>
            })}</div>
        </div>
    </section>
}
function playCat(name, volume) {
    const sound = new Audio('/pip/' + name + '.wav')
    sound.volume = volume
    sound.play().catch(() => {})
}

export function FloatingPip() {
    const state = useStudy()
    const [reaction, setReaction] = useState('')
    const [leap, setLeap] = useState(null)
    const click = useRef()
    const reset = useRef()
    const pointer = useRef(null)
    const dragged = useRef(false)
    const angry = (state?.mood === 'angry' && state?.distracted) || Boolean(leap && leap.phase !== 'idle')
    const soundEnabled = state?.prefs.sound
    const hoverEffect = usePipHover(soundEnabled, angry)
    const lastPhase = useRef('')
    useEffect(() => {
        document.documentElement.classList.add('pet-window')
        return () => { clearTimeout(click.current); clearTimeout(reset.current) }
    }, [])
    useEffect(() => {
        if (!desktop?.onLeap) return
        return desktop.onLeap(payload => {
            setLeap(payload?.phase === 'idle' ? null : payload)
            if (soundEnabled && payload?.phase && payload.phase !== lastPhase.current) {
                if (payload.phase === 'crouch') playCat('yowl', .9)
                else if (payload.phase === 'slap') playCat('chirp', .7)
            }
            lastPhase.current = payload?.phase || ''
        })
    }, [soundEnabled])
    useEffect(() => {
        if (angry && soundEnabled) playCat('yowl', .85)
    }, [angry, soundEnabled])
    if (!state) return null
    const alert = state.warning || state.idle
    function react(mood, sound, volume) {
        if (angry) return
        clearTimeout(reset.current)
        setReaction(mood)
        reset.current = setTimeout(() => setReaction(''), 2000)
        if (soundEnabled) playCat(sound, volume)
    }
    function grab(event) {
        if (event.button !== 0) return
        event.currentTarget.setPointerCapture(event.pointerId)
        pointer.current = { x: event.screenX, y: event.screenY }
        dragged.current = false
        studyAction('drag-start')
    }
    function move(event) {
        if (!pointer.current) return
        const distance = Math.hypot(event.screenX - pointer.current.x, event.screenY - pointer.current.y)
        if (distance < 4 && !dragged.current) return
        dragged.current = true
        studyAction('drag-move')
    }
    function release() {
        if (!pointer.current) return
        pointer.current = null
        studyAction('drag-end')
    }
    function tap() {
        if (dragged.current) return
        if (alert) return studyAction('snooze')
        clearTimeout(click.current)
        click.current = setTimeout(() => react('happy', 'trill', .45), 250)
    }
    function doubleTap() {
        clearTimeout(click.current)
        if (!alert) {
            react('happy', 'chirp', .55)
            studyAction('open')
        }
    }
    return <div className="floating-pip">
        {state.session && <span className="pip-time">{state.countdown ? state.countdown + 's' : clock(state.session)}</span>}
        <button className={state.countdown && state.countdown <= 3 ? 'pet-handle pet-strike' : 'pet-handle'}
            onPointerDown={grab} onPointerMove={move} onLostPointerCapture={release}
            onPointerUp={release} onPointerCancel={release}
            onMouseEnter={hoverEffect.hover} onClick={tap} onDoubleClick={doubleTap}
            onContextMenu={event => { event.preventDefault(); studyAction('hide') }}
            aria-label={alert ? 'Keep open' : 'Pet Pip. Double-click for focus. Right-click to hide.'}>
            <Pip leap={leap} mood={angry ? 'angry' : hoverEffect.reaction === 'dizzy' ? 'dizzy' : reaction || hoverEffect.reaction || state.mood}/>
        </button>
    </div>
}
