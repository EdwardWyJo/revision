// Draws the screens. Everything about questions, marking and progress is in the engine.
const $ = s => document.querySelector(s);
const page = $('#page'), top_ = $('#top'), pad = $('#pad'), tabs = $('#tabs');
const { instance } = await WebAssembly.instantiateStreaming(fetch('engine.wasm'));
const X = instance.exports, enc = new TextEncoder(), dec = new TextDecoder();
function ask(op, more = {}) {
  const b = enc.encode(JSON.stringify({ op, ...more })), p = X.alloc(b.length);
  new Uint8Array(X.memory.buffer, p, b.length).set(b);
  const r = X.call(p, b.length);
  return JSON.parse(dec.decode(new Uint8Array(X.memory.buffer, r, X.reply_len())));
}
const get = k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const put = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch { return false; } };
const day = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; };
const save = () => localStorage.setItem('progress', ask('state'));
const plural = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`;
const SUBJECTS = ['Maths', 'Further Maths', 'Physics', 'Computer Science'];
const dot = s => `<i class="dot" style="--c:var(--s${s})"></i>`;

// ---- tabs
const ICONS = {
  today: '<rect x="4" y="5" width="16" height="15" rx="3"/><path d="M4 10h16M8.5 3v4M15.5 3v4"/>',
  practice: '<path d="M5 19l1-4L16.5 4.5a2 2 0 0 1 3 3L9 18z"/><path d="M13 20h7"/>',
  cards: '<rect x="3.5" y="8" width="13" height="12" rx="2.5"/><path d="M8 4.5h10a2.5 2.5 0 0 1 2.5 2.5v9"/>',
};
let tab = 'today', q = null, focus = null, padPage = '123', caps = false, started = Date.now();
function bar() {
  tabs.innerHTML = [['today', 'Today'], ['practice', 'Practice'], ['cards', 'Cards']].map(([k, n]) =>
    `<button data-tab="${k}" class="${tab === k ? 'on' : ''}"><svg viewBox="0 0 24 24">${ICONS[k]}</svg>${n}</button>`).join('');
}
function show(name) {
  tab = name; q = null; focus = null; pad.hidden = true; tabs.hidden = false; bar(); page.scrollTop = 0;
  ({ today, practice, cards })[name]();
}

// ---- Today
function today() {
  const t = ask('today'), left = Math.max(0, t.goal - t.minutes);
  top_.innerHTML = '<h1>Today</h1>';
  const row = (act, c, title, sub) => `<button class="item" ${act}>${c}<span>${title}<small>${sub}</small></span><b class="muted">›</b></button>`;
  page.innerHTML = `
  <div class="card"><div style="display:flex;justify-content:space-between;align-items:baseline;margin-bottom:8px"><span class="big">${t.minutes} of ${t.goal} min</span><small>${t.streak ? plural(t.streak, 'day') + ' in a row' : ''}</small></div><div class="bar"><i style="width:${Math.min(100, t.minutes / t.goal * 100)}%"></i></div></div>
  ${get('run')?.run?.length ? `<button class="btn" data-act="resume" style="margin-bottom:12px">Carry on where you left off</button>` : ''}
  <h2>Your plan</h2><div class="card">
  ${t.cards ? row('data-act="cards"', dot(0), plural(t.cards, 'flashcard'), `About ${plural(t.cardMinutes, 'minute')}`) : ''}
  ${row(`data-act="mixed" data-n="${t.questions}"`, dot(1), `${t.questions} mixed questions`, t.didQuestions ? 'Done some today' : `About ${t.questionMinutes} minutes`)}
  </div>
  ${t.levelsSet ? '' : '<div class="card"><b>Tell it what you’ve been taught</b><p class="muted">Open a topic in Practice and choose how it’s going. Until then you’ll be asked about everything.</p></div>'}
  ${t.weak.length ? `<h2>Worth another look</h2><div class="card">${t.weak.map(w => row(`data-topic="${w.id}"`, dot(w.subject), w.name, w.accuracy == null ? 'You marked this as shaky' : `${Math.round(w.accuracy * 100)}% lately`)).join('')}</div>` : ''}
  <h2>Next exams</h2><div class="card">${t.exams.map(e => `<div class="item">${dot(e.subject)}<span>${e.name}<small>${e.date}, ${e.am ? 'morning' : 'afternoon'}</small></span><span class="big">${e.days}<small style="display:inline"> days</small></span></div>`).join('')}</div>`;
}

// ---- Practice
let subject = get('subject') ?? 0, openTopic = null;
function practice() {
  const s = ask('topics');
  top_.innerHTML = '<h1>Practice</h1>';
  page.innerHTML = `<div class="chips">${s.map((x, i) => `<button data-subject="${i}" class="${i === subject ? 'on' : ''}">${SUBJECTS[i]}</button>`).join('')}</div>
  <button class="btn" data-act="mixed" data-n="10" data-sub="${subject}">10 mixed questions</button>
  <h2>Topics</h2><div class="card">${s[subject].topics.map(t => `<details data-t="${t.id}" ${t.id === openTopic ? 'open' : ''}><summary><span>${t.name}<div class="bar" style="margin-top:7px"><i style="width:${Math.round(t.strength * 100)}%;background:var(--s${subject})"></i></div></span></summary>
  <p class="muted" style="font-size:15px">${t.covers}</p>
  <div class="lv">${['Not taught', 'Shaky', 'OK', 'Strong'].map((n, i) => { const v = [4, 1, 2, 3][i]; return `<button data-level="${v}" class="${t.level === v ? 'on' : ''}">${n}</button>`; }).join('')}</div>
  ${t.questions ? `<button class="btn quiet" data-topic="${t.id}" style="margin-bottom:14px">Practise this</button>` : ''}</details>`).join('')}</div>`;
}

// ---- Questions
const work = { mode: 'type', open: false, lines: [], ink: [], n: 0 };
let ink = null;
function keep() {
  if (!q) return;
  put('run', { run: q.kept, at: q.at, title: q.title });
  const all = get('working') ?? {};
  if (work.lines.length || work.ink.length) all[q.id] = { lines: ask('entries'), order: work.lines.map(l => l.id), ink: work.ink, when: Date.now() };
  else delete all[q.id];
  const ids = Object.keys(all).sort((a, b) => all[b].when - all[a].when);
  ids.slice(80).forEach(i => delete all[i]);
  put('working', all);
}
function begin(view) {
  q = view; focus = null; started = Date.now() - (q.secs || 0) * 1000;
  const w = get('working')?.[q.id];
  const m = Object.fromEntries(ask('working', { lines: w?.lines ?? {} }).map(x => [x.id, x.math]));
  work.lines = (w?.order ?? []).filter(i => i in m).map(id => ({ id, math: m[id] }));
  work.ink = w?.ink ?? []; work.open = !!w; work.n = work.lines.length ? Math.max(...work.lines.map(l => +l.id.slice(1))) + 1 : 0;
  tabs.hidden = true; page.scrollTop = 0; question();
}
function question() {
  if (q.none) return show('today');
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop">✕</button><div class="mid"><b>${q.name}</b><small>${q.title} · ${plural(q.marks, 'mark')}</small></div>`;
  const f = q.fields.map((f, i) => {
    let box;
    if (f.kind === 'choice') box = f.options.map((o, k) => `<button class="opt ${f.typed === String(k) ? 'on' : ''}" data-choice="${k}" data-i="${i}" ${q.done ? 'disabled' : ''}>${o}</button>`).join('');
    else if (f.kind === 'text') box = `<input class="entry ${f.mark}" data-i="${i}" value="${f.typed.replace(/&/g, '&amp;').replace(/"/g, '&quot;')}" placeholder="Type your answer" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" ${q.done ? 'disabled' : ''}>`;
    else box = `<button class="entry ${f.mark} ${focus === 'f' + i ? 'on' : ''}" data-entry="f${i}" ${q.done ? 'disabled' : ''}>${f.empty && focus !== 'f' + i ? `<span class="ph">${f.list ? 'Values, separated by commas' : 'Tap to answer'}</span>` : f.math}</button>`;
    const said = { right: 'Correct', wrong: f.note || (q.done ? 'Not right' : 'Not right yet'), unread: f.note }[f.mark];
    return `<div class="field">${f.label ? `<label>${f.label}</label>` : ''}<div class="${f.kind === 'maths' && f.unit ? 'withunit' : ''}">${box}${f.unit ? `<span>${f.unit}</span>` : ''}</div>
    ${said ? `<div class="note ${f.mark}">${f.note && f.mark === 'wrong' ? 'Not right. ' + f.note : said}</div>` : ''}${q.done && f.mark !== 'right' ? `<div class="note">Answer: ${f.answer}</div>` : ''}</div>`;
  }).join('');
  const last = q.at + 1 === q.of;
  page.innerHTML = `<div class="dots">${q.progress.map((p, i) => `<i class="${i === q.at && !p ? 'now' : ['', 'r', 'w'][p]}"></i>`).join('')}</div>
  <div class="card">${q.text}${q.figures}</div>
  <div class="work">${workHead()}<div id="workbody" ${work.open ? '' : 'hidden'}></div></div>
  ${f}
  ${q.done ? `<div class="verdict ${q.allRight ? 'right' : 'wrong'}">${q.allRight ? 'Correct' : 'Not this time'} · ${+q.got.toFixed(1)} of ${plural(q.marks, 'mark')}</div>` : ''}
  ${q.steps.length ? `<h2>${q.done ? 'Worked solution' : 'Hint'}</h2><div class="card">${q.steps.map(s => `<div class="step">${s}</div>`).join('')}</div>` : ''}
  ${q.done ? `<button class="btn" data-act="${last ? 'finish' : 'next'}">${last ? 'Finish' : 'Next question'}</button>`
    : `<button class="btn" data-act="check">Check</button><div class="two" style="margin-top:10px">${q.canHint ? '<button class="btn quiet" data-act="hint">Hint</button>' : ''}<button class="btn quiet" data-act="solution">Show solution</button></div>`}`;
  workBody(); keys();
}
const workHead = () => `<div class="head"><b>Working</b>${work.open ? `<div class="seg"><button data-mode="type" class="${work.mode === 'type' ? 'on' : ''}">Type</button><button data-mode="draw" class="${work.mode === 'draw' ? 'on' : ''}">Draw</button></div>` : ''}<button class="icon" data-act="work" aria-label="${work.open ? 'Close' : 'Open'} working">${work.open ? '⌃' : '＋'}</button></div>`;
function workBody() {
  const b = $('#workbody'); if (!b || !work.open) return;
  if (work.mode === 'type') {
    b.innerHTML = `<div class="lines">${work.lines.map(l => `<button class="ln ${focus === l.id ? 'on' : ''}" data-entry="${l.id}">${l.math}</button>`).join('')}</div>
    <div class="tools"><button data-act="line">New line</button>${work.lines.length ? '<button data-act="copyline">Copy last line</button><button data-act="dropline">Delete line</button>' : ''}</div>`;
  } else {
    b.innerHTML = `<canvas class="ink"></canvas><div class="tools"><button data-pen="pen">Pen</button><button data-pen="rub">Rubber</button><button data-act="undo">Undo</button><button data-act="wipe">Clear</button></div>`;
    sketch(b.querySelector('canvas'));
  }
}
let pen = 'pen';
function sketch(c) {
  const g = c.getContext('2d'), k = devicePixelRatio || 1, w = c.clientWidth, h = c.clientHeight;
  c.width = w * k; c.height = h * k; g.scale(k, k); g.lineCap = g.lineJoin = 'round';
  const draw = () => {
    g.clearRect(0, 0, w, h); g.strokeStyle = getComputedStyle(document.body).color; g.lineWidth = 2.2;
    for (const s of work.ink) {
      g.beginPath(); g.moveTo(s[0] , s[1]);
      if (s.length === 2) g.lineTo(s[0] + .1, s[1]);
      for (let i = 2; i < s.length; i += 2) {
        const nx = s[i + 2] ?? s[i], ny = s[i + 3] ?? s[i + 1];
        g.quadraticCurveTo(s[i], s[i + 1], (s[i] + nx) / 2, (s[i + 1] + ny) / 2);
      }
      g.stroke();
    }
  };
  let cur = null;
  const at = e => { const r = c.getBoundingClientRect(); return [Math.round((e.clientX - r.left) * 10) / 10, Math.round((e.clientY - r.top) * 10) / 10]; };
  const rub = ([x, y]) => { work.ink = work.ink.filter(s => { for (let i = 0; i < s.length; i += 2) if (Math.hypot(s[i] - x, s[i + 1] - y) < 12) return false; return true; }); };
  c.onpointerdown = e => { e.preventDefault(); c.setPointerCapture(e.pointerId); cur = []; if (pen === 'rub') rub(at(e)); else { cur = at(e); work.ink.push(cur); } draw(); };
  c.onpointermove = e => { if (!cur) return; const all = e.getCoalescedEvents?.() ?? []; for (const p of all.length ? all : [e]) pen === 'rub' ? rub(at(p)) : cur.push(...at(p)); draw(); };
  c.onpointerup = c.onpointercancel = () => { cur = null; keep(); };
  ink = draw; draw(); tool();
}
const tool = () => document.querySelectorAll('[data-pen]').forEach(b => b.classList.toggle('on', b.dataset.pen === pen));

