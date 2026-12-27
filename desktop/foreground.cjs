const { spawn } = require('node:child_process')
const { createInterface } = require('node:readline')
const path = require('node:path')

// Query only the foreground window. Never collect titles, URLs, keys or screen contents.
// WM_CLOSE lets the selected window handle unsaved work and refuse the request.
const helper = String.raw`
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class StudyWindow {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
}
'@
while ($null -ne ($line = [Console]::ReadLine())) {
  try {
    $request = $line | ConvertFrom-Json
    $handle = [StudyWindow]::GetForegroundWindow()
    [uint32]$ownerId = 0
    $null = [StudyWindow]::GetWindowThreadProcessId($handle, [ref]$ownerId)
    $name = (Get-Process -Id $ownerId).ProcessName
    $key = "$handle/$ownerId"
    if ($request.close) {
      if ($request.handle -eq $key -and $request.name -eq $name -and [StudyWindow]::GetForegroundWindow() -eq $handle) {
        if (![StudyWindow]::PostMessage($handle, 16, [IntPtr]::Zero, [IntPtr]::Zero)) { throw 'Close refused' }
      }
    } else {
      $match = $request.apps | Where-Object { $_ -eq $name } | Select-Object -First 1
      $result = @{name=[string]$match;handle=$key}
      [Console]::WriteLine(($result | ConvertTo-Json -Compress))
    }
  } catch { [Console]::WriteLine('{}') }
}
`

function foregroundMonitor() {
  let child
  let target
  let received = 0
  let failed = false
  function start() {
    const exe = path.join(process.env.SystemRoot, 'System32/WindowsPowerShell/v1.0/powershell.exe')
    const proc = spawn(exe, ['-NoProfile', '-NonInteractive', '-Command', helper], { windowsHide: true })
    child = proc
    proc.stderr.resume()
    const fail = () => {
      if (child === proc) failed = true
    }
    proc.stdin.on('error', fail)
    proc.on('error', fail)
    proc.on('exit', fail)
    createInterface({ input: proc.stdout }).on('line', line => {
      if (child !== proc) return
      try {
        const result = JSON.parse(line)
        received = Date.now()
        target = result.name ? result : null
      } catch { fail() }
    })
  }
  function send(data) {
    if (child?.stdin.writable) child.stdin.write(JSON.stringify(data) + '\n')
  }
  function stop() {
    child?.stdin.end()
    child = null
    target = null
    received = 0
    failed = false
  }
  return {
    sample(names) {
      if (!child) start()
      send({ apps: names })
      const stale = received && Date.now() - received > 2500
      return failed || stale ? { error: 'App detection unavailable' } : { target }
    },
    close({ handle, name }) { send({ close: true, handle, name }) },
    stop,
  }
}
module.exports = { foregroundMonitor }
