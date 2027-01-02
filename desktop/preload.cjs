const { contextBridge, ipcRenderer } = require('electron')

contextBridge.exposeInMainWorld('traqoStudy', {
  windows: process.platform === 'win32',
  gaze(listener) {
    const receive = (_, x, y) => listener(x, y)
    ipcRenderer.on('study:gaze', receive)
    return () => ipcRenderer.removeListener('study:gaze', receive)
  },
  onLeap(listener) {
    const receive = (_, payload) => listener(payload)
    ipcRenderer.on('study:leap', receive)
    return () => ipcRenderer.removeListener('study:leap', receive)
  },
  onOpen(listener) {
    const receive = () => listener()
    ipcRenderer.on('study:open', receive)
    return () => ipcRenderer.removeListener('study:open', receive)
  },
  copyPrompt(text) {
    if (typeof text !== 'string' || text.length > 10000000 || location.hash === '#pip') return false
    return ipcRenderer.invoke('study:copy-prompt', text)
  },
  action: (type, value) => ipcRenderer.send('study:action', type, value),
  subscribe(listener) {
    const receive = (_, state) => listener(state)
    ipcRenderer.on('study:update', receive)
    ipcRenderer.send('study:action', 'ready')
    return () => ipcRenderer.removeListener('study:update', receive)
  },
})