// ---- maths keys
const K = (k, t, c = '') => [k, t, c];
const PAGES = {
  '123': v => [
    [K('frac', '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', 'f'), K('sqrt', '√', 'f'), K('pow', 'xⁿ', 'f'), K('²', 'x²', 'f'), K('π', 'π', 'f'), K('sci', '×10ⁿ', 'f')],
    [K('7', 7), K('8', 8), K('9', 9), K('(', '(', 'f'), K(')', ')', 'f'), K('del', '⌫', 'f')],
    [K('4', 4), K('5', 5), K('6', 6), K('×', '×', 'f'), K('÷', '÷', 'f'), K('left', '◀', 'f')],
    [K('1', 1), K('2', 2), K('3', 3), K('+', '+', 'f'), K('−', '−', 'f'), K('right', '▶', 'f')],
    [K('0', 0), K('.', '.'), v, K('=', '=', 'f'), K('exp', 'eˣ', 'f'), K('enter', focus?.[0] === 'w' ? '↵' : 'Done', 'go')]],
  'f(x)': () => [
    [['sin(', 'sin'], ['cos(', 'cos'], ['tan(', 'tan'], ['asin(', 'sin⁻¹'], ['acos(', 'cos⁻¹'], ['atan(', 'tan⁻¹']].map(k => K(...k, 'f')),
    [['sinh(', 'sinh'], ['cosh(', 'cosh'], ['tanh(', 'tanh'], ['ln(', 'ln'], ['log(', 'log'], ['del', '⌫']].map(k => K(...k, 'f')),
    [['abs', '|x|'], ['root', 'ⁿ√'], ['³', 'x³'], ['!', 'x!'], ['°', '°'], ['left', '◀']].map(k => K(...k, 'f')),
    [['≤', '≤'], ['≥', '≥'], ['<', '<'], ['>', '>'], ['≠', '≠'], ['right', '▶']].map(k => K(...k, 'f')),
    [['±', '±'], ['⇒', '⇒'], ['→', '→'], ['∫', '∫'], ['∞', '∞'], ['up', '▲'], ['down', '▼']].map(k => K(...k, 'f'))],
  'abc': () => ['qwertyuiop', 'asdfghjkl', 'zxcvbnm'].map((r, i) => [...(i === 2 ? [K('caps', '⇧', 'f')] : []), ...[...r].map(c => { const k = caps ? c.toUpperCase() : c; return K(k, k); }), ...(i === 2 ? [K('del', '⌫', 'f')] : [])])
    .concat([[['θ', 'θ'], ['λ', 'λ'], ['μ', 'μ'], ['σ', 'σ'], ['ω', 'ω'], ['φ', 'φ'], [',', ','], ['left', '◀'], ['right', '▶']].map(k => K(...k, 'f'))]),
};
function keys() {
  if (!focus || !q) { pad.hidden = true; return; }
  pad.hidden = false;
  const f = focus[0] === 'f' ? q.fields[+focus.slice(1)] : null;
  const v = f?.list ? K(',', ',') : K('x', '<math><mi>x</mi></math>');
  pad.innerHTML = `<div class="row switch">${Object.keys(PAGES).map(p => `<button data-pp="${p}" class="${p === padPage ? 'on' : 'f'}">${p}</button>`).join('')}<button class="f" data-key="hide" aria-label="Hide keys">⌄</button></div>`
    + PAGES[padPage](v).map(r => `<div class="row">${r.map(([k, t, c]) => `<button class="${c}" data-key="${k}">${t}</button>`).join('')}</div>`).join('');
}
function setFocus(id) {
  focus = id;
  if (id?.[0] === 'w') { ask('key', { entry: id, key: 'end' }); }
  refresh(); keys();
  document.querySelector(`[data-entry="${id}"]`)?.scrollIntoView({ block: 'nearest' });
}
// redraw only the entries, so the page doesn't jump
function refresh() {
  document.querySelectorAll('[data-entry]').forEach(b => {
    const id = b.dataset.entry, r = ask('key', { entry: id, key: '' });
    b.classList.toggle('on', id === focus);
    if (id[0] === 'w') work.lines.find(l => l.id === id).math = r.plain;
    b.innerHTML = id === focus ? r.math : r.empty && id[0] === 'f' ? `<span class="ph">${q.fields[+id.slice(1)].list ? 'Values, separated by commas' : 'Tap to answer'}</span>` : r.plain;
  });
}
function press(k) {
  if (k === 'hide') return setFocus(null);
  if (k === 'caps') { caps = !caps; return keys(); }
  if (k === 'enter') return focus[0] === 'w' ? newLine(false) : setFocus(null);
  ask('key', { entry: focus, key: k }); refresh(); stash();
  const b = document.querySelector(`[data-entry="${focus}"]`), c = b?.querySelector('.caret');
  if (c) { const x = c.getBoundingClientRect(), r = b.getBoundingClientRect(); if (x.right > r.right - 12) b.scrollLeft += x.right - r.right + 40; else if (x.left < r.left + 8) b.scrollLeft -= r.left - x.left + 40; }
}
let timer;
const stash = () => { clearTimeout(timer); timer = setTimeout(() => { if (q) { q.kept = ask('question').kept; keep(); } }, 400); };
function newLine(copy) {
  const id = 'w' + work.n++, from = work.lines.at(-1)?.id;
  const r = copy && from ? ask('copy', { entry: id, from }) : ask('key', { entry: id, key: '' });
  const i = focus?.[0] === 'w' && !copy ? work.lines.findIndex(l => l.id === focus) + 1 : work.lines.length;
  work.lines.splice(i, 0, { id, math: r.plain }); focus = id; workBody(); setFocus(id); stash();
}

