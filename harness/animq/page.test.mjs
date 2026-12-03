// node --test animq/page.test.mjs (or `node anim-quality.mjs --selftest`): the recorder's hold
// on the page's frames between scripts (page.mjs `holdFrames`), on a stand-in for the page.
import test from 'node:test'
import assert from 'node:assert/strict'
import { holdFrames } from './page.mjs'

// A page whose game asks for its next frame in each frame and hands over a snapshot (its frame
// number) in each: `tick(n)` is n frames of the browser; `ran` the game's frames so far.
function page() {
  const w = { queue: [], ran: 0, __hwReady: false }
  w.requestAnimationFrame = (cb) => { w.queue.push(cb); return w.queue.length }
  holdFrames(w)
  const game = () => { w.ran++; w.__hwSnap = { frame: w.ran }; w.requestAnimationFrame(game) }
  w.requestAnimationFrame(game)
  w.tick = (n) => { for (let i = 0; i < n; i++) for (const cb of w.queue.splice(0)) cb(0) }
  return w
}

test('the game is held from its first snapshot once ready until a script starts, however long that takes', () => {
  // (the harness comes to the page 3 browser frames after it is ready in one run, 40 in another)
  const at = [3, 40].map((late) => {
    const w = page()
    w.tick(7)
    assert.equal(w.ran, 7, 'not ready: its frames run (the game is loading, and steps nothing)')
    w.__hwReady = true
    w.tick(late)
    assert.equal(w.__hwSnap.frame, w.ran, 'the snapshot is read as it was written')
    return w.ran
  })
  assert.deepEqual(at, [8, 8], 'one frame after it said it was ready, and no more')
})

test('between two scripts the game does not move, and goes on from the same frame', () => {
  const ends = [2, 55].map((gap) => {
    const w = page()
    w.__hwReady = true
    w.tick(5)
    const h = w.__aqHold
    assert.equal(h.on, true)
    // a script of 10 frames (the recorder holds again in its last frame's snapshot)
    h.release()
    w.tick(1)
    const from = w.ran
    w.tick(9)
    h.on = true
    w.tick(gap)
    const held = w.ran - from
    // the next script
    h.release()
    w.tick(4)
    return [from, held, w.ran]
  })
  assert.deepEqual(ends[0], ends[1], 'the gap between the scripts is no frame of the game')
  assert.equal(ends[0][1], 9, 'the gap is no frame of the game')
  assert.equal(ends[0][2], ends[0][0] + 9 + 4, 'the second script took up where the first left off: its four frames, the next four')
})

test('everything the page asked a frame for while held is run when it is let go, in order, once', () => {
  const w = page()
  w.__hwReady = true
  w.tick(3)
  const seen = []
  w.requestAnimationFrame(() => seen.push('a'))
  w.requestAnimationFrame(() => seen.push('b'))
  w.tick(5)
  assert.deepEqual(seen, [])
  w.__aqHold.release()
  w.tick(3)
  assert.deepEqual(seen, ['a', 'b'])
})
