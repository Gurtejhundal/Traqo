const { BrowserWindow, clipboard, Notification, app, ipcMain, screen, powerMonitor, shell } = require('electron')
const { readFileSync, writeFileSync, renameSync } = require('node:fs')
const path = require('node:path')
const { createStudy } = require('./study.mjs')
const { foregroundMonitor } = require('./foreground.cjs')
const { browserBridge } = require('./browser.cjs')
const { isWorkspaceURL } = require('./policy.cjs')

function attachCompanion(main, origin) {
  const file = path.join(app.getPath('userData'), 'study.json')
  let saved = {}
  let storageError = ''
  try { saved = JSON.parse(readFileSync(file, 'utf8')) }
  catch (error) { if (error.code !== 'ENOENT') storageError = 'Could not read study history' }
  if (saved.session) saved.session.paused = true
  const monitor = foregroundMonitor()
  let pet
  let ready = false
  let state
  const directory = path.join(app.isPackaged ? process.resourcesPath : path.dirname(__dirname), 'browser-pip')
  const browser = browserBridge(directory,
    () => state?.prefs.browser && state.session && !state.session.paused && !main.isDestroyed(),
    kind => notify(kind + ' · Click Pip to keep this tab open.', false))
  let position = saved.position
  let drag
  let leaping = false
  let leapTimer
  const size = { width: 144, height: 164 }
  function sendLeap(payload) {
    if (pet && !pet.isDestroyed()) pet.webContents.send('study:leap', payload)
  }
  function closeTargetPoint(rect, originPoint) {
    if (rect && rect.right > rect.left && rect.bottom > rect.top) {
      const dip = process.platform === 'win32'
        ? screen.screenToDipRect(null, {
            x: rect.left,
            y: rect.top,
            width: Math.max(1, rect.right - rect.left),
            height: Math.max(1, rect.bottom - rect.top),
          })
        : { x: rect.left, y: rect.top, width: rect.right - rect.left, height: rect.bottom - rect.top }
      const area = screen.getDisplayNearestPoint({ x: Math.round(dip.x + dip.width / 2), y: Math.round(dip.y + dip.height / 2) }).bounds
      return {
        x: Math.round(Math.max(area.x, Math.min(dip.x + dip.width - 22 - size.width * 0.56, area.x + area.width - size.width))),
        y: Math.round(Math.max(area.y, Math.min(dip.y + 18 - size.height * 0.36, area.y + area.height - size.height))),
      }
    }
    const area = screen.getDisplayNearestPoint(originPoint).bounds
    return { x: Math.round(area.x + area.width - size.width), y: Math.round(area.y) }
  }
  function leapAndClose(target, onImpact) {
    if (leaping || !pet || !ready || !pet.isVisible() || pet.isDestroyed()) {
      onImpact?.()
      return
    }
    leaping = true
    drag = null
    const startBounds = pet.getBounds()
    const sx = Math.round(position?.x ?? startBounds.x)
    const sy = Math.round(position?.y ?? startBounds.y)
    const dst = closeTargetPoint(target?.rect, { x: sx, y: sy })
    const dx = dst.x - sx
    const dy = dst.y - sy
    const dist = Math.hypot(dx, dy)
    const arcH = Math.min(240, Math.max(95, dist * 0.34))
    const retArcH = Math.min(130, Math.max(48, dist * 0.16))
    const crouchMs = 220
    const airMs = 580
    const slapMs = 260
    const returnMs = 560
    const landMs = 320
    const t0 = Date.now()
    let impacted = false
    pet.setAlwaysOnTop(true, 'screen-saver')
    clearInterval(leapTimer)
    leapTimer = setInterval(() => {
      if (!pet || pet.isDestroyed()) {
        clearInterval(leapTimer)
        leaping = false
        if (!impacted) { impacted = true; onImpact?.() }
        return
      }
      const elapsed = Date.now() - t0
      if (elapsed < crouchMs) {
        const p = elapsed / crouchMs
        const sq = 1 + 0.22 * Math.sin(p * Math.PI * 0.5)
        sendLeap({ phase: 'crouch', sx: sq, sy: 1 / sq, rot: Math.sin(p * Math.PI * 6) * 4 })
      } else if (elapsed < crouchMs + airMs) {
        const p = (elapsed - crouchMs) / airMs
        const ex = 1 - Math.pow(1 - p, 1.35)
        const x = sx + dx * ex
        const y = sy + dy * p - 4 * arcH * p * (1 - p)
        // Approximate tangent for natural cat pitch and stretch along the jump arc.
        const dxdt = dx * 1.35 * Math.pow(1 - p, 0.35)
        const dydt = dy - 4 * arcH * (1 - 2 * p)
        const speed = Math.min(1, Math.hypot(dxdt, dydt) / 900)
        const rot = Math.max(-28, Math.min(28, (dxdt >= 0 ? 1 : -1) * Math.min(22, Math.abs(dydt) / 42)))
        const stretchY = 1 + 0.2 * speed * (1 - Math.abs(2 * p - 1) * 0.25)
        pet.setBounds({ x: Math.round(x), y: Math.round(y), width: size.width, height: size.height })
        sendLeap({ phase: 'air', sx: 1 / stretchY, sy: stretchY, rot })
      } else if (elapsed < crouchMs + airMs + slapMs) {
        const p = (elapsed - crouchMs - airMs) / slapMs
        pet.setBounds({ x: dst.x, y: dst.y, width: size.width, height: size.height })
        if (!impacted && p >= 0.2) {
          impacted = true
          onImpact?.()
        }
        const slam = 1 + 0.24 * Math.sin(Math.min(1, p * 1.6) * Math.PI)
        sendLeap({ phase: 'slap', sx: slam, sy: 1 / slam, rot: 0, impact: p })
      } else if (elapsed < crouchMs + airMs + slapMs + returnMs) {
        const p = (elapsed - crouchMs - airMs - slapMs) / returnMs
        const ey = p * p * (3 - 2 * p)
        const x = dst.x - dx * p
        const y = dst.y - dy * ey - 4 * retArcH * p * (1 - p)
        const rot = (dx >= 0 ? -1 : 1) * Math.sin(p * Math.PI) * 14
        const stretchY = 1 + 0.14 * Math.sin(p * Math.PI)
        pet.setBounds({ x: Math.round(x), y: Math.round(y), width: size.width, height: size.height })
        sendLeap({ phase: 'return', sx: 1 / stretchY, sy: stretchY, rot })
      } else if (elapsed < crouchMs + airMs + slapMs + returnMs + landMs) {
        const p = (elapsed - crouchMs - airMs - slapMs - returnMs) / landMs
        pet.setBounds({ x: sx, y: sy, width: size.width, height: size.height })
        const bounce = Math.exp(-5 * p) * Math.cos(p * Math.PI * 3.5) * 0.2
        sendLeap({ phase: 'land', sx: 1 + bounce, sy: 1 - bounce, rot: 0 })
      } else {
        clearInterval(leapTimer)
        pet.setBounds({ x: sx, y: sy, width: size.width, height: size.height })
        pet.setAlwaysOnTop(true, 'floating')
        leaping = false
        sendLeap({ phase: 'idle', sx: 1, sy: 1, rot: 0 })
      }
    }, 16)
  }
  function onScreen(point) {
    const area = screen.getDisplayNearestPoint(point).workArea
    return {
      x: Math.round(Math.max(area.x, Math.min(point.x, area.x + area.width - size.width))),
      y: Math.round(Math.max(area.y, Math.min(point.y, area.y + area.height - size.height))),
    }
  }
  function openWorkspace() {
    if (main.isDestroyed()) return
    if (main.isMinimized()) main.restore()
    main.show()
    main.focus()
    main.webContents.send('study:open')
  }
  function notify(body, sound) {
    if (sound && !body.includes('will be asked to close') && !body.includes('can wait')) shell.beep()
    if (!Notification.isSupported()) return
    const note = new Notification({ title: 'Traqo · Pip', body, silent: true })
    note.on('click', openWorkspace)
    note.show()
  }
  const engine = createStudy(saved, data => {
    try {
      writeFileSync(file + '.tmp', JSON.stringify({ ...data, position }))
      renameSync(file + '.tmp', file)
      storageError = ''
    } catch { storageError = 'Study history could not be saved' }
  }, notify)

  function showPet() {
    const area = screen.getDisplayMatching(main.getBounds()).workArea
    position = onScreen(position || { x: area.x + area.width - 156, y: area.y + area.height - 176 })
    pet = new BrowserWindow({
      ...size, ...position,
      frame: false, transparent: true, alwaysOnTop: true, skipTaskbar: true,
      resizable: false, show: false, hasShadow: false, maximizable: false,
      webPreferences: { preload: path.join(__dirname, 'preload.cjs'), sandbox: true, contextIsolation: true, autoplayPolicy: 'no-user-gesture-required' },
    })
    pet.setMenu(null)
    const gaze = setInterval(() => {
      if (!pet || !pet.isVisible()) return
      const cursor = screen.getCursorScreenPoint()
      const bounds = pet.getBounds()
      pet.webContents.send('study:gaze', cursor.x - bounds.x, cursor.y - bounds.y)
    }, 65)
    pet.once('closed', () => clearInterval(gaze))
    pet.webContents.setWindowOpenHandler(() => ({ action: 'deny' }))
    pet.webContents.on('will-navigate', event => event.preventDefault())
    pet.on('close', () => {
      if (!main.isDestroyed()) engine.action('settings', { floating: false })
    })
    pet.on('closed', () => {
      clearInterval(leapTimer)
      leaping = false
      ready = false
      drag = null
      pet = null
    })
    pet.loadURL(origin + '/#pip').catch(() => {})
  }
  function update() {
    if (main.isDestroyed()) return
    const tracking = process.platform === 'win32' && engine.monitoring()
    if (!tracking) monitor.stop()
    const sample = tracking ? monitor.sample(state.prefs.blocked) : {}
    const web = browser.status(Date.now())
    const requestClose = target => leapAndClose(target, () => monitor.close(target))
    state = engine.tick(Date.now(), powerMonitor.getSystemIdleTime(), sample.target, requestClose, sample.error, web)
    if (web.feed && web.countdown === 1 && state.prefs.floating && !leaping) {
      leapAndClose(sample.target, null)
    }
    if (web.unavailable && state.prefs.browser) state.issue = 'Browser connection unavailable'
    if (storageError) state.issue = storageError
    main.webContents.send('study:update', state)
    if (state.prefs.floating) {
      if (!pet) showPet()
      if (ready && !pet.isVisible()) pet.showInactive()
      pet.webContents.send('study:update', state)
    } else if (pet) {
      ready = false
      pet.destroy()
    }
  }
  function dispatch(event, type, value) {
    const overlay = event.sender === pet?.webContents
    if ((!overlay && event.sender !== main.webContents) || !event.senderFrame ||
        event.senderFrame !== event.sender.mainFrame || !isWorkspaceURL(event.senderFrame.url, origin)) return
    if (type === 'open') return openWorkspace()
    if (overlay && type === 'drag-start') {
      if (leaping) return
      const origin = position ? { x: position.x, y: position.y } : pet.getBounds()
      drag = { cursor: screen.getCursorScreenPoint(), bounds: { x: Math.round(origin.x), y: Math.round(origin.y) } }
      return
    }
    if (overlay && drag && type === 'drag-move') {
      if (leaping) return
      const cursor = screen.getCursorScreenPoint()
      position = onScreen({
        x: drag.bounds.x + cursor.x - drag.cursor.x,
        y: drag.bounds.y + cursor.y - drag.cursor.y,
      })
      // Use setBounds with fixed DIP size so Windows HiDPI scaling never creeps height/y downward.
      pet.setBounds({ x: position.x, y: position.y, width: size.width, height: size.height })
      return
    }
    if (overlay && drag && type === 'drag-end') {
      drag = null
      engine.persist()
      return
    }
    if (overlay && type === 'hide') {
      engine.action('settings', { floating: false })
      update()
      return
    }
    if (!overlay && type === 'extension') return shell.openPath(directory)
    if (overlay && type === 'ready') ready = true
    if (overlay && !['ready', 'snooze', 'pause', 'start'].includes(type)) return
    if (type === 'start') browser.newSession()
    if (type === 'stop' || type === 'pause' || value?.browser === false) browser.reset()
    if (type === 'snooze' && browser.status(Date.now()).feed) browser.snooze()
    else engine.action(type, value)
    update()
  }
  ipcMain.handle('study:copy-prompt', (event, text) => {
    if (event.sender !== main.webContents || event.senderFrame !== main.webContents.mainFrame ||
        !isWorkspaceURL(event.senderFrame.url, origin) || typeof text !== 'string' || text.length > 10000000) return false
    clipboard.writeText(text)
    return true
  })
  ipcMain.on('study:action', dispatch)
  const timer = setInterval(update, 1000)
  const checkpoint = setInterval(() => {
    if (state?.session && !state.session.paused) engine.persist()
  }, 30000)
  main.once('closed', () => {
    clearInterval(timer)
    clearInterval(checkpoint)
    clearInterval(leapTimer)
    ipcMain.removeHandler('study:copy-prompt')
    ipcMain.removeListener('study:action', dispatch)
    monitor.stop()
    browser.stop()
    engine.persist()
    pet?.destroy()
  })
}
module.exports = { attachCompanion }
