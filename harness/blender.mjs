#!/usr/bin/env node
// Talks to Blender through the Blender Lab "MCP" add-on's socket bridge (the same bridge an MCP
// client uses), so scripts and agents can build and inspect assets in Blender from the shell.
//
//   node blender.mjs status                      is a bridge listening? which Blender, which file?
//   node blender.mjs exec  "<python>"            run Python in Blender; set `result = {...}` to return data
//   node blender.mjs run   <file.py> [k=v ...]   run a Python file; k=v pairs arrive as the dict ARGS
//   node blender.mjs shot  <out.png> [w h]       render the scene from the active camera to a PNG
//   node blender.mjs serve [port]                start a headless Blender with the bridge (blocks)
//
// Port: --port N or BLENDER_MCP_PORT. Default 9876 is the Blender the user has open (add-on enabled,
// online access allowed); `serve` uses 9877 by default so it never collides with it.
import net from 'node:net'
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'

const BLENDER = process.env.BLENDER || '/Applications/Blender.app/Contents/MacOS/Blender'
const argv = process.argv.slice(2)
const pi = argv.indexOf('--port')
const PORT = Number(pi >= 0 ? argv.splice(pi, 2)[1] : process.env.BLENDER_MCP_PORT || 9876)

export function execute(code, port = PORT, timeoutMs = 600000) {
  return new Promise((resolve, reject) => {
    const sock = net.connect(port, '127.0.0.1')
    const chunks = []
    const timer = setTimeout(() => { sock.destroy(); reject(new Error(`timed out after ${timeoutMs} ms`)) }, timeoutMs)
    sock.on('connect', () => sock.write(JSON.stringify({ type: 'execute', code, strict_json: false }) + '\0'))
    sock.on('data', (d) => {
      chunks.push(d)
      const all = Buffer.concat(chunks)
      const end = all.indexOf(0)
      if (end >= 0) { clearTimeout(timer); sock.end(); try { resolve(JSON.parse(all.subarray(0, end).toString('utf8'))) } catch (e) { reject(e) } }
    })
    sock.on('error', (e) => { clearTimeout(timer); reject(new Error(`no Blender bridge on port ${port} (${e.code}). Open Blender with the MCP add-on enabled, or run: node blender.mjs serve`)) })
  })
}

function show(r) {
  if (r.stdout) process.stdout.write(r.stdout.endsWith('\n') ? r.stdout : r.stdout + '\n')
  if (r.stderr) process.stderr.write(r.stderr)
  if (r.status !== 'ok') { console.error(r.message || JSON.stringify(r)); process.exit(1) }
  if (r.result && Object.keys(r.result).length) console.log(JSON.stringify(r.result, null, 2))
}

const [command, ...rest] = argv
if (command === 'status') {
  show(await execute('import bpy\nresult = {"blender": bpy.app.version_string, "file": bpy.data.filepath, "background": bpy.app.background, "objects": len(bpy.data.objects), "scene": bpy.context.scene.name}'))
} else if (command === 'exec') {
  show(await execute(rest.join(' ')))
} else if (command === 'run') {
  const file = path.resolve(rest[0])
  const args = Object.fromEntries(rest.slice(1).map((kv) => { const i = kv.indexOf('='); const v = kv.slice(i + 1); return [kv.slice(0, i), v !== '' && !isNaN(Number(v)) ? Number(v) : v] }))
  const code = `ARGS = ${JSON.stringify(args)}\n__file__ = ${JSON.stringify(file)}\n` + fs.readFileSync(file, 'utf8')
  show(await execute(code))
} else if (command === 'shot') {
  const out = path.resolve(rest[0] || 'blender.png')
  const [w, h] = [Number(rest[1] || 1280), Number(rest[2] || 720)]
  show(await execute(`import bpy\ns = bpy.context.scene\ns.render.resolution_x, s.render.resolution_y, s.render.resolution_percentage = ${w}, ${h}, 100\ns.render.image_settings.file_format = 'PNG'\ns.render.filepath = ${JSON.stringify(out)}\nif s.camera is None:\n    raise RuntimeError("the scene has no active camera")\nbpy.ops.render.render(write_still=True)\nresult = {"png": ${JSON.stringify(out)}, "engine": s.render.engine}`))
} else if (command === 'serve') {
  const port = Number(rest[0] || 9877)
  const child = spawn(BLENDER, ['--background', '--online-mode', '--command', 'blender_mcp', '--port', String(port)], { stdio: 'inherit' })
  child.on('exit', (c) => process.exit(c ?? 0))
} else if (command) {
  console.error(`unknown command "${command}"`); process.exit(2)
} else {
  console.log(fs.readFileSync(new URL(import.meta.url), 'utf8').split('\n').slice(1, 13).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'))
}
