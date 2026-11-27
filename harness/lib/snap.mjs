// The game on a page, through window.hwTest (executor-wasm/main.js): its snapshot, its calls, its
// clock, and waiting on the game clock for the snapshot to show something.

// `stall`: the real seconds (a number, or one from the seconds waited) after which a wait whose
// game clock has not got there fails; left out, the page's own (20x the wait, at least 30 s)
export function game(page, { stall } = {}) {
  const snap = () => page.evaluate(() => window.hwTest.snapshot())
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  const clock = () => call('clock')
  // timed steps count the game's clock (`App::clock`: 1/60 s a frame under ?auto=test, not slowed
  // by `speed`), so that a run does not depend on the frame rate; a game that has stopped
  // running fails the step after a while of real time
  const wait = async (secs) => {
    const cap = typeof stall === 'function' ? stall(secs) : stall
    if (!(await call('after', secs, ...(cap === undefined ? [] : [cap])))) throw new Error(`the game clock stopped (waiting ${secs} s)`)
  }
  // a game command, as a scenario step names it
  const cmd = async (raw) => { await call('cmd', raw); await wait(0.08) }
  // every command the game knows (`App::commands`): a step named by one goes to the game
  const commands = async () => new Set(await call('commands'))
  // Looks at the snapshot every `every` s of game time until `test(s)` holds or `secs` of game
  // time have gone by (the game sends one every frame under ?auto=test). Resolves { ok, s }.
  const until = async (test, secs, every = 1 / 60) => {
    const limit = (await clock()) + secs
    let ok = false, s
    for (;;) {
      s = await snap(); ok = test(s)
      if (ok || (await clock()) >= limit) break
      await wait(every)
    }
    return { ok, s }
  }
  // lets a line of dialogue that is showing finish (at most `secs` of game time): three looks
  // in a row with none
  const quiet = async (secs) => {
    const limit = (await clock()) + secs
    let calm = 0
    while ((await clock()) < limit) {
      const s = await snap()
      calm = s.story_line ? 0 : calm + 1
      if (calm >= 3) break
      await wait(0.25)
    }
  }
  return { page, snap, call, clock, wait, cmd, commands, until, quiet }
}
