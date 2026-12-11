// The Pavement Proficiency (core/src/proficiency.rs): a council clipboard in the corner while a
// course is laid (the clock, the cones charged, each penalty flashed as it lands), STOP! big over
// the middle when the whistle goes, and the card at the finish (the grade, the time and what made
// it, his best, the three old lads' times to beat, F for another go). Nothing at all with no
// course laid; the rest of the HUD stays as it is.
const st = { el: null, pen_k: -1, ph: '' }

export function draw(j) {
  if (!st.el) {
    if (!j.on) return
    const el = document.createElement('div')
    el.id = 'prof'
    el.innerHTML = '<div class="clip"><div class="head">PAVEMENT PROFICIENCY</div><div class="clock"></div>' +
      '<div class="row"><b>CONES</b><span class="cones"></span></div><div class="pen"></div><div class="hint">RIDE THROUGH THE GATE</div></div>' +
      '<div class="stop">STOP!</div>' +
      '<div class="card"><div class="head">SKELBY BOROUGH COUNCIL<br><small>MOBILITY SCOOTER PROFICIENCY</small></div><b class="grade"></b><div class="time"></div><div class="sub"></div>' +
      '<div class="best"></div><table class="lads"></table><div class="again">F &nbsp;HAVE ANOTHER GO</div></div>'
    document.body.appendChild(el)
    st.el = el
  }
  const el = st.el, q = (s) => el.querySelector(s)
  el.style.display = j.on ? 'block' : 'none'
  if (!j.on) { st.pen_k = -1; st.ph = ''; return }
  const done = j.ph === 'done'
  q('.clip').style.display = done ? 'none' : 'block'
  q('.clock').textContent = `${j.time} s`
  q('.cones').textContent = j.cones
  q('.hint').style.display = j.hint ? 'block' : 'none'
  if (j.pen_k !== st.pen_k) {
    const first = st.pen_k < 0
    st.pen_k = j.pen_k
    const p = q('.pen'); p.textContent = j.pen; p.classList.remove('go'); void p.offsetWidth
    if (j.pen && !first) p.classList.add('go')
  }
  q('.stop').classList.toggle('on', !!j.whistle)
  if (j.ph !== st.ph) {
    st.ph = j.ph
    const c = q('.card'); c.classList.remove('go'); void c.offsetWidth
    if (done) c.classList.add('go')
  }
  if (done) {
    q('.grade').textContent = j.grade
    q('.grade').classList.toggle('dist', j.grade === 'DISTINCTION')
    q('.time').textContent = `${j.time} s`
    q('.sub').textContent = j.sub
    q('.best').textContent = j.best ? `YOUR BEST  ${j.best} s` : ''
    q('.lads').innerHTML = (j.lads || []).map(([n, t]) => `<tr><td>${n}</td><td>${t.toFixed(1)} s</td></tr>`).join('')
  }
}
