const http = require('node:http')
const { createHash } = require('node:crypto')
const { readFileSync } = require('node:fs')
const path = require('node:path')

function browserBridge(directory, enabled, warn) {
  const { key } = JSON.parse(readFileSync(path.join(directory, 'manifest.json'), 'utf8'))
  const id = createHash('sha256').update(Buffer.from(key, 'base64')).digest('hex')
    .slice(0, 32).replace(/./g, digit => String.fromCharCode(97 + parseInt(digit, 16)))
  const expected = 'chrome-extension://' + id
  let current
  let unavailable = false
  let quietUntil = 0
  function reset() { current = null }
  function status(now) {
    if (!enabled() || (current && now - current.last > 2000)) reset()
    if (!current) return { unavailable }
    if (current.kind === 'lecture') return { lecture: true }
    return { feed: current.kind, countdown: now < quietUntil || now < current.deadline - current.warningMs ? null :
      Math.max(1, Math.ceil((current.deadline - now) / 1000)) }
  }
  const server = http.createServer((request, response) => {
    const match = /^\/(Shorts|Reels|lecture|Feed|WhatsApp)\/([a-f0-9-]{36})$/.exec(request.url)
    if (!match || request.method !== 'POST' || request.headers.origin !== expected ||
        request.headers.host !== '127.0.0.1:47863') {
      response.writeHead(403).end()
      return
    }
    const now = Date.now()
    status(now)
    if (!enabled()) return response.end('off')
    const [, kind, visit] = match
    if (current?.visit !== visit || current.kind !== kind) {
      const whatsapp = kind === 'WhatsApp'
      const warningMs = whatsapp ? 15000 : 10000
      const deadline = Math.max(now + (whatsapp ? 900000 : warningMs), quietUntil + warningMs)
      current = { kind, visit, deadline, warningMs, warned: false }
    }
    current.last = now
    if (kind !== 'lecture' && !current.warned && now >= current.deadline - current.warningMs) {
      current.warned = true
      warn(kind)
    }
    if (kind !== 'lecture' && now >= current.deadline) {
      reset()
      return response.end('close')
    }
    response.end('stay')
  })
  server.on('error', () => { unavailable = true })
  server.listen(47863, '127.0.0.1')
  return {
    status, reset,
    newSession() { reset(); quietUntil = 0 },
    snooze() {
      quietUntil = Date.now() + 300000
      if (current) {
        current.deadline = quietUntil + current.warningMs
        current.warned = false
      }
    },
    stop() { server.close() },
  }
}
module.exports = { browserBridge }
