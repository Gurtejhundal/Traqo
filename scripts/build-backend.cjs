const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const python = process.env.TRAQO_BACKEND_PYTHON || path.join(root, '.venv-desktop', process.platform === 'win32' ? 'Scripts/python.exe' : 'bin/python');
const exeName = process.platform === 'win32' ? 'traqo-backend.exe' : 'traqo-backend';
const cargoExeName = process.platform === 'win32' ? 'traqo-server.exe' : 'traqo-server';
const mcpExeName = process.platform === 'win32' ? 'traqo-mcp.exe' : 'traqo-mcp';

function run(command, args) {
  const result = spawnSync(command, args, { cwd: root, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

// 1. Build the native Rust API/desktop server and read-only MCP server into dist/backend/traqo-backend/.
const cargoArgs = ['build', '--release', '--manifest-path', 'rust/Cargo.toml', '-p', 'traqo-server', '-p', 'traqo-mcp'];
if (process.env.CARGO_BUILD_TARGET) cargoArgs.push('--target', process.env.CARGO_BUILD_TARGET);
run('cargo', cargoArgs);

const builtDir = process.env.CARGO_BUILD_TARGET
  ? path.join(root, 'rust', 'target', process.env.CARGO_BUILD_TARGET, 'release')
  : path.join(root, 'rust', 'target', 'release');
const outBackendDir = path.join(root, 'dist', 'backend', 'traqo-backend');
fs.rmSync(outBackendDir, { recursive: true, force: true });
fs.mkdirSync(outBackendDir, { recursive: true });
const outBackendExe = path.join(outBackendDir, exeName);
fs.copyFileSync(path.join(builtDir, cargoExeName), outBackendExe);
const outMcpExe = path.join(outBackendDir, mcpExeName);
fs.copyFileSync(path.join(builtDir, mcpExeName), outMcpExe);
if (process.platform !== 'win32') {
  fs.chmodSync(outBackendExe, 0o755);
  fs.chmodSync(outMcpExe, 0o755);
}
console.log(`Packaged Rust backend: ${outBackendExe}`);
console.log(`Packaged Rust MCP: ${outMcpExe}`);

// 2. Build the lightweight layout-aware PDF helper (pdfplumber/pypdfium2 bridge).
run(python, [
  '-m', 'PyInstaller', '--noconfirm', '--clean', '--onedir', '--name', 'traqo-pdf-helper',
  '--distpath', 'dist/backend', '--workpath', 'build/pyinstaller-pdf', '--specpath', 'build',
  '--paths', 'backend', '--collect-all', 'pdfplumber', '--collect-all', 'pypdfium2',
  'backend/pdf_cli.py',
]);
