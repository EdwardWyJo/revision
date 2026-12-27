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
  papers: '<path d="M6 3.5h8l4.5 4.5v12.5H6z"/><path d="M13.5 3.5V8.5H18.5M9 13h6.5M9 16.5h6.5"/>',
  more: '<circle cx="5.5" cy="12" r="1.3"/><circle cx="12" cy="12" r="1.3"/><circle cx="18.5" cy="12" r="1.3"/>',
};
let tab = 'today', q = null, focus = null, padPage = '123', caps = false, started = Date.now();
function bar() {
  tabs.innerHTML = [['today', 'Today'], ["practice", "Practice"], ["papers", "Papers"], ["cards", "Cards"], ["more", "More"]].map(([k, n]) =>
    `<button data-tab="${k}" class="${tab === k ? 'on' : ''}"><svg viewBox="0 0 24 24">${ICONS[k]}</svg>${n}</button>`).join('');
}
function show(name) {
  tab = name; q = null; focus = null; pad.hidden = true; tabs.hidden = false; bar(); page.scrollTop = 0;
  ({ today, practice, cards, papers, more })[name]();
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
  ${t.written && !t.written.done ? row("data-act=\"written\"", dot(t.written.subject), "1 written question", `${t.written.topic}, ${plural(t.written.marks, "mark")}`) : ""}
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
  <div class="two" style="margin-top:10px"><button class="btn quiet" data-act="written" data-sub="${subject}">Written question</button><button class="btn quiet" data-act="tests">Timed test</button></div>
  <button class="btn quiet" data-act="mistakes" style="margin-top:10px">Questions you got wrong</button>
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
  if (q.paper) keepPaper(); else if (q.written) put("writing", { id: q.wid, text: q.answer }); else put("run", { run: q.kept, at: q.at, title: q.title });
  if (work.lines.length || work.ink.length) db.put("working", q.id, { lines: ask("entries"), order: work.lines.map(l => l.id), ink: work.ink });
  else db.del("working", q.id);
}
async function begin(view) {
  if (view.none) return show("today");
  if (view.error) return toast(view.error);
  const w = await db.get("working", view.id);
  q = view; focus = null; started = Date.now() - (q.secs || 0) * 1000;
  const m = Object.fromEntries(ask('working', { lines: w?.lines ?? {} }).map(x => [x.id, x.math]));
  work.lines = (w?.order ?? []).filter(i => i in m).map(id => ({ id, math: m[id] }));
  work.ink = w?.ink ?? []; work.open = !!w; work.mode = work.lines.length || !work.ink.length ? "type" : "draw"; work.n = work.lines.length ? Math.max(...work.lines.map(l => +l.id.slice(1))) + 1 : 0;
  tabs.hidden = true; page.scrollTop = 0; question();
}
function question() {
  if (q.paper) return paperScreen();
  if (q.written) return writtenScreen();
  if (q.none) return show("today");
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop">✕</button><div class="mid"><b>${q.name}</b><small>${q.title} · ${plural(q.marks, 'mark')}</small></div>${aids(q)}`;
  const f = q.fields.map((f, i) => {
    let box;
    if (f.kind === 'choice') box = f.options.map((o, k) => `<button class="opt ${f.typed === String(k) ? 'on' : ''}" data-choice="${k}" data-i="${i}" ${q.done ? 'disabled' : ''}>${o}</button>`).join('');
    else if (f.kind === 'text') box = `<input class="entry ${f.mark}" data-i="${i}" value="${f.typed.replace(/&/g, '&amp;').replace(/"/g, '&quot;')}" placeholder="Type your answer" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" ${q.done ? 'disabled' : ''}>`;
    else box = `<button class="entry ${f.mark} ${focus === 'f' + i ? 'on' : ''}" data-entry="f${i}" ${q.done ? 'disabled' : ''}>${f.empty && focus !== 'f' + i ? `<span class="ph">${f.list ? 'Values, separated by commas' : 'Tap to answer'}</span>` : f.math}</button>`;
    const said = { right: 'Correct', wrong: f.note || (q.done ? 'Not right' : 'Not right yet'), unread: f.note }[f.mark];
    return `<div class="field">${f.label ? `<label>${f.label}</label>` : ''}<div class="${f.kind === 'maths' && f.unit ? 'withunit' : ''}">${box}${f.unit ? `<span>${f.unit}</span>` : ''}</div>
    ${said ? `<div class="note ${f.mark}">${f.note && f.mark === 'wrong' ? 'Not right. ' + f.note : said}</div>` : ''}${q.done && f.mark !== 'right' ? `<div class="note">Answer: ${f.answer}</div>` : ''}</div>`;
  }).join('');
  const last = q.at + 1 === q.of, T = get("test");
  if (T && !q.done) top_.querySelector(".mid small").innerHTML = `Question ${q.at + 1} of ${q.of} · ${plural(q.marks, "mark")} · <span id="clock">${time(T.left)}</span>`;
  page.innerHTML = `<div class="dots">${q.progress.map((p, i) => `<i class="${i === q.at && !p ? 'now' : ['', 'r', 'w'][p]}"></i>`).join('')}</div>
  <div class="card">${q.text}${q.figures}</div>
  <div class="work">${workHead()}<div id="workbody" ${work.open ? '' : 'hidden'}></div></div>
  ${f}
  ${q.done ? `<div class="verdict ${q.allRight ? 'right' : 'wrong'}">${q.allRight ? 'Correct' : 'Not this time'} · ${+q.got.toFixed(1)} of ${plural(q.marks, 'mark')}</div>` : ''}
  ${q.steps.length ? `<h2>${q.done ? 'Worked solution' : 'Hint'}</h2><div class="card">${q.steps.map(s => `<div class="step">${s}</div>`).join('')}</div>` : ''}
  ${T && !q.done ? `<div class="two"><button class="btn quiet" data-goto="${q.at - 1}" ${q.at ? "" : "disabled"}>Previous</button>${last ? "<button class=\"btn\" data-act=\"handin\">Hand in</button>" : `<button class="btn" data-goto="${q.at + 1}">Next</button>`}</div>` : q.done ? `<button class="btn" data-act="${last ? 'finish' : 'next'}">${last ? 'Finish' : 'Next question'}</button>`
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
const seeEntry = () => focus && document.querySelector(`main [data-entry="${focus}"]`)?.scrollIntoView({ block: "nearest" });
function keys() {
  document.body.classList.toggle("typing", !!focus);
  if (!focus || !q) { pad.hidden = true; return; }
  pad.hidden = false;
  const f = focus[0] === "f" ? q.fields[+focus.slice(1)] : null;
  const v = f?.list ? K(',', ',') : K('x', '<math><mi>x</mi></math>');
  pad.innerHTML = `<div class="row switch">${Object.keys(PAGES).map(p => `<button data-pp="${p}" class="${p === padPage ? 'on' : 'f'}">${p}</button>`).join('')}<button class="f" data-key="hide" aria-label="Hide keys">⌄</button></div>`
    + PAGES[padPage](v).map(r => `<div class="row">${r.map(([k, t, c]) => `<button class="${c}" data-key="${k}">${t}</button>`).join('')}</div>`).join('');
}
function setFocus(id) {
  focus = id;
  if (id?.[0] === 'w') { ask('key', { entry: id, key: 'end' }); }
  refresh(); keys();
  seeEntry();
}
// redraw only the entries, so the page doesn't jump
function refresh() {
  document.querySelectorAll('[data-entry]').forEach(b => {
    const id = b.dataset.entry, r = ask('key', { entry: id, key: '' });
    b.classList.toggle('on', id === focus);
    if (id[0] === 'w') { if (r.empty) r.plain = '&nbsp;'; work.lines.find(l => l.id === id).math = r.plain; }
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
const stash = () => { clearTimeout(timer); timer = setTimeout(() => { if (q) { if (!q.paper && !q.written) q.kept = ask("question").kept; keep(); } }, 400); };
function newLine(copy) {
  const id = 'w' + work.n++, from = work.lines.at(-1)?.id;
  const r = copy && from ? ask('copy', { entry: id, from }) : ask('key', { entry: id, key: '' });
  const i = focus?.[0] === 'w' && !copy ? work.lines.findIndex(l => l.id === focus) + 1 : work.lines.length;
  work.lines.splice(i, 0, { id, math: r.plain }); focus = id; workBody(); setFocus(id); stash();
}

// ---- Cards
let cardStart = 0;
function cards(c = ask('cards')) {
  top_.innerHTML = `<h1>Cards</h1>${c.of ? `<small>${c.at + 1} of ${c.of}</small>` : ''}<button class="use" data-act="newcard">New card</button>`;
  if (c.none || c.finished) { page.innerHTML = `<div class="card"><b>${c.total ? 'All done' : 'Nothing due today'}</b><p class="muted">${c.total ? `You remembered ${c.good} of ${c.total}.` : 'Come back tomorrow, or practise some questions.'}</p></div>`; return; }
  if (!c.shown) cardStart = Date.now();
  page.innerHTML = `<div class="card flash"><small style="margin-bottom:16px">${c.topic}</small>${c.front}${c.shown ? `<hr>${c.back}` : ''}</div>
  ${c.shown ? `<div class="grades">${c.grades.map((g, i) => `<button data-grade="${i}">${g.name}<small>${g.when}</small></button>`).join('')}</div>` : '<button class="btn" data-act="flip">Show answer</button>'}`;
}

// ---- taps
const secs = () => Math.min(3600, (Date.now() - started) / 1000);
const ACT = {
  cards: () => show('cards'), flip: () => cards(ask('flip')),
  mixed: b => { localStorage.removeItem("test"); return begin(ask('begin', { n: +b.dataset.n, ...(b.dataset.sub ? { subject: +b.dataset.sub } : {}) })); },
  resume: () => { begin(ask("question")); if (get("test")) testClock(); },
  leave: () => { keep(); const p = q.paper; stopClock(); show(p ? "papers" : "today"); },
  check: () => mark('check'), solution: () => mark('show'), hint: () => mark('hint'),
  next: () => begin(ask('go', { at: q.at + 1 })),
  finish: () => { const t = q.total; ask("end"); localStorage.removeItem("run"); localStorage.removeItem("test"); q = null; focus = null; pad.hidden = true; tabs.hidden = false; top_.innerHTML = '<h1>Finished</h1>'; page.innerHTML = `<div class="card"><span class="big">${+t.got.toFixed(1)} of ${t.outOf} marks</span></div><button class="btn" data-tab="today">Back to Today</button>`; },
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
  else if (d.topic) localStorage.removeItem("test"), begin(ask('begin', { topic: d.topic }));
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

// ---- storage on the phone, for papers, booklets and working
const db = {
  open: () => db.p ??= new Promise((ok, no) => { const r = indexedDB.open('revision', 1); r.onupgradeneeded = () => ['files', 'working', 'papers'].forEach(s => r.result.createObjectStore(s)); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); }),
  run: async (s, mode, f) => { const d = await db.open(); return new Promise((ok, no) => { const t = d.transaction(s, mode), r = f(t.objectStore(s)); t.oncomplete = () => ok(r.result); t.onerror = t.onabort = () => no(t.error); }); },
  get: (s, k) => db.run(s, 'readonly', o => o.get(k)),
  put: (s, k, v) => db.run(s, 'readwrite', o => o.put(v, k)).catch(() => toast('Your phone is out of space, so that wasn’t saved')),
  del: (s, k) => db.run(s, 'readwrite', o => o.delete(k)),
  keys: s => db.run(s, 'readonly', o => o.getAllKeys()),
};
function toast(t) { document.querySelector('.toast')?.remove(); const d = document.createElement('div'); d.className = 'toast'; d.setAttribute('role', 'status'); d.textContent = t; document.body.append(d); setTimeout(() => d.remove(), 4500); }

// ---- PDFs
let pdfCode; const docs = new Map();
async function openDoc(key) {
  if (docs.has(key)) return docs.get(key);
  const bytes = await db.get('files', key); if (!bytes) return null;
  pdfCode ??= WebAssembly.compileStreaming(fetch('pdf.wasm'));
  const e = (await WebAssembly.instantiate(await pdfCode)).exports, b = new Uint8Array(bytes), p = e.alloc(b.length);
  new Uint8Array(e.memory.buffer, p, b.length).set(b);
  const doc = { n: e.open(p, b.length), shape: i => e.shape(i), draw(i, w) { const r = e.draw(i, w); return r ? new ImageData(new Uint8ClampedArray(e.memory.buffer.slice(r, r + e.width() * e.height() * 4)), e.width(), e.height()) : null; } };
  if (docs.size > 2) docs.delete(docs.keys().next().value);
  docs.set(key, doc); return doc;
}
async function store(key, data) {
  const b = new Uint8Array(data);
  if (!(b[0] === 37 && b[1] === 80 && b[2] === 68 && b[3] === 70)) throw Error('That isn’t a PDF');
  await db.put('files', key, b); docs.delete(key);
}
async function download(key, url) { const r = await fetch(url); if (!r.ok) throw Error('The website didn’t answer'); await store(key, await r.arrayBuffer()); }
const TRIM = key => /^(ma|fm|fs|d1|maths-book)/.test(key) ? .055 : .035;
// one page with arrows; `ink` lets you write on it
async function viewer(host, key, page, { onpage, inks, wide } = {}) {
  const doc = await openDoc(key); if (!host.isConnected) return;
  if (!doc || !doc.n) { host.innerHTML = '<div class="card">This file couldn’t be opened.</div>'; return; }
  let i = Math.max(0, Math.min(doc.n - 1, page - 1)), zoom = wide ? 1.7 : 1, writing = false;
  host.innerHTML = `<div class="flip"><button data-v="-1" aria-label="Previous page">‹</button><span></span><button data-v="1" aria-label="Next page">›</button><i></i>${inks ? '<button data-v="ink">Write on it</button><button data-v="undo" hidden>Undo</button>' : ''}<button data-v="zoom">Zoom</button></div><div class="sheet"><div class="paper"><canvas></canvas><canvas class="over"></canvas></div></div>`;
  const [c, o] = host.querySelectorAll('canvas'), sheet = host.querySelector('.sheet'), box = host.querySelector('.paper'), t = TRIM(key);
  const g = o.getContext('2d');
  const strokes = () => (inks[i + 1] ??= []);
  const drawInk = () => { g.clearRect(0, 0, o.width, o.height); if (!inks) return; g.strokeStyle = '#1238b8'; g.lineWidth = o.width / 330; g.lineCap = g.lineJoin = 'round'; for (const s of strokes()) { g.beginPath(); g.moveTo(s[0] * o.width, s[1] * o.width); if (s.length === 2) g.lineTo(s[0] * o.width + 1, s[1] * o.width); for (let k = 2; k < s.length; k += 2) g.lineTo(s[k] * o.width, s[k + 1] * o.width); g.stroke(); } };
  const paint = () => {
    host.querySelector('span').textContent = `Page ${i + 1} of ${doc.n}`;
    const w = sheet.clientWidth * zoom, full = w / (1 - 2 * t), h = full * doc.shape(i);
    box.style.cssText = `width:${w}px;height:${h * (1 - 1.1 * t)}px`;
    for (const x of [c, o]) x.style.cssText = `width:${full}px;height:${h}px;left:${-full * t}px;top:${-h * t * .55}px`;
    const px = Math.round(Math.min(2400, full * Math.min(3, devicePixelRatio || 1)));
    const at = i; requestAnimationFrame(() => setTimeout(() => { if (at !== i) return; const m = doc.draw(i, px); if (!m) return; c.width = o.width = m.width; c.height = o.height = m.height; c.getContext('2d').putImageData(m, 0, 0); drawInk(); }));
  };
  host.goto = p => { i = Math.max(0, Math.min(doc.n - 1, p - 1)); sheet.scrollTo(0, 0); paint(); onpage?.(i + 1); };
  host.onclick = e => { const v = e.target.closest('[data-v]')?.dataset.v; if (!v) return; if (v === 'zoom') { zoom = zoom > 1 ? 1 : 1.7; paint(); } else if (v === 'ink') { writing = !writing; o.style.pointerEvents = writing ? 'auto' : ''; box.classList.toggle('writing', writing); e.target.classList.toggle('on', writing); host.querySelector('[data-v=undo]').hidden = !writing; } else if (v === 'undo') { strokes().pop(); drawInk(); keep(); } else host.goto(i + 1 + +v); };
  let cur = null; const at = e => { const r = o.getBoundingClientRect(); return [+((e.clientX - r.left) / r.width).toFixed(4), +((e.clientY - r.top) / r.width).toFixed(4)]; };
  o.onpointerdown = e => { if (!writing) return; e.preventDefault(); try { o.setPointerCapture(e.pointerId); } catch {} cur = at(e); strokes().push(cur); drawInk(); };
  o.onpointermove = e => { if (!cur) return; const all = e.getCoalescedEvents?.() ?? []; for (const p of all.length ? all : [e]) cur.push(...at(p)); drawInk(); };
  o.onpointerup = o.onpointercancel = () => { if (cur) { cur = null; keep(); } };
  paint(); seeEntry();
}

// ---- panels over the question: calculator and booklet
const over = $('#over');
const aids = x => `${x.calculator ? '<button class="icon" data-act="calc" aria-label="Calculator"><svg viewBox="0 0 24 24"><rect x="5" y="3" width="14" height="18" rx="2.5"/><path d="M8.5 7h7M8.5 12h.01M12 12h.01M15.5 12h.01M8.5 16.5h.01M12 16.5h.01M15.5 16.5h.01"/></svg></button>' : ''}<button class="icon" data-act="book" aria-label="Formula booklet"><svg viewBox="0 0 24 24"><path d="M12 6c-2-1.6-5-2-8-1.8V19c3-.2 6 .2 8 1.8 2-1.6 5-2 8-1.8V4.200c-3-.2-6 .2-8 1.800zM12 6v14.500"/></svg></button>`;
function closeOver() { over.hidden = true; over.innerHTML = ''; }
let calcKeys;
function calculator(more = {}) {
  if (q && !q.calculator) return;
  calcKeys ??= ask('keys');
  const first = !over.querySelector('.ckeys');
  const c = ask('calc', first && !calculator.loaded ? { saved: get('calc'), ...more } : more); calculator.loaded = true; put('calc', c.saved);
  if (first) {
    over.hidden = false; over.className = 'calc';
    over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close calculator">✕</button><b></b><small></small><button data-act="useans" class="use">Use answer</button></div><div class="cscreen"></div><div class="ckeys"></div>`;
    over.querySelector('.ckeys').addEventListener('pointerdown', e => { const b = e.target.closest('button'); if (b) { e.preventDefault(); calculator({ press: b.dataset.ck }); } });
  }
  over.querySelector('.ohead b').textContent = c.title; over.querySelector('.ohead small').textContent = c.deg ? 'Degrees' : 'Radians';
  over.querySelector('.use').hidden = !q || !focus;
  const scr = over.querySelector('.cscreen'), was = scr.scrollTop;
  const cell = ([id, m, f]) => id ? `<td><button data-ct="${id}" class="${f ? 'on' : ''}">${m || '&nbsp;'}</button></td>` : `<td>${m}</td>`;
  scr.innerHTML = c.rows.map(r => ({
    text: () => `<div class="ct">${r.html}</div>`, error: () => `<div class="ce" role="alert">${r.html}</div>`,
    input: () => `<div class="ci">${r.label ? `<label>${r.label}</label>` : ''}<button data-ct="${r.id}" class="entry ${r.focus ? 'on' : ''}">${r.math}</button></div>`,
    pick: () => `<div class="chips">${r.options.map((o, i) => `<button data-ct="pick:${r.id}:${i}" class="${i === r.selected ? 'on' : ''}">${o}</button>`).join('')}</div>`,
    grid: () => `<div class="scroll"><table>${r.head.length ? `<tr>${r.head.map(h => `<th>${h}</th>`).join('')}</tr>` : ''}${r.cells.map(x => `<tr>${x.map(cell).join('')}</tr>`).join('')}</table></div>`,
    out: () => `<div class="co"><span>${r.label}</span><span class="v">${r.math}</span></div>`,
    past: () => `<button class="cp" data-ct="${r.id}"><span>${r.math}</span><span class="v">${r.result}</span></button>`,
    button: () => `<button class="cb" data-ct="${r.id}"><span>${r.note}</span>${r.math}</button>`,
    graph: () => plot(r.graph),
  })[r.row]()).join('');
  scr.scrollTop = c.title === 'Calculate' ? scr.scrollHeight : was;
  scr.querySelector('.on.entry, td .on')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  over.querySelector('.ckeys').innerHTML = calcKeys.map(r => `<div class="row">${r.map(([id, l, s, a]) => { const t = c.shift && s ? s : c.alpha && a ? a : l; return `<button data-ck="${id}" class="${/^[0-9.]$/.test(id) ? 'num' : ''} ${id === 'exe' ? 'go' : ''} ${id === 'shift' && c.shift || id === 'alpha' && c.alpha || id === 'format' && c.decimal ? 'on' : ''}">${s || a ? `<small>${c.shift || c.alpha ? "&nbsp;" : `<i>${s}</i><u>${a}</u>`}</small>` : ""}${id === 'x' && t === 'x' ? '<math><mi>x</mi></math>' : t}</button>`; }).join('')}</div>`).join('');
}
function plot(g) {
  const W = 360, H = 250, X = x => (x - g.x[0]) / (g.x[1] - g.x[0]) * W, Y = y => H - (y - g.y[0]) / (g.y[1] - g.y[0]) * H;
  const nice = d => { const p = 10 ** Math.floor(Math.log10(d / 6)), m = d / 6 / p; return p * (m < 1.5 ? 1 : m < 3.5 ? 2 : m < 7.5 ? 5 : 10); };
  const ticks = ([a, b]) => { const s = nice(b - a), v = []; for (let k = Math.ceil(a / s); k * s <= b; k++) v.push(+(k * s).toPrecision(8)); return v; };
  const ax = Math.max(0, Math.min(W, X(0))), ay = Math.max(0, Math.min(H, Y(0)));
  return `<svg class="plot" viewBox="0 0 ${W} ${H}" role="img" aria-label="Graph"><defs><clipPath id="gc"><rect width="${W}" height="${H}"/></clipPath></defs>
  ${ticks(g.x).map(t => `<path class="gr" d="M${X(t)} 0V${H}"/>${t ? `<text x="${Math.min(W - 10, Math.max(10, X(t)))}" y="${Math.min(H - 4, ay + 13)}" text-anchor="middle">${t}</text>` : ''}`).join('')}
  ${ticks(g.y).map(t => `<path class="gr" d="M0 ${Y(t)}H${W}"/>${t ? `<text x="${ax > W - 30 ? ax - 4 : ax + 4}" y="${Y(t) + 4}" text-anchor="${ax > W - 30 ? 'end' : 'start'}">${t}</text>` : ''}`).join('')}
  <path class="ax" d="M0 ${ay}H${W}M${ax} 0V${H}"/><g clip-path="url(#gc)">${g.curves.map((c, i) => `<path class="cv c${i}" d="${c.map(p => 'M' + p.map(([x, y]) => `${X(x).toFixed(1)} ${Math.max(-900, Math.min(1200, Y(y))).toFixed(1)}`).join('L')).join('')}"/>`).join('')}
  ${g.points.map(([x, y]) => `<circle cx="${X(x)}" cy="${Y(y)}" r="3.5"/>`).join('')}</g></svg>`;
}
async function booklet(subject) {
  const b = ask('book', { subject }); over.hidden = false; over.className = 'book';
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close booklet">✕</button><b>${b.key ? 'Formula booklet' : 'Formulae to learn'}</b></div><div class="obody"></div>`;
  const body = over.querySelector('.obody');
  if (!b.key) { body.innerHTML = '<div class="pad16"><p class="muted">OCR doesn’t give you a booklet, so you need to learn these.</p>' + b.formulae + '</div>'; return; }
  if (!(await db.get('files', b.key))) {
    body.innerHTML = `<div class="pad16"><div class="card"><b>Get ${b.board}’s booklet</b><p class="muted">You only need to do this once. After that it works offline.</p></div>${getFile(b.key, b.url, b.board, b.fetches)}</div>`;
    over.again = () => booklet(subject); return;
  }
  const topic = q?.topicId;
  body.innerHTML = `<div class="pad16"><select class="entry" aria-label="Section">${b.sections.map(s => `<option value="${s.page}">${s.name}</option>`).join('')}</select></div><div class="vhost"></div>`;
  const here = b.sections.find(s => topic && s.topics.includes(topic)), sel = body.querySelector('select'), host = body.querySelector('.vhost');
  const start = here?.page ?? get('bookpage' + subject) ?? b.sections[0].page; if (here) sel.value = here.page;
  sel.onchange = () => host.goto(+sel.value);
  viewer(host, b.key, start, { onpage: p => { put('bookpage' + subject, p); const s = b.sections.filter(s => s.page <= p).at(-1); if (s) sel.value = s.page; } });
}
const getFile = (key, url, board, fetches) => fetches
  ? `<button class="btn" data-fetch="${key}" data-url="${url}">Download from ${board}</button>`
  : `<ol class="steps"><li>${url ? `<a href="${url}" target="_blank" rel="noopener">Open it on ${board}’s site</a>` : `Find it on <a href="https://www.ocr.org.uk/qualifications/as-and-a-level/computer-science-h046-h446-from-2015/assessment/" target="_blank" rel="noopener">${board}’s past paper page</a>`}</li><li>Tap Share, then Save to Files</li><li><label class="btn quiet">Choose the file<input type="file" accept="application/pdf,.pdf" data-put="${key}" hidden></label></li></ol>`;

