// Put into the game page by the gate. Checks the pass now and then; when it has run out, covers
// the game with a polite note. (The game is open source: this is a turnstile, not a vault.)
;(() => {
  const check = async () => {
    try {
      const r = await fetch('/api/status', { credentials: 'same-origin', cache: 'no-store' })
      if (!r.ok) return
      const s = await r.json()
      if (s.active) {
        if (s.expiresAt) {
          const ms = Date.parse(s.expiresAt) - Date.now()
          if (ms < 60_000) setTimeout(check, Math.max(1000, ms + 500))
        }
        return
      }
      if (document.pointerLockElement) document.exitPointerLock()
      const d = document.createElement('div')
      d.setAttribute('role', 'dialog')
      d.style.cssText =
        'position:fixed;inset:0;z-index:2147483647;display:grid;place-items:center;background:rgba(0,4,2,.94);color:#b8ffcf;font:16px/1.6 ui-monospace,Menlo,Consolas,monospace;text-align:center;padding:1rem'
      d.innerHTML =
        '<div><h2 style="font:800 2.4rem ui-monospace,Menlo,monospace;color:#39ff7a;text-shadow:0 0 12px #39ff7a;margin:0 0 .5rem">NO CARRIER</h2>' +
        '<p>&gt; your tokens have run out.</p>' +
        '<p><a href="/" style="color:#00e5ff">&gt; back to the gate</a> &nbsp; ' +
        '<a href="' + s.repoUrl + '" style="color:#00e5ff">&gt; or run it at home for free</a></p></div>'
      document.body.append(d)
      clearInterval(timer)
    } catch {
      /* offline: let them play */
    }
  }
  const timer = setInterval(check, 60_000)
  check()
})()
