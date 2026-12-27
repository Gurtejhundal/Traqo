let visit = crypto.randomUUID()
let pending = false
let route
let scrollTimes = []
let lastY = window.scrollY

function reset() {
  visit = crypto.randomUUID()
  scrollTimes = []
  lastY = window.scrollY
}
function activeKind() {
  const kind = pipRoute(location.href)
  if (route !== kind) {
    reset()
    route = kind
  }
  if (kind === 'lecture') {
    const playing = [...document.querySelectorAll('video')].some(v => !v.paused && !v.ended && v.readyState >= 2)
    return playing ? kind : null
  }
  if (kind === 'Feed' && scrollTimes.length < 10) return null
  return kind
}
function recordScroll() {
  if (!document.hasFocus() || pipRoute(location.href) !== 'Feed') return
  const now = performance.now()
  if (now - (scrollTimes.at(-1) ?? -1000) < 900) return
  scrollTimes = scrollTimes.filter(time => now - time < 22000)
  scrollTimes.push(now)
}
window.addEventListener('wheel', event => {
  if (event.isTrusted && event.deltaY > 15) recordScroll()
}, { passive: true })
window.addEventListener('scroll', () => {
  if (window.scrollY - lastY > 100) {
    recordScroll()
    lastY = window.scrollY
  } else if (window.scrollY < lastY) lastY = window.scrollY
}, { passive: true })
window.addEventListener('blur', reset)
document.addEventListener('visibilitychange', reset)
async function sample() {
  if (pending || !chrome.runtime?.id || document.hidden || !document.hasFocus()) return
  const kind = activeKind()
  if (!kind) return
  pending = true
  try {
    const result = await chrome.runtime.sendMessage({ visit, kind })
    if (result === 'off') reset()
  } catch { /* The extension may have been reloaded. */ }
  finally { pending = false }
}
chrome.runtime.onMessage.addListener((message, sender, reply) => {
  reply(sender.id === chrome.runtime.id && document.hasFocus() && !document.hidden &&
    activeKind() === message.kind && message.visit === visit)
})
setInterval(sample, 800)
window.addEventListener('focus', sample)
sample()
