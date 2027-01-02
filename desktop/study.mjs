export const apps = ['Discord', 'Telegram', 'WhatsApp', 'TikTok', 'Instagram', 'Reddit', 'Steam', 'Spotify']
export const durations = [2, 5, 15, 25, 45]

export function dateKey(date, offset = 0) {
  const local = new Date(date)
  local.setDate(local.getDate() + offset)
  return [local.getFullYear(), local.getMonth() + 1, local.getDate()].map(n => String(n).padStart(2, '0')).join('-')
}

export function progress(days, now) {
  const week = Array.from({ length: 7 }, (_, index) => dateKey(now, index - 6))
  const done = Boolean(days[week[6]])
  let streak = 0
  while (days[dateKey(now, (done ? 0 : -1) - streak)]) streak++
  const marks = week.map(day => Boolean(days[day]))
  return { done, streak, week, marks, active: marks.filter(Boolean).length }
}

// The desktop process owns the clock so a minimized workspace still gets reminders.
export function createStudy(saved = {}, save = () => {}, alert = () => {}) {
  const prefs = { minutes: 2, sound: true, floating: true, browser: true, reminders: true, hour: 19, blocked: [], close: true, ...saved.prefs }
  delete prefs.perch
  if (!prefs.chatLimit) {
    prefs.chatLimit = true
    if (!prefs.blocked.includes('WhatsApp')) prefs.blocked.push('WhatsApp')
  }
  const days = saved.days || {}
  let reminded = saved.reminded
  let session = saved.session || null
  let away = null
  let ignoreIdleUntil = 0
  let ignoreAppUntil = 0
  let celebrate = 0
  let sleepAt = Infinity
  let last = Date.now()
  let idle = false
  let issue = ''
  function persist() {
    save({ prefs, days, reminded, session })
  }
  function record(now, update) {
    const key = dateKey(now)
    const day = days[key] || { tasks: [], sessions: 0 }
    update(day)
    if (day.tasks.length || day.sessions) days[key] = day
    else delete days[key]
    persist()
  }
  function action(type, value, now = Date.now()) {
    switch (type) {
      case 'start':
        if (session) return
        session = { remaining: prefs.minutes * 60, paused: false, topic: typeof value === 'string' ? value.trim().slice(0, 200) : '' }
        sleepAt = now + 30000
        last = now
        ignoreIdleUntil = ignoreAppUntil = 0
        celebrate = 0
        break
      case 'pause':
        if (!session) return
        session.paused = !session.paused
        sleepAt = now + 30000
        last = now
        idle = false
        away = null
        break
      case 'stop':
        session = null
        away = null
        idle = false
        break
      case 'snooze':
        if (idle) ignoreIdleUntil = now + 300000
        else ignoreAppUntil = now + 300000
        away = null
        idle = false
        last = now
        return
      case 'task':
        if (!Number.isSafeInteger(value?.id) || typeof value.done !== 'boolean') return
        record(now, day => {
          day.tasks = day.tasks.filter(id => id !== value.id)
          if (value.done) day.tasks.push(value.id)
        })
        celebrate = value.done ? now + 8000 : 0
        return
      case 'settings': {
        if (!value || typeof value !== 'object') return
        for (const key of ['floating', 'browser', 'sound', 'reminders', 'close']) {
          if (typeof value[key] === 'boolean') prefs[key] = value[key]
        }
        if (durations.includes(value.minutes)) prefs.minutes = value.minutes
        if (Number.isInteger(value.hour) && value.hour >= 0 && value.hour < 23) prefs.hour = value.hour
        if (Array.isArray(value.blocked)) prefs.blocked = apps.filter(name => value.blocked.includes(name))
        if (!prefs.blocked.includes(away?.name) || 'close' in value) away = null

        break
      }
      default: return
    }
    persist()
  }
  function tick(now, idleSeconds = 0, target = null, requestClose = () => {}, monitorError = '', browser = {}) {
    const elapsed = (now - last) / 1000
    last = now
    issue = monitorError
    if (session && !session.paused) {
      const gap = elapsed > 6 || elapsed < 0
      const inactive = !browser.lecture && !browser.feed && idleSeconds >= 180 && now >= ignoreIdleUntil
      if (inactive && !idle) alert('Still reading? Tap “Still here” for five quiet minutes.', prefs.sound)
      idle = inactive
      const distracted = target && prefs.blocked.includes(target.name)
const doomscrollApps = new Set(['Instagram', 'TikTok', 'Reddit'])
      if (browser.feed || gap || idle || now < ignoreAppUntil || !distracted) away = null
      else if (!away || away.handle !== target.handle || away.name !== target.name) {
        const limit = target.name === 'WhatsApp' ? 900000 : doomscrollApps.has(target.name) ? 10000 : 180000
        away = { ...target, since: now, limit, warnMs: doomscrollApps.has(target.name) ? 10000 : 15000 }
      }
      if (away || browser.feed || idle) sleepAt = now + 30000
      if (away && now - away.since >= away.limit - away.warnMs && !away.warned) {
        away.warned = true
        alert(prefs.close ? away.name + ' will be asked to close in ' + Math.round(away.warnMs / 1000) + ' seconds.' : 'Back to your plan? ' + away.name + ' can wait.', prefs.sound)
      }
      if (away?.warned && prefs.close && now - away.since >= away.limit) {
        requestClose(away)
        away = null
        // Brief cooldown after a close request; Keep open (snooze) still grants 5 minutes.
        ignoreAppUntil = now + 15000
      }
      if (!gap && !idle && !distracted && !browser.feed) session.remaining -= elapsed
      if (session.remaining <= 0) {
        session = null
        away = null
        celebrate = now + 10000
        record(now, day => day.sessions++)
        alert('Focus complete. Take a break or check off your task.', prefs.sound)
      }
    }
    const today = dateKey(now)
    const hour = new Date(now).getHours()
    const stage = hour >= 23 ? 'late' : hour >= prefs.hour ? 'due' : ''
    if (prefs.reminders && !days[today] && !session && stage && reminded !== today + stage) {
      reminded = today + stage
      persist()
      alert(stage === 'late' && days[dateKey(now, -1)] ? 'Your streak ends at midnight. Try two minutes now.' : 'One small win today? Finish a task or start a focus session.', prefs.sound)
    }
    const stats = progress(days, now)
    const warning = browser.countdown ? browser.feed : away?.warned ? away.name : ''
    const countdown = browser.countdown || (away?.warned && prefs.close ? Math.ceil((away.limit - now + away.since) / 1000) : null)
    let mood = 'awake'
    if (warning || (away && away.name !== 'WhatsApp') || (!stats.done && !session && stage === 'late' && stats.streak)) mood = 'angry'
    else if (idle || session?.paused) mood = 'bored'
    else if (celebrate > now) mood = 'happy'
    else if (session) mood = now >= sleepAt ? 'sleep' : 'awake'
    else if (stats.done) mood = 'awake'
    else if (stage) mood = 'bored'
    return { ...stats, prefs, session, mood, idle, warning, countdown, issue,
      distracted: Boolean(browser.feed || (session && !session.paused && target && prefs.blocked.includes(target.name))),
      today: days[today] || { sessions: 0, tasks: [] } }
  }
  return { action, tick, persist, monitoring: () => Boolean(session && !session.paused && prefs.blocked.length) }
}
