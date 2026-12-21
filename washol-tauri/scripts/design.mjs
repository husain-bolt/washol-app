import { spawnSync } from 'node:child_process'

const windows = process.platform === 'win32'
const result = spawnSync(windows ? 'py' : 'python3', [
  ...(windows ? ['-3'] : []), '../design-system/washol/build-preview.py', ...process.argv.slice(2)
], { stdio: 'inherit' })
if (result.error) console.error(result.error.message)
process.exitCode = result.status ?? 1
