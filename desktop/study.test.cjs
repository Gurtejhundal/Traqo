const { test } = require('node:test')
const assert = require('node:assert/strict')
const { createStudy, dateKey, progress } = require('./study.mjs')
test('Pip settles after 30 seconds and wakes on distraction', () => {
  const study = createStudy({ prefs: { blocked: ['Discord'] } })
  study.action('start', 'Sorting', start)
  assert.equal(study.tick(start + 29000).mood, 'awake')
  assert.equal(study.tick(start + 30000).mood, 'sleep')
  assert.equal(study.tick(start + 31000, 0, target).mood, 'angry')
  assert.equal(study.tick(start + 32000).mood, 'awake')
})

const start = new Date(2026, 2, 9, 12).getTime()
const target = { name: 'Discord', handle: '100/20' }

test('WhatsApp allows fifteen continuous foreground minutes with a final warning', () => {
  const study = createStudy()
  const chat = { name: 'WhatsApp', handle: '101/20' }
  const closed = []
  study.action('start', 'Binary search', start)
  const step = i => study.tick(start + i * 1000, 0, chat, app => closed.push(app.name))
  for (let i = 0; i < 885; i++) assert.equal(step(i).warning, '')
  assert.equal(step(885).countdown, 15)
  for (let i = 886; i < 900; i++) step(i)
  assert.deepEqual(closed, [])
  step(900)
  assert.deepEqual(closed, ['WhatsApp'])
})

test('watching a lecture counts as study while a feed suspends the timer', () => {
  const study = createStudy()
  study.action('start', null, start)
  const sample = (seconds, browser) => study.tick(start + seconds * 1000, 400, null, undefined, '', browser)
  const watching = sample(1, { lecture: true })
  assert.equal(watching.mood, 'awake')
  assert.equal(watching.session.remaining, 119)
  const feed = sample(2, { feed: 'Shorts', countdown: 8 })
  assert.equal(feed.mood, 'angry')
  assert.equal(feed.countdown, 8)
  assert.equal(feed.session.remaining, 119)
  assert.equal(sample(3, { feed: 'Reels', countdown: null }).session.remaining, 119)
  assert.equal(sample(4, {}).idle, true)
})

test('local dates include yesterday until midnight and undo removes only today', () => {
  const days = { [dateKey(start, -1)]: { tasks: [7], sessions: 0 } }
  const study = createStudy({ days })
  assert.equal(progress(days, start).streak, 1)
  study.action('task', { id: 3, done: true }, start)
  study.action('task', { id: 3, done: true }, start)
  assert.equal(study.tick(start).streak, 2)
  assert.equal(study.tick(start).today.tasks.length, 1)
  study.action('task', { id: 3, done: false }, start)
  assert.equal(study.tick(start).active, 1)
  assert.equal(progress(days, new Date(2026, 2, 10)).streak, 0)
})

test('idle time and suspend do not complete a session', () => {
  const study = createStudy()
  study.action('start', null, start)
  study.tick(start + 300000, 300)
  assert.equal(study.tick(start + 301000, 301).session.remaining, 120)
  study.action('snooze', null, start + 301000)
  for (let i = 302; i <= 421; i++) study.tick(start + i * 1000, i)
  assert.equal(study.tick(start + 422000).today.sessions, 1)
})

test('only continuous foreground time after a warning may request a close', () => {
  const closed = []
  const study = createStudy({ prefs: { blocked: ['Discord'], close: true } })
  study.action('start', null, start)
  const tick = (i, app) => study.tick(start + i * 1000, 0, app, item => closed.push(item.handle))
  for (let i = 0; i < 165; i++) tick(i, target)
  assert.equal(tick(165, target).countdown, 15)
  tick(166, null)
  for (let i = 167; i <= 332; i++) tick(i, target)
  study.action('snooze', null, start + 332000)
  for (let i = 333; i <= 811; i++) tick(i, target)
  assert.deepEqual(closed, [])
  tick(812, target)
  assert.deepEqual(closed, [target.handle])
  assert.equal(tick(813, target).session.remaining, 119)
})

test('reminders fire once per stage and stop when a goal is met', () => {
  const alerts = []
  const study = createStudy({}, () => {}, message => alerts.push(message))
  for (const hour of [19, 20, 23, 23]) study.tick(new Date(2026, 2, 9, hour).getTime())
  assert.equal(alerts.length, 2)
  const next = new Date(2026, 2, 10, 19).getTime()
  study.action('task', { id: 7, done: true }, next)
  study.tick(next)
  assert.equal(alerts.length, 2)
})

test('doomscroll apps like Instagram trigger angry 10s countdown and close', () => {
  const closed = []
  const insta = { name: 'Instagram', handle: '202/30', rect: { left: 0, top: 0, right: 1280, bottom: 720 } }
  const study = createStudy({ prefs: { blocked: ['Instagram'], close: true } })
  study.action('start', null, start)
  const first = study.tick(start + 1000, 0, insta, item => closed.push(item))
  assert.equal(first.mood, 'angry')
  assert.equal(first.warning, 'Instagram')
  assert.equal(first.countdown, 10)
  for (let s = 2; s <= 10; s++) study.tick(start + s * 1000, 0, insta, item => closed.push(item))
  assert.deepEqual(closed, [])
  study.tick(start + 11000, 0, insta, item => closed.push(item))
  assert.equal(closed.length, 1)
  assert.equal(closed[0].name, 'Instagram')
  assert.deepEqual(closed[0].rect, insta.rect)
})