// ---- Papers
let psub = get('psub') ?? 0, clock;
const stopClock = () => { clearInterval(clock); clock = null; };
async function papers() {
  const list = ask('papers', { subject: psub }), have = new Set(await db.keys('files')), done = get('papersdone') ?? {};
  if (tab !== 'papers' || q) return;
  top_.innerHTML = '<h1>Papers</h1>';
  const scores = ask('scores');
  page.innerHTML = `<div class="chips">${SUBJECTS.map((s, i) => `<button data-psub="${i}" class="${i === psub ? 'on' : ''}">${s}</button>`).join('')}</div>
  ${list.map(b => `<h2>${b.name} <small>${b.marks} marks, ${b.minutes} min</small></h2><div class="card">${b.papers.map(p => `<button class="item" data-paper="${p.id}"><span></span><span>${p.when}<small>${done[p.id] === 'open' ? 'Started' : done[p.id] ? done[p.id] : have.has(p.id + '-q') ? 'On this phone' : p.hasQuestions ? 'Not added yet' : 'You’ll need to find the question paper'}</small></span><b class="muted">›</b></button>`).join('')}</div>`).join('')}
  <h2>Add papers you’ve saved</h2><div class="card"><p class="muted">Choose as many PDFs as you like. They’re recognised by name, so don’t rename them. You can choose the whole papers folder from your computer once it’s on your phone.</p><label class="btn quiet">Choose files<input type="file" accept="application/pdf,.pdf" multiple data-many hidden></label></div>
  ${scores.length ? `<h2>Your scores</h2><div class="card">${scores.map(s => `<div class="item">${dot(s.subject)}<span>${s.name}<small>${s.series}${s.lost ? '. ' + s.lost : ''}</small></span><b>${s.marks}/${s.outOf}</b></div>`).join('')}</div>` : ''}`;
}
async function openPaper(id) {
  const p = ask('paper', { id }), have = new Set(await db.keys('files'));
  const rec = await db.get('papers', id);
  tabs.hidden = true; page.scrollTop = 0; q = null;
  top_.innerHTML = `<button class="icon" data-tab="papers" aria-label="Back">‹</button><div class="mid"><b>${p.name}</b><small>${p.when}</small></div>`;
  const hasQ = have.has(id + '-q'), hasM = have.has(id + '-m');
  page.innerHTML = `<div class="card"><span class="big">${p.marks} marks, ${p.minutes} minutes</span><p class="muted">${p.calculator ? 'You can use a calculator and the formula booklet.' : 'No calculator is allowed in this paper, so there isn’t one here.'}</p></div>
  ${hasQ ? `<button class="btn" data-start="${id}">${rec && !rec.finished ? (rec.marking ? 'Carry on marking' : 'Carry on') : 'Start'}</button>${rec ? `<button class="btn quiet" data-restart="${id}" style="margin-top:10px">Start again</button>` : ''}` : ''}
  ${hasQ ? '' : `<h2>Question paper</h2>${getFile(id + '-q', p.q, p.board, p.fetches && p.q)}`}
  ${hasM ? '' : `<h2>Mark scheme</h2>${p.m || !p.fetches ? getFile(id + '-m', p.m, p.board, p.fetches && p.m) : '<p class="muted">Pearson’s list doesn’t have one for this paper.</p>'}`}`;
  page.again = () => openPaper(id);
}
let P = null;
async function startPaper(id, fresh) {
  const p = ask('paper', { id }); let r = fresh ? null : await db.get('papers', id);
  if (fresh) for (const k of await db.keys('working')) if (String(k).startsWith(`p:${id}:`)) await db.del('working', k);
  if (!p.parts.length) p.parts = Array.from({ length: r?.count ?? 10 }, (_, i) => ({ label: String(i + 1), marks: null, page: 2 }));
  r ??= { left: p.minutes * 60, at: 0, text: {}, choice: {}, got: {}, inks: {}, pages: {}, mpage: 1 };
  if (r.finished) r = { ...r, finished: false, marking: true };
  P = { p, r, side: r.marking ? 'm' : 'q' };
  P.hasM = (await db.keys('files')).includes(id + '-m');
  put('papersdone', { ...get('papersdone'), [id]: 'open' });
  gotoPart(r.at); stopClock();
  if (!r.marking) clock = setInterval(() => { if (document.hidden) return; r.left--; const t = $('#clock'); if (t) { t.textContent = time(r.left); t.classList.toggle('late', r.left < 300); } if (r.left === 300) toast('5 minutes left'); if (r.left === 0) toast('Time’s up. You can carry on, but the clock will show how far over you are'); if (r.left % 15 === 0) keepPaper(); }, 1000);
}
const time = s => `${s < 0 ? '+' : ''}${Math.floor(Math.abs(s) / 60)}:${String(Math.abs(s) % 60).padStart(2, '0')}`;
const keepPaper = () => P && db.put('papers', P.p.id, P.r);
function gotoPart(i) {
  const { p, r } = P; clearTimeout(timer); r.at = Math.max(0, Math.min(p.parts.length - 1, i));
  const part = p.parts[r.at];
  begin({ paper: true, id: `p:${p.id}:${part.label}`, fields: [], subject: p.subject, calculator: p.calculator, secs: 0 }); keepPaper();
}
function paperScreen() {
  const { p, r } = P, part = p.parts[r.at], last = r.at === p.parts.length - 1, m = r.marking;
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop for now">✕</button><button class="mid" data-act="plist"><b>Question ${part.label} ▾</b><small>${part.marks ? plural(part.marks, 'mark') + (m ? '' : ' · ') : ''}${m ? '' : `<span id="clock" class="${r.left < 300 ? 'late' : ''}">${time(r.left)}</span>`}</small></button>${aids(q)}`;
  const text = r.text[part.label] ?? '', pick = r.choice[part.label];
  page.innerHTML = `${m ? `<div class="seg wide"><button data-side="q" class="${P.side === 'q' ? 'on' : ''}">Question</button><button data-side="m" class="${P.side === 'm' ? 'on' : ''}">Mark scheme</button></div>` : ''}
  <div id="view" class="vhost"></div>
  ${part.choice ? `<div class="abcd">${['A', 'B', 'C', 'D'].map(c => `<button data-abcd="${c}" class="${pick === c ? 'on' : ''}" ${m ? 'disabled' : ''}>${c}</button>`).join('')}</div>` : ''}
  <div class="work">${workHead()}<div id="workbody" ${work.open ? '' : 'hidden'}></div></div>
  ${part.choice ? '' : `<label class="field"><span>Written answer</span><textarea class="entry" rows="3" data-written ${m ? 'readonly' : ''} placeholder="${m ? 'Nothing written' : 'For explanations and descriptions'}">${text.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</textarea></label>`}
  ${m ? `<h2>Marks for question ${part.label}</h2>${part.marks ? `<div class="marks">${Array.from({ length: part.marks + 1 }, (_, i) => `<button data-got="${i}" class="${r.got[part.label] === i ? 'on' : ''}">${i}</button>`).join('')}</div>` : `<input class="entry" type="number" inputmode="numeric" min="0" max="${p.marks}" data-gotn value="${r.got[part.label] ?? ''}" placeholder="Marks">`}` : ''}
  <div class="two" style="margin-top:16px"><button class="btn quiet" data-part="${r.at - 1}" ${r.at ? '' : 'disabled'}>Previous</button>${last ? `<button class="btn" data-act="${m ? 'pdone' : 'pmark'}">${m ? 'Finish marking' : 'Finish paper'}</button>` : `<button class="btn" data-part="${r.at + 1}">Next</button>`}</div>`;
  const v = $('#view');
  if (m && P.side === 'm') P.hasM ? viewer(v, p.id + '-m', r.mpage, { onpage: n => { r.mpage = n; keepPaper(); } }) : v.innerHTML = '<div class="card">You haven’t added the mark scheme for this paper. You can still enter your marks.</div>';
  else viewer(v, p.id + '-q', r.pages[part.label] ?? part.page, { inks: r.inks, onpage: n => { r.pages[part.label] = n; } });
  workBody(); keys();
}
function paperList() {
  const { p, r } = P; over.hidden = false; over.className = 'book';
  const did = x => r.marking ? r.got[x.label] != null : r.text[x.label] || r.choice[x.label] || r.seen?.[x.label];
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close">✕</button><b>Questions</b></div><div class="obody pad16"><div class="marks">${p.parts.map((x, i) => `<button data-part="${i}" class="${i === r.at ? 'on' : did(x) ? 'did' : ''}">${x.label}</button>`).join('')}</div>${ask('paper', { id: p.id }).parts.length ? '' : '<button class="btn quiet" data-act="padd" style="margin-top:14px">Add a question</button>'}
  <button class="btn quiet" data-act="${r.marking ? 'pdone' : 'pmark'}" style="margin-top:14px">${r.marking ? 'Finish marking' : 'Finish paper'}</button></div>`;
}
function finishPaper() {
  const { p, r } = P, left = p.parts.filter(x => r.got[x.label] == null);
  if (p.parts[0].marks && left.length) return toast(`Still to mark: ${left.slice(0, 6).map(x => x.label).join(', ')}${left.length > 6 ? '…' : ''}`);
  const got = Object.values(r.got).reduce((a, b) => a + b, 0), lost = p.parts.filter(x => x.marks && r.got[x.label] < x.marks).map(x => `Q${x.label} (−${x.marks - r.got[x.label]})`);
  if (got > p.marks) return toast(`That’s more than ${p.marks} marks. Check what you’ve entered`);
  ask('score', { id: p.id, marks: got, outOf: p.marks, lost: lost.length ? 'Lost marks on ' + lost.slice(0, 8).join(', ') : '' }); save();
  r.finished = true; keepPaper(); put('papersdone', { ...get('papersdone'), [p.id]: `${got} of ${p.marks}` });
  q = null; focus = null; P = null; closeOver(); pad.hidden = true; tabs.hidden = false;
  top_.innerHTML = '<h1>Paper finished</h1>'; page.scrollTop = 0;
  page.innerHTML = `<div class="card"><span class="big">${got} of ${p.marks} marks</span><p class="muted">${Math.round(got / p.marks * 100)}%</p></div>${lost.length ? `<h2>Where you lost marks</h2><div class="card">${lost.map(l => `<div class="step">${l}</div>`).join('')}</div>` : ''}<button class="btn" data-tab="papers">Back to Papers</button>`;
}

// ---- More
async function more() {
  const s = ask('settings'), n = (await db.keys('files')).length;
  if (tab !== 'more' || q) return;
  top_.innerHTML = '<h1>More</h1>';
  page.innerHTML = `<div class="card"><button class="item" data-act="calc"><span></span><span>Calculator<small>For Maths, Further Maths and Physics</small></span><b class="muted">›</b></button>
  ${['Maths and Further Maths booklet', 'Physics booklet', 'Computer Science formulae'].map((t, i) => `<button class="item" data-bookof="${[0, 2, 3][i]}"><span></span><span>${t}</span><b class="muted">›</b></button>`).join('')}</div>
  <h2>Your day</h2><div class="card"><button class="item" data-act="dates"><span></span><span>Exam dates</span><b class="muted">›</b></button><label class="item"><span></span><span>Minutes a day</span><input class="entry num" type="number" inputmode="numeric" data-set="minutes" value="${s.minutes}"></label><label class="item"><span></span><span>New cards a day</span><input class="entry num" type="number" inputmode="numeric" data-set="newCards" value="${s.newCards}"></label></div>
  <h2>Your progress</h2><div class="card"><p class="muted">Progress is only kept on this phone. Save a copy now and then, or use one to move between your phone and computer.</p><button class="btn" data-act="export">Save a copy</button><label class="btn quiet" style="margin-top:10px">Load a copy<input type="file" accept="application/json,.json" data-import hidden></label></div>
  <p class="muted" style="margin-top:16px">${n ? `${plural(n, 'paper or booklet file')} saved on this phone.` : ''}</p><p class="muted">Version 0.3.0a</p>`;
}
Object.assign(ACT, {
  calc: () => calculator(), shut: closeOver, book: () => booklet(q.subject), plist: paperList,
  useans: () => { if (q && focus) { ask('useAnswer', { entry: focus }); closeOver(); refresh(); stash(); } },
  pmark: () => { if (!confirm('Finish the paper and start marking?')) return; stopClock(); P.r.marking = true; P.side = 'm'; closeOver(); gotoPart(0); },
  pdone: finishPaper, padd: () => { const n = P.p.parts.length + 1; P.p.parts.push({ label: String(n), marks: null, page: 2 }); P.r.count = n; keepPaper(); paperList(); },
  export: async () => {
    const f = new File([ask('state')], `revision-progress-${day()}.json`, { type: 'application/json' });
    if (navigator.canShare?.({ files: [f] })) { try { await navigator.share({ files: [f] }); return; } catch (e) { if (e.name === 'AbortError') return; } }
    const a = document.createElement('a'); a.href = URL.createObjectURL(f); a.download = f.name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000);
  },
});
const again = () => (over.hidden ? page.again : over.again)?.();
document.addEventListener('click', async e => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.ct) calculator({ tap: d.ct });
  else if (d.psub) { psub = +d.psub; put('psub', psub); papers(); }
  else if (d.paper) openPaper(d.paper);
  else if (d.start) startPaper(d.start);
  else if (d.restart) { if (confirm('Start again? Your answers to this paper will be deleted.')) startPaper(d.restart, true); }
  else if (d.part) { closeOver(); gotoPart(+d.part); }
  else if (d.abcd) { P.r.choice[P.p.parts[P.r.at].label] = d.abcd; b.parentElement.querySelectorAll('button').forEach(o => o.classList.toggle('on', o === b)); keepPaper(); }
  else if (d.side) { P.side = d.side; const y = page.scrollTop; paperScreen(); page.scrollTop = y; }
  else if (d.got) { P.r.got[P.p.parts[P.r.at].label] = +d.got; b.parentElement.querySelectorAll('button').forEach(o => o.classList.toggle('on', o === b)); keepPaper(); }
  else if (d.bookof) booklet(+d.bookof);
  else if (d.fetch) { b.disabled = true; b.textContent = 'Downloading…'; try { await download(d.fetch, d.url); again(); } catch { b.disabled = false; b.textContent = "Try again"; toast("That didn’t download. Check you’re online, or save it by hand"); if (!b.nextElementSibling?.matches(".steps")) b.insertAdjacentHTML("afterend", `<p class="muted">Or save it by hand:</p>` + getFile(d.fetch, d.url, "Pearson", false)); } }
});
document.addEventListener('change', async e => {
  const i = e.target, d = i.dataset; if (!i.files) { if (d.set) { ask('settings', { [d.set]: Math.max(0, +i.value || 0) }); save(); } return; }
  const files = [...i.files]; i.value = '';
  if ('import' in d) {
    if (!files[0] || !confirm('Replace the progress on this phone with this copy?')) return;
    const old = localStorage.getItem('progress'), text = await files[0].text();
    const r = ask('start', { today: day(), seed: Date.now(), state: text });
    if (r.error) { ask('start', { today: day(), seed: Date.now(), state: old }); return toast('That isn’t a Revision progress file, so nothing changed'); }
    if (old) put('progress-before', old); localStorage.removeItem('run'); save(); toast('Progress loaded'); return more();
  }
  if (d.put) { try { await store(d.put, await files[0].arrayBuffer()); again(); } catch (x) { toast(x.message); } return; }
  if ('many' in d) {
    let ok = 0; const no = [];
    for (const f of files) { const k = ask('which', { name: f.name }); if (!k) { no.push(f.name); continue; } try { await store(k, await f.arrayBuffer()); ok++; } catch { no.push(f.name); } }
    toast(`${plural(ok, 'file')} added.${no.length ? ` Not recognised: ${no.slice(0, 3).join(', ')}${no.length > 3 ? '…' : ''}` : ''}`); papers();
  }
});
document.addEventListener('input', e => {
  if (!P) return; const l = P.p.parts[P.r.at]?.label;
  if ('written' in e.target.dataset) { P.r.text[l] = e.target.value; clearTimeout(timer); timer = setTimeout(keepPaper, 500); }
  if ('gotn' in e.target.dataset) { if (e.target.value === '') delete P.r.got[l]; else P.r.got[l] = Math.max(0, Math.round(+e.target.value)); keepPaper(); }
});

// ---- written questions, timed tests and mistakes
function written(sub, id) {
  const w = ask("written", id ? { id } : sub == null ? {} : { subject: +sub });
  if (w.none) return toast("No written questions are due. Try another subject");
  const kept = get("writing");
  begin({ written: true, wid: w.id, w, id: "wr:" + w.id, fields: [], subject: w.subject, topicId: w.topicId, calculator: w.calculator, answer: kept?.id === w.id ? kept.text ?? "" : "", ticks: [], secs: 0 });
}
const SYMBOLS = ["²", "³", "√", "π", "×", "÷", "±", "≤", "≥", "≠", "≈", "∝", "⇒", "∴", "→", "∫", "Σ", "Δ", "θ", "λ", "μ", "σ", "ω", "ρ", "Ω", "°"];
function writtenScreen() {
  const w = q.w;
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop">✕</button><div class="mid"><b>Written question</b><small>${w.topic} · ${plural(w.marks, "mark")}</small></div>${aids(q)}`;
  page.innerHTML = `<div class="card">${w.text}</div><div class="work">${workHead()}<div id="workbody" ${work.open ? "" : "hidden"}></div></div>
  <label class="field"><span>Your answer</span><textarea class="entry" rows="6" data-wtext ${q.marking ? "readonly" : ""}></textarea></label>${q.marking ? "" : `<div class="syms">${SYMBOLS.map(s => `<button data-sym="${s}">${s}</button>`).join("")}</div>`}
  ${q.marking ? `<h2>Tick what you got</h2><div class="card">${w.points.map((p, i) => `<label class="tick"><input type="checkbox" data-tick="${i}" ${q.ticks[i] ? "checked" : ""}><span>${p}</span></label>`).join("")}</div><button class="btn" data-act="wdone">Save ${Math.min(w.marks, q.ticks.filter(Boolean).length)} of ${plural(w.marks, "mark")}</button>` : `<button class="btn" data-act="wmark">Show mark scheme</button>`}`;
  page.querySelector("[data-wtext]").value = q.answer; workBody(); keys();
}
function tests() {
  const list = ask("tests"); tab = "practice"; page.scrollTop = 0;
  top_.innerHTML = `<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Timed test</h1>`;
  page.innerHTML = `<p class="muted">New questions on one paper’s topics, at that paper’s pace. You see the answers when you hand it in.</p><h2>How long</h2><div class="seg wide">${[20, 40, 60].map(m => `<button data-mins="${m}" class="${(get("mins") ?? 20) === m ? "on" : ""}">${m} min</button>`).join("")}</div><h2>Which paper</h2><div class="card">${list.map(p => `<button class="item" data-test="${p.id}">${dot(p.subject)}<span>${p.name}</span><b class="muted">›</b></button>`).join("")}</div>`;
}
function testClock() {
  stopClock(); clock = setInterval(() => { const t = get("test"); if (!t) return stopClock(); if (document.hidden || !q || q.paper) return; t.left--; t.used++; put("test", t); const c = $("#clock"); if (c) { c.textContent = time(t.left); c.classList.toggle("late", t.left < 60); } if (t.left === 0) toast("Time’s up. Hand it in when you’re ready"); }, 1000);
}
function mistakes() {
  const list = ask("mistakes", { subject }); tab = "practice"; page.scrollTop = 0;
  top_.innerHTML = `<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Mistakes</h1>`;
  page.innerHTML = `<p class="muted">${SUBJECTS[subject]} questions you got wrong. Getting one right takes it off the list.</p>${list.length ? list.map(m => `<div class="card"><button class="item" data-retry="${m.skill}" data-seed="${m.seed}">${dot(m.subject)}<span>${m.name}<small>${m.day}</small></span><b class="muted">›</b></button><input class="entry" data-mnote data-skill="${m.skill}" data-seed="${m.seed}" placeholder="What went wrong?" aria-label="What went wrong?"></div>`).join("") : `<div class="card">None waiting.</div>`}`;
  page.querySelectorAll("[data-mnote]").forEach((n, i) => n.value = list[i].note);
}
function dates() {
  top_.innerHTML = `<button class="icon" data-tab="more" aria-label="Back">‹</button><h1>Exam dates</h1>`; page.scrollTop = 0;
  page.innerHTML = `<p class="muted">Check these against your own timetable.</p><div class="card">${ask("exams").map(p => `<label class="item">${dot(p.subject)}<span>${p.name}</span><input class="entry date" type="date" data-exam="${p.id}" value="${p.date}"></label>`).join("")}</div>`;
}
function newCard() {
  top_.innerHTML = `<button class="icon" data-tab="cards" aria-label="Back">‹</button><h1>New card</h1>`; page.scrollTop = 0;
  const s = ask("topics");
  page.innerHTML = `<label class="field"><span>Topic</span><select class="entry" id="ct">${s.map((x, i) => `<optgroup label="${SUBJECTS[i]}">${x.topics.map(t => `<option value="${t.id}">${t.name}</option>`).join("")}</optgroup>`).join("")}</select></label><label class="field"><span>Front</span><textarea class="entry" rows="3" id="cf"></textarea></label><label class="field"><span>Back</span><textarea class="entry" rows="4" id="cb"></textarea></label><button class="btn" data-act="addcard">Add card</button>`;
}
Object.assign(ACT, {
  written: b => written(b.dataset.sub), tests, mistakes, dates, newcard: newCard,
  wmark: () => { q.marking = true; focus = null; question(); page.querySelector("h2").scrollIntoView({ block: "start" }); },
  wdone: () => { ask("logWritten", { id: q.wid, got: q.ticks.filter(Boolean).length, secs: Math.round(secs()) }); save(); db.del("working", q.id); localStorage.removeItem("writing"); toast("Saved"); show("today"); },
  handin: () => { if (!confirm("Hand in your test?")) return; keep(); const t = get("test"); stopClock(); localStorage.removeItem("test"); const v = ask("handin", { secs: t?.used ?? 0 }); save(); begin(v).then(() => toast(`${+v.total.got.toFixed(1)} of ${v.total.outOf} marks. Go through them to see where you lost marks`)); },
  addcard: () => { const r = ask("addCard", { topic: $("#ct").value, front: $("#cf").value, back: $("#cb").value }); if (r.error) return toast(r.error); save(); toast("Card added"); newCard(); },
});
document.addEventListener("click", async e => {
  const b = e.target.closest("button"); if (!b) return; const d = b.dataset;
  if (d.mins) { put("mins", +d.mins); tests(); }
  else if (d.test) { const m = get("mins") ?? 20, v = ask("test", { paper: d.test, minutes: m }); if (v.error) return toast(v.error); put("test", { left: m * 60, used: 0 }); await begin(v); testClock(); }
  else if (d.goto) { keep(); begin(ask("go", { at: +d.goto })); }
  else if (d.retry) { localStorage.removeItem("test"); begin(ask("retry", { skill: d.retry, seed: d.seed })); }
  else if (d.sym) { const t = page.querySelector("[data-wtext]"); t.setRangeText(d.sym, t.selectionStart, t.selectionEnd, "end"); q.answer = t.value; t.focus(); stash(); }
});
document.addEventListener("input", e => { const d = e.target.dataset; if ("wtext" in d) { q.answer = e.target.value; stash(); } if ("mnote" in d) { ask("note", { skill: d.skill, seed: d.seed, text: e.target.value }); save(); } });
document.addEventListener("change", e => { const d = e.target.dataset; if (d.tick) { q.ticks[+d.tick] = e.target.checked; page.querySelector("[data-act=wdone]").textContent = `Save ${Math.min(q.w.marks, q.ticks.filter(Boolean).length)} of ${plural(q.w.marks, "mark")}`; } if (d.exam && e.target.value) { ask("exams", { id: d.exam, date: e.target.value }); save(); } });

const kept = get("run");
const s = ask('start', { today: day(), seed: Date.now(), state: localStorage.getItem('progress'), run: kept?.run, at: kept?.at, title: kept?.title });
if (s.error) page.textContent = s.error; else show('today');
navigator.storage?.persist?.();
if ('serviceWorker' in navigator && location.protocol === 'https:') navigator.serviceWorker.register('sw.js');
