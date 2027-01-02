const { spawn } = require('node:child_process')
const { createInterface } = require('node:readline')
const path = require('node:path')

// Query only the foreground window. Titles are matched locally for PWA/browser apps and never returned or saved.
// WM_CLOSE lets the selected window handle unsaved work and refuse the request.
const helper = String.raw`
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class StudyWindow {
  [StructLayout(LayoutKind.Sequential)]
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder text, int count);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT rect);
  [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
}
'@
$hosts = @('chrome', 'msedge', 'brave', 'firefox', 'opera', 'arc', 'vivaldi', 'ApplicationFrameHost', 'msedgewebview2', 'electron')
function Resolve-App([IntPtr]$handle, [string]$procName, [string[]]$apps) {
  $direct = $apps | Where-Object { $_ -ieq $procName } | Select-Object -First 1
  if ($direct) { return [string]$direct }
  if ($hosts -contains $procName) {
    $sb = New-Object System.Text.StringBuilder 256
    $null = [StudyWindow]::GetWindowText($handle, $sb, $sb.Capacity)
    $title = $sb.ToString()
    if ($title) {
      $titled = $apps | Where-Object { $title.IndexOf($_, [System.StringComparison]::OrdinalIgnoreCase) -ge 0 } | Select-Object -First 1
      if ($titled) { return [string]$titled }
    }
  }
  return ''
}
while ($null -ne ($line = [Console]::ReadLine())) {
  try {
    $request = $line | ConvertFrom-Json
    $handle = [StudyWindow]::GetForegroundWindow()
    [uint32]$ownerId = 0
    $null = [StudyWindow]::GetWindowThreadProcessId($handle, [ref]$ownerId)
    $name = (Get-Process -Id $ownerId).ProcessName
    $key = "$handle/$ownerId"
    if ($request.close) {
      $parts = "$($request.handle)".Split('/')
      $targetHandle = [IntPtr][int64]$parts[0]
      [uint32]$targetPid = 0
      if ([StudyWindow]::IsWindow($targetHandle)) {
        $null = [StudyWindow]::GetWindowThreadProcessId($targetHandle, [ref]$targetPid)
        $targetName = (Get-Process -Id $targetPid).ProcessName
        $targetKey = "$targetHandle/$targetPid"
        $resolved = Resolve-App $targetHandle $targetName @($request.name)
        if ($request.handle -eq $targetKey -and $resolved -ieq $request.name) {
          if (![StudyWindow]::PostMessage($targetHandle, 16, [IntPtr]::Zero, [IntPtr]::Zero)) { throw 'Close refused' }
        }
      }
    } else {
      $match = Resolve-App $handle $name $request.apps
      $rect = New-Object StudyWindow+RECT
      $null = [StudyWindow]::GetWindowRect($handle, [ref]$rect)
      $result = @{
        name = [string]$match
        handle = $key
        rect = @{ left = $rect.Left; top = $rect.Top; right = $rect.Right; bottom = $rect.Bottom }
      }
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
