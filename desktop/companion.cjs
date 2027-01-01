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
  const size = { width: 144, height: 164 }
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
    state = engine.tick(Date.now(), powerMonitor.getSystemIdleTime(), sample.target, monitor.close, sample.error, web)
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
      const origin = position ? { x: position.x, y: position.y } : pet.getBounds()
      drag = { cursor: screen.getCursorScreenPoint(), bounds: { x: Math.round(origin.x), y: Math.round(origin.y) } }
      return
    }
    if (overlay && drag && type === 'drag-move') {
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
    ipcMain.removeHandler('study:copy-prompt')
    ipcMain.removeListener('study:action', dispatch)
    monitor.stop()
    browser.stop()
    engine.persist()
    pet?.destroy()
  })
}
module.exports = { attachCompanion }
