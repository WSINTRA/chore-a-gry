// Command-line options as every runner reads them: `--name value` and `--flag`, each taken out of
// the arguments as it is read, so that what is left is the runner's own words.
export function options(argv = process.argv.slice(2)) {
  const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
  const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
  // `--client webgpu` (or HW_CLIENT) is still taken, for old command lines: WebGPU is the only
  // client; any other stops the run
  const client = flag('client', process.env.HW_CLIENT || 'webgpu')
  if (client !== 'webgpu') { console.error(`--client ${client}: the WebGL (Fyrox) client is retired; the game is the WebGPU client`); process.exit(2) }
  return { argv, flag, has }
}
