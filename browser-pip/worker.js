importScripts('routes.js')

async function check(message, sender) {
  if (!sender.tab || sender.frameId !== 0 || sender.id !== chrome.runtime.id) return
  const tab = await chrome.tabs.get(sender.tab.id)
  const kind = pipRoute(tab.url)
  if (!kind || kind !== message.kind || !tab.active || tab.pendingUrl ||
      !(await chrome.windows.get(tab.windowId)).focused) return
  const response = await fetch('http://127.0.0.1:47863/' + kind + '/' + message.visit, {
    method: 'POST', credentials: 'omit', redirect: 'error', signal: AbortSignal.timeout(1300),
  })
  if (!response.ok) return
  const result = await response.text()
  if (kind === 'lecture' || result !== 'close') return result
  const confirmed = await chrome.tabs.sendMessage(tab.id, message, { documentId: sender.documentId })
  if (!confirmed || !(await chrome.windows.get(tab.windowId)).focused) return
  const latest = await chrome.tabs.get(tab.id)
  if (latest.active && !latest.pendingUrl && latest.windowId === tab.windowId && pipRoute(latest.url) === kind) {
    await chrome.tabs.remove(tab.id)
  }
}
chrome.runtime.onMessage.addListener((message, sender, reply) => {
  check(message, sender).then(result => reply(result ?? null), () => reply(null))
  return true
})