// ---- Cards
let cardStart = 0;
function cards(c = ask('cards')) {
  top_.innerHTML = `<h1>Cards</h1>${c.of ? `<small>${c.at + 1} of ${c.of}</small>` : ''}`;
  if (c.none || c.finished) { page.innerHTML = `<div class="card"><b>${c.total ? 'All done' : 'Nothing due today'}</b><p class="muted">${c.total ? `You remembered ${c.good} of ${c.total}.` : 'Come back tomorrow, or practise some questions.'}</p></div>`; return; }
  if (!c.shown) cardStart = Date.now();
  page.innerHTML = `<div class="card flash"><small style="margin-bottom:16px">${c.topic}</small>${c.front}${c.shown ? `<hr>${c.back}` : ''}</div>
  ${c.shown ? `<div class="grades">${c.grades.map((g, i) => `<button data-grade="${i}">${g.name}<small>${g.when}</small></button>`).join('')}</div>` : '<button class="btn" data-act="flip">Show answer</button>'}`;
}

// ---- taps
const secs = () => Math.min(3600, (Date.now() - started) / 1000);
const ACT = {
  cards: () => show('cards'), flip: () => cards(ask('flip')),
  mixed: b => begin(ask('begin', { n: +b.dataset.n, ...(b.dataset.sub ? { subject: +b.dataset.sub } : {}) })),
  resume: () => begin(ask('question')),
  leave: () => { keep(); show('today'); },
  check: () => mark('check'), solution: () => mark('show'), hint: () => mark('hint'),
  next: () => begin(ask('go', { at: q.at + 1 })),
  finish: () => { const t = q.total; ask('end'); localStorage.removeItem('run'); q = null; focus = null; pad.hidden = true; tabs.hidden = false; top_.innerHTML = '<h1>Finished</h1>'; page.innerHTML = `<div class="card"><span class="big">${+t.got.toFixed(1)} of ${t.outOf} marks</span></div><button class="btn" data-tab="today">Back to Today</button>`; },
  work: () => { work.open = !work.open; if (!work.open && focus?.[0] === 'w') focus = null; question(); if (work.open && !work.lines.length && work.mode === 'type') newLine(false); },
  line: () => newLine(false), copyline: () => newLine(true),
  dropline: () => { const id = focus?.[0] === 'w' ? focus : work.lines.at(-1).id; ask('drop', { entry: id }); work.lines = work.lines.filter(l => l.id !== id); focus = null; workBody(); keys(); keep(); },
  undo: () => { work.ink.pop(); ink(); keep(); }, wipe: () => { work.ink = []; ink(); keep(); },
};
function mark(op) { focus = null; q = ask(op, { secs: secs() }); if (q.done) save(); keep(); question(); (page.querySelector('.verdict') ?? page.querySelector('.note'))?.scrollIntoView({ block: 'center' }); }
document.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b || b.closest('#pad')) return; const d = b.dataset;
  if (d.act) ACT[d.act](b);
  else if (d.tab) show(d.tab);
  else if (d.subject) { subject = +d.subject; put('subject', subject); practice(); }
  else if (d.topic) begin(ask('begin', { topic: d.topic }));
  else if (d.level) { openTopic = b.closest('details').dataset.t; const on = b.classList.contains('on'); ask('level', { topic: openTopic, level: on ? 0 : +d.level }); save(); const y = page.scrollTop; practice(); page.scrollTop = y; }
  else if (d.grade) { const r = ask('grade', { grade: +d.grade, secs: Math.round((Date.now() - cardStart) / 1000) }); save(); cards(r); }
  else if (d.entry) setFocus(d.entry);
  else if (d.choice) { ask('type', { field: +d.i, text: d.choice }); q.fields[+d.i].typed = d.choice; b.parentElement.querySelectorAll('.opt').forEach(o => o.classList.toggle('on', o === b)); stash(); }
  else if (d.mode) { work.mode = d.mode; if (focus?.[0] === 'w') focus = null; question(); }
  else if (d.pen) { pen = d.pen; tool(); }
});
// keys act on touch, not release, so fast typing isn't lost
pad.addEventListener('pointerdown', e => { const b = e.target.closest('button'); if (!b) return; e.preventDefault(); if (b.dataset.pp) { padPage = b.dataset.pp; keys(); } else press(b.dataset.key); });
document.addEventListener('input', e => { const i = e.target.dataset?.i; if (i != null) { ask('type', { field: +i, text: e.target.value }); q.fields[+i].typed = e.target.value; stash(); } });
document.addEventListener('focusin', e => { if (e.target.matches('input') && focus) { focus = null; refresh(); keys(); } });
document.addEventListener('visibilitychange', () => { if (document.hidden) { if (q) keep(); } else ask('day', { today: day() }); });

const kept = get('run');
const s = ask('start', { today: day(), seed: Date.now(), state: localStorage.getItem('progress'), run: kept?.run, at: kept?.at, title: kept?.title });
if (s.error) page.textContent = s.error; else show('today');
