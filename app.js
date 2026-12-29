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
// Alfie Mode has Chemistry in place of Physics. It's kept on this device only, and the page reloads when it changes
const alfie = !!get('alfie'), SCIENCE = alfie ? 'Chemistry' : 'Physics', OTHER = alfie ? 'Physics' : 'Chemistry';
const studied = key => !key.startsWith(alfie ? 'ph' : 'ch'); // the start of a file's name says its subject
const bookName = s => s === 2 && alfie ? 'Data booklet' : 'Formula booklet';
ask('alfie', { on: alfie });
const put = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch { return false; } };
const day = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; };
// inside the Windows program, progress and papers are files in its own folder
const native = location.hostname === 'revision.localhost';
let sent = Promise.resolve();
const save = () => {
  syncSoon();
  const s = ask('state'); if (!native) { try { localStorage.setItem('progress', s); } catch { toast('This device is out of space, so your progress wasn’t saved'); } return; }
  sent = sent.then(() => fetch('/local/progress', { method: 'POST', body: s })).then(r => { if (!r.ok) throw 0; }).catch(() => toast('Your progress couldn’t be saved. Check the Revision folder isn’t read-only'));
};
const plural = (n, w) => `${n} ${w}${n === 1 ? '' : 's'}`;
const SUBJECTS = ['Maths', 'Further Maths', SCIENCE, 'Computer Science'];
const dot = s => `<i class="dot" style="--c:var(--s${s})"></i>`;

// ---- tabs
const ICONS = {
  today: '<rect x="4" y="5" width="16" height="15" rx="3"/><path d="M4 10h16M8.5 3v4M15.5 3v4"/>',
  practice: '<path d="M5 19l1-4L16.5 4.5a2 2 0 0 1 3 3L9 18z"/><path d="M13 20h7"/>',
  cards: '<rect x="3.5" y="8" width="13" height="12" rx="2.5"/><path d="M8 4.5h10a2.5 2.5 0 0 1 2.5 2.5v9"/>',
  papers: '<path d="M6 3.5h8l4.5 4.5v12.5H6z"/><path d="M13.5 3.5V8.5H18.5M9 13h6.5M9 16.5h6.5"/>',
  books: '<path d="M12 6.5C10 5 7 4.5 3.5 4.8v13.4c3.5-.3 6.5.2 8.5 1.8 2-1.6 5-2.1 8.5-1.8V4.8C17 4.5 14 5 12 6.5zM12 6.500V20"/>',
  more: '<circle cx="5.5" cy="12" r="1.3"/><circle cx="12" cy="12" r="1.3"/><circle cx="18.5" cy="12" r="1.3"/>',
};
let tab = 'today', q = null, focus = null, padPage = '123', caps = 0, capsAt = 0, started = Date.now();
function bar() {
  tabs.innerHTML = [['today', 'Exams'], ["practice", "Practice"], ["books", "Books"], ["papers", "Papers"], ["cards", "Cards"], ["more", "More"]].map(([k, n]) =>
    `<button data-tab="${k}" class="${tab === k ? 'on' : ''}"><svg viewBox="0 0 24 24">${ICONS[k]}</svg><span>${n}</span></button>`).join('');
}
const THEMES = { books: ['Exercise books', 'A colour for each subject.'], marker: ['Highlighter', 'A highlighter for each subject.'], pastel: ['Pastel', 'Soft colours and round corners.'], ocean: ['Ocean', 'Blues and greens.'], forest: ['Forest', 'Leaf, bark and berry.'], sunset: ['Sunset', 'Every header fades from orange.'],
  paper: ['Exam paper', 'Black and white.'], graph: ['Graph paper', 'Blue ink on squares.'], oldbook: ['Old book', 'Cream pages and book type.'], news: ['Newspaper', 'Headlines and thin rules.'],
  night: ['Midnight', 'True black.'], space: ['Space', 'Stars on deep violet.'], board: ['Blackboard', 'Chalk on green.'], blueprint: ['Blueprint', 'White lines on blue.'], screen: ['Green screen', 'Like an old computer.'], contrast: ['High contrast', 'Yellow and white on black, the easiest to see.'],
  iphone: ['iPhone style', 'Grouped lists and blue buttons.'], original: ['Original', 'Navy boxes, as it first was.'] };
const SHELVES = [['Colour', ['books', 'marker', 'pastel', 'ocean', 'forest', 'sunset']], ['Paper', ['paper', 'graph', 'oldbook', 'news']], ['Always dark', ['night', 'space', 'board', 'blueprint', 'screen', 'contrast']], ['Simple', ['iphone', 'original']]];
const DARK = SHELVES[2][1], PLAIN = ['news', 'space', 'blueprint', 'contrast'], OUTLINE = ['news', 'blueprint', 'contrast'];
const MODES = [['auto', 'Match device'], ['light', 'Light'], ['dark', 'Dark']], mode = () => MODES.some(m => m[0] === get('mode')) ? get('mode') : 'auto';
const BARS = { auto: 'Match theme', words: 'Words', icons: 'Icons and words', only: 'Icons only', block: 'Filled', pill: 'Floating' };
// 0.8.3a had one theme that was really a theme and a bar
if (get('theme') === 'mix') { put('theme', 'books'); put('tabbar', 'icons'); }
const theme = () => THEMES[get('theme')] ? get('theme') : 'books', tabbar = () => BARS[get('tabbar')] ? get('tabbar') : 'auto';
const BARFOR = { iphone: 'icons', original: 'icons', ocean: 'icons', forest: 'icons', sunset: 'icons', pastel: 'pill', space: 'pill' };
function dress() {
  const t = theme(), b = tabbar(), d = document.documentElement.dataset;
  d.theme = t; d.bar = b !== 'auto' ? b : BARFOR[t] ?? 'words';
  d.cut = [PLAIN.includes(t) && 'plain', OUTLINE.includes(t) && 'outline'].filter(Boolean).join(' ');
  // light or dark, whatever the device is set to: the dark rules are switched on or off
  const m = mode(); document.documentElement.style.colorScheme = m === 'auto' || DARK.includes(t) ? '' : m;
  for (const s of document.styleSheets) for (const r of s.cssRules) if (r.media && (r.dark ??= /prefers-color-scheme/.test(r.media.mediaText))) r.media.mediaText = m === 'dark' ? 'all' : m === 'light' ? 'not all' : '(prefers-color-scheme: dark)';
}
const SIZES = [['Small', .9], ['Normal', 1], ['Large', 1.15], ['Larger', 1.3]], textSize = () => SIZES.some(s => s[1] === get('textsize')) ? get('textsize') : 1;
const size = () => document.documentElement.style.setProperty('--z', textSize());
size(); dress();
// each subject has its own colour, like an exercise book; on most screens the header is its cover
function cover(s, band = true) {
  const b = document.body; if (s == null) delete b.dataset.s; else b.dataset.s = s;
  b.classList.toggle('band', s != null && band);
  const c = getComputedStyle($('#cap')).backgroundColor; document.querySelectorAll('meta[name=theme-color]').forEach(m => m.content = c);
  if (document.documentElement.classList.contains('low')) document.documentElement.style.background = c;
  if (s === 3 && over.className === 'calc') closeOver();
}
const subs = (attr, at) => `<div class="subs">${['Maths', 'Further Maths', SCIENCE, 'Comp Sci'].map((n, i) => `<button data-${attr}="${i}" class="${i === at ? 'on' : ''}">${n}</button>`).join('')}</div>`;
// counts changes of screen, so something still loading for the last one gives up
let turn = 0;
function show(name) {
  onPlan = false;
  turn++;
  if (q) { closeOver(); page.innerHTML = top_.innerHTML = ''; } // the calculator and booklet belong to the question
  tab = name; q = null; focus = null; moreAt = 'settings'; quickNext = 0; awake(); pad.hidden = true; tabs.hidden = false; bar(); page.scrollTop = 0; cover(); fit();
  ({ today, practice, books, cards: cardHome, papers, more })[name]();
}

const CALC = '<button class="icon" data-act="calc" aria-label="Calculator"><svg viewBox="0 0 24 24"><rect x="5" y="3" width="14" height="18" rx="2.5"/><path d="M8.5 7h7M8.5 12h.01M12 12h.01M15.5 12h.01M8.5 16.5h.01M12 16.5h.01M15.5 16.5h.01"/></svg></button>';
const FIND = '<button class="icon" data-act="search" aria-label="Search everything"><svg viewBox="0 0 24 24"><circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5"/></svg></button>';
// no calculator is allowed in Computer Science
const tools = s => (s === 3 ? '' : CALC) + FIND;
const MARK = '<svg viewBox="0 0 24 24"><path d="M7 4h10v16l-5-4-5 4z"/></svg>';

// ---- Exams
function today() {
  const [next, ...rest] = ask('today').exams, when = n => n === 0 ? 'Today' : n === 1 ? 'Tomorrow' : plural(n, 'day');
  cover(next?.subject);
  top_.innerHTML = '<h1>Exams</h1>' + CALC + FIND + (next ? `<div class="next"><b>${when(next.days)}</b><span>${next.days > 1 ? 'until ' : ''}${next.name}</span><small>${next.date}, ${next.am ? 'morning' : 'afternoon'}</small></div>` : '');
  page.innerHTML = !next ? '<div class="card"><b>No exams left</b><p class="muted">If you have more to come, set their dates.</p></div>'
    : rest.length ? `<h2>Days until the rest</h2><div class="card">${rest.map(e => `<div class="item"><b class="days" style="background:var(--f${e.subject})">${e.days}</b><span>${e.name}<small>${e.date}, ${e.am ? 'morning' : 'afternoon'}</small></span></div>`).join('')}</div>` : '';
  page.insertAdjacentHTML('beforeend', '<button class="btn quiet" data-act="dates">Change exam dates</button>');
}

// ---- Practice
let subject = get('subject') ?? 0, openTopic = null;
function practice() {
  const s = ask('topics'), wait = ask('waiting', { subject }), next = ask('next', { subject }), row = (attrs, name, say) => `<button class="item" ${attrs}><span></span><span>${name}<small>${say}</small></span><b class="muted">›</b></button>`;
  cover(subject);
  top_.innerHTML = '<h1>Practice</h1>' + tools(subject) + subs('subject', subject);
  page.innerHTML = `${runs()[subject]?.run?.length ? '<button class="btn" data-act="resume" style="margin:12px 0 4px">Carry on where you left off</button>' : ''}
  <div class="card">${row('data-act="plan"', 'Revision plan', planLine())}${row('data-act="quick"', 'Quick session', 'Cards, old mistakes and weak topics in 5, 10 or 20 minutes')}${row(`data-act="mixed" data-n="10" data-sub="${subject}"`, '10 mixed questions', 'From every topic you’ve been taught')}${row(`data-act="written" data-sub="${subject}"`, 'Written question', 'Explain or prove something, then mark it')}${subject === 3 ? '' : row('data-act="free"', 'Check my algebra', 'Type your working and find the line that goes wrong')}${row('data-act="tests"', 'Timed test', 'Against the clock, marked at the end')}${row('data-act="mistakes"', 'Questions you got wrong', wait.due ? `${wait.due} ready to try again` : wait.all ? `${wait.all} coming back in the next few days` : 'They come back here a few days later')}${row('data-act="whys"', 'Why you lose marks', 'What went wrong, and what to do about it')}${row('data-act="week"', 'Your week', 'What you did in each subject, and what improved')}</div>
  ${next.length ? `<h2>What to revise next</h2><div class="card">${next.map(t => `<details><summary><span>${t.name}<small class="why">${t.why}</small></span><b class="muted">›</b></summary>${topicLinks(t)}</details>`).join('')}</div>` : ''}
  <h2>Topics</h2><div class="card">${s[subject].topics.map(t => `<details data-t="${t.id}" ${t.id === openTopic ? 'open' : ''}><summary><span>${t.name}</span><div class="bar" title="How strong you are"><i style="width:${Math.round(t.strength * 100)}%"></i></div></summary>
  <p class="muted" style="font-size:calc(15px*var(--z,1))">${t.covers}</p>
  <div class="lv">${['Not taught', 'Shaky', 'OK', 'Strong'].map((n, i) => { const v = [4, 1, 2, 3][i]; return `<button data-level="${v}" class="${t.level === v ? 'on' : ''}">${n}</button>`; }).join('')}</div>
  ${t.questions ? `<button class="btn quiet" data-topic="${t.id}" style="margin-bottom:10px">Practise this</button>` : ''}${chapters().some(c => c.id === t.id) ? `<button class="btn quiet" data-chapter="${t.id}" style="margin-bottom:14px">Read the chapter</button>` : ''}</details>`).join('')}</div>`;
}

// ---- Questions
const work = { mode: 'type', open: false, lines: [], ink: [], n: 0 };
let ink = null;
// unfinished written answers, one for each question
const drafts = () => { const w = get('writing') ?? {}; return typeof w.id === 'string' ? { [w.id]: w.text } : w; };
const draft = (id, text) => { const d = drafts(); if (text) d[id] = text; else delete d[id]; put('writing', d); };
// unfinished practice, one set of questions for each subject, with its clock if it's a timed test
const runs = () => get('runs') ?? {};
function resume() {
  const r = runs()[subject]; if (!r) return practice();
  const t = get('test')?.sub === subject ? get('test') : r.test; if (t) put('test', t); else localStorage.removeItem('test');
  begin(ask('restore', { run: r.run, at: r.at, title: r.title })); if (t) testClock();
}
function keep() {
  if (!q) return;
  if (q.paper) { const w = JSON.stringify([ask("entries"), work.ink]); if (P && q.was != null && w !== q.was) P.r.saved = Date.now(); q.was = w; keepPaper(); syncSoon(); } else if (q.free) {} else if (q.written) draft(q.wid, q.answer); else put('runs', { ...runs(), [q.subject]: { run: q.kept = ask("question").kept ?? q.kept, at: q.at, title: q.title, test: get('test') } });
  if (work.lines.length || work.ink.length || q.paper && Object.keys(q.answers ?? {}).length) db.put("working", q.id, { lines: ask("entries"), order: work.lines.map(l => l.id), ink: work.ink, iw: work.iw, ih: work.ih });
  else db.del("working", q.id);
}
async function begin(view) {
  if (view.none) return show("practice");
  if (view.error) return toast(view.error);
  const now = ++turn, w = await db.get("working", view.id);
  if (now !== turn || view.paper && !P) return;
  if (over.className === 'calc' ? !view.calculator : view.subject === 3 && over.querySelector('[data-kind]')) closeOver();
  const use = over.querySelector('[data-act=useans]'); if (use) use.hidden = false;
  q = view; focus = null; started = Date.now() - (q.secs || 0) * 1000; cover(q.subject, false);
  const m = Object.fromEntries(ask('working', { lines: w?.lines ?? {} }).map(x => [x.id, x.math]));
  q.answers = Object.fromEntries(Object.entries(m).filter(x => x[0].startsWith('wa')));
  work.lines = (w?.order ?? []).filter(i => i in m).map(id => ({ id, math: m[id] }));
  work.ink = w?.ink ?? []; work.iw = w?.iw ?? 361; work.ih = w?.ih ?? 340; work.said = null; work.given = []; work.open = !!w || !!q?.paper || !!q?.free || matchMedia("(min-width:1150px)").matches; work.mode = work.lines.length || !work.ink.length ? "type" : "draw"; work.n = work.lines.length ? Math.max(...work.lines.map(l => +l.id.slice(1))) + 1 : 0;
  if (q.paper) q.was = JSON.stringify([ask('entries'), work.ink]);
  tabs.hidden = true; page.scrollTop = 0; question(); awake();
}
function question() {
  if (q.paper) return paperScreen();
  if (q.written) return writtenScreen();
  if (q.free) return freeScreen();
  if (q.none) return show("practice");
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop">✕</button><div class="mid"><b>${q.name}</b><small>Question ${q.at + 1} of ${q.of}</small></div>${aids(q)}`;
  const f = q.fields.map((f, i) => {
    let box;
    if (f.kind === 'choice') box = f.options.map((o, k) => `<button class="opt ${f.typed === String(k) ? 'on' : ''}" data-choice="${k}" data-i="${i}" ${q.done ? 'disabled' : ''}>${o}</button>`).join('');
    else if (f.kind === 'text') box = `<input class="entry ${f.mark}" data-i="${i}" value="${f.typed.replace(/&/g, '&amp;').replace(/"/g, '&quot;')}" placeholder="Type your answer" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" ${q.done ? 'disabled' : ''}>`;
    else box = `<button class="entry ${f.mark} ${focus === 'f' + i ? 'on' : ''}" data-entry="f${i}" ${q.done ? 'disabled' : ''}>${f.empty && focus !== 'f' + i ? `<span class="ph">${f.list ? 'Values, separated by commas' : 'Tap to answer'}</span>` : f.math}</button>`;
    const said = { right: 'Correct', wrong: f.note || (q.done ? 'Not right' : 'Not right yet'), unread: q.done ? '' : f.note }[f.mark];
    return `<div class="field">${f.label ? `<label>${f.label}</label>` : ''}<div class="${f.kind === 'maths' && f.unit ? 'withunit' : ''}">${box}${f.unit ? `<span>${f.unit}</span>` : ''}</div>
    ${said ? `<div class="note ${f.mark}">${f.note && f.mark === 'wrong' ? 'Not right. ' + f.note : said}</div>` : ''}${q.done && f.mark !== 'right' ? `<div class="note">Answer: ${f.answer}</div>` : ''}</div>`;
  }).join('');
  const last = q.at + 1 === q.of, T = get("test");
  if (T && !q.done) top_.querySelector(".mid small").innerHTML = `Question ${q.at + 1} of ${q.of}, <span id="clock">${time(T.left)}</span> left`;
  page.innerHTML = `<div class="dots">${q.progress.map((p, i) => `<i class="${i === q.at && !p ? 'now' : ['', 'r', 'w'][p]}"></i>`).join('')}</div>
  <div class="split"><div><div class="card ask">${q.text}${q.figures}<p class="worth">(${plural(q.marks, 'mark')})</p></div></div><div>
  <div class="work">${workHead()}<div id="workbody" ${work.open ? '' : 'hidden'}></div></div>
  ${f}
  ${q.done ? `<div class="verdict ${q.allRight ? 'right' : 'wrong'}">${q.allRight ? 'Correct' : 'Not this time'}: ${+q.got.toFixed(1)} of ${plural(q.marks, 'mark')}</div>` : ''}
  ${q.done && !q.allRight && q.got < q.marks ? whyBox(`q:${q.id}`, q.marks - q.got, { topic: q.topicId }) : ''}
  ${q.steps.length ? `<h2>${q.done ? 'Worked solution' : 'Hint'}</h2><div class="card">${q.steps.map(s => `<div class="step">${s}</div>`).join('')}</div>` : ''}
  ${q.done && !q.allRight && chapters().some(c => c.id === q.topicId) ? `<button class="btn quiet" data-act="readup" style="margin-bottom:10px">Read about this</button>` : ''}
  ${T && !q.done ? `<div class="two"><button class="btn quiet" data-goto="${q.at - 1}" ${q.at ? "" : "disabled"}>Previous</button>${last ? "<button class=\"btn\" data-act=\"handin\">Hand in</button>" : `<button class="btn" data-goto="${q.at + 1}">Next</button>`}</div>` : q.done ? `<button class="btn" data-act="${last ? 'finish' : 'next'}">${last ? 'Finish' : 'Next question'}</button>`
    : `<button class="btn" data-act="check">Check</button><div class="two" style="margin-top:10px">${q.canHint ? '<button class="btn quiet" data-act="hint">Hint</button>' : ''}<button class="btn quiet" data-act="solution">Show solution</button></div>`}</div></div>`;
  workBody(); keys();
}
// checking working line by line, though not in the middle of a test, and Computer Science has no algebra to check
const canCheck = () => q && q.subject !== 3 && !(get('test') && !q.done && !q.paper && !q.free && !q.written) && !(q.paper && P?.r.mock && !P.r.marking);
const lineSum = s => { const n = s.list.findIndex(x => x.mark === 'bad'); return n >= 0 ? `Look at line ${n + 1}${s.bad > 1 ? ' first. Later lines may only be wrong because of it' : ''}.` : !s.ok && !s.notes ? 'There’s nothing to compare yet. Write the next line of your working.' : s.unsure ? `Nothing looks wrong, but I couldn’t check ${plural(s.unsure, 'line')}.` : s.notes ? 'Every line follows, but read the note.' : 'Every line follows from the ones before it.'; };
function checkLines() {
  const ids = work.lines.map(l => l.id), r = ask('lines', { ids, given: work.given }); focus = null;
  work.said = { ...r, list: r.lines, lines: Object.fromEntries(r.lines.map((x, i) => [ids[i], x])) }; workBody(); keys();
  (page.querySelector('.lsay.bad') ?? page.querySelector('.lsum'))?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
}
// what was said about the lines no longer counts once one changes
const unsay = () => { if (!work.said) return; work.said = null; page.querySelectorAll('.lsay,.lsum').forEach(x => x.remove()); page.querySelectorAll('.ln').forEach(x => x.classList.remove('ok', 'new', 'bad', 'note', 'ask')); };
function freeScreen() {
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Back">✕</button><div class="mid"><b>Check my algebra</b><small>Finds the first line that goes wrong</small></div>${aids(q)}`;
  page.innerHTML = `<p class="muted" style="margin:14px 0">Type your working, one step to a line, then check it. It works for equations, inequalities, simultaneous equations, trig, logs, differentiation, integration and complex numbers.</p><div class="work">${workHead()}<div id="workbody"></div></div><button class="btn quiet" data-act="freewipe" style="margin-top:14px">Start again</button>`;
  workBody(); keys();
}
const inLine = () => /^w\d/.test(focus ?? '');
const workHead = () => `<div class="head"><b>Working</b>${work.open ? `<div class="seg"><button data-mode="type" class="${work.mode === 'type' ? 'on' : ''}">Type</button><button data-mode="draw" class="${work.mode === 'draw' ? 'on' : ''}">Draw</button></div>` : ''}<button class="icon" data-act="work" aria-label="${work.open ? 'Close' : 'Open'} working">${work.open ? '⌃' : '＋'}</button></div>`;
function workBody() {
  const b = $('#workbody'); if (!b || !work.open) return;
  const fixed = !!(q?.paper && P?.r.marking);
  if (work.mode === 'type') {
    b.innerHTML = `<div class="lines">${work.lines.map(l => { const s = work.said?.lines[l.id]; return `<button class="ln ${focus === l.id ? 'on' : ''} ${s?.mark ?? ''}" data-entry="${l.id}"${fixed ? ' disabled' : ''}>${l.math}</button>${s?.say ? `<p class="lsay ${s.mark}">${s.say}${s.mark === 'bad' ? ` <button data-act="given" data-id="${l.id}">It’s a new fact</button>` : ''}</p>` : ''}`; }).join('')}</div>${work.said ? `<p class="lsum">${lineSum(work.said)}</p>` : ''}
    ${fixed ? '' : `<div class="tools"><button data-act="line">New line</button>${work.lines.length ? '<button data-act="copyline">Copy last line</button><button data-act="dropline">Delete line</button>' : ''}</div>`}${canCheck() && work.lines.length ? `<button class="btn quiet checkline" data-act="checklines">Check my working</button>` : ''}`;
  } else {
    b.innerHTML = `<canvas class="ink${fixed ? ' fixed' : ''}"></canvas>${fixed ? '' : `<div class="tools"><button data-pen="pen">Pen</button><button data-pen="rub">Rubber</button><button data-act="undo">Undo</button><button data-act="wipe">Clear</button><button data-act="taller">More space</button></div>`}`; b.querySelector("canvas").style.height = work.ih + "px";
    sketch(b.querySelector('canvas'));
  }
}
let pen = 'pen';
function sketch(c, box = work, done = keep) {
  const g = c.getContext('2d'), k = devicePixelRatio || 1, w = c.clientWidth, h = c.clientHeight;
  if (!box.ink.length) box.iw = w; const z = w / box.iw; c.width = w * k; c.height = h * k; g.scale(k * z, k * z); g.lineCap = g.lineJoin = 'round';
  const draw = () => {
    g.clearRect(0, 0, w / z, h / z); g.strokeStyle = getComputedStyle(document.body).color; g.lineWidth = 2.2;
    for (const s of box.ink) {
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
  const at = e => { const r = c.getBoundingClientRect(); return [Math.round((e.clientX - r.left) / z * 10) / 10, Math.round((e.clientY - r.top) / z * 10) / 10]; };
  const rub = ([x, y]) => { box.ink = box.ink.filter(s => { for (let i = 0; i < s.length; i += 2) if (Math.hypot(s[i] - x, s[i + 1] - y) < 12) return false; return true; }); };
  c.onpointerdown = e => { e.preventDefault(); c.setPointerCapture(e.pointerId); cur = []; if (pen === 'rub') rub(at(e)); else { cur = at(e); box.ink.push(cur); } draw(); };
  c.onpointermove = e => { if (!cur) return; const all = e.getCoalescedEvents?.() ?? []; for (const p of all.length ? all : [e]) pen === 'rub' ? rub(at(p)) : cur.push(...at(p)); draw(); };
  c.onpointerup = c.onpointercancel = () => { cur = null; done(); };
  if (box === work) ink = draw; draw(); tool(); return draw;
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
    [K('0', 0), K('.', '.'), v, K('=', '=', 'f'), K('exp', 'eˣ', 'f'), K('enter', inLine() ? '↵' : 'Done', 'go')]],
  'f(x)': () => [
    [['sin(', 'sin'], ['cos(', 'cos'], ['tan(', 'tan'], ['asin(', 'sin⁻¹'], ['acos(', 'cos⁻¹'], ['atan(', 'tan⁻¹']].map(k => K(...k, 'f')),
    [['sinh(', 'sinh'], ['cosh(', 'cosh'], ['tanh(', 'tanh'], ['ln(', 'ln'], ['log(', 'log'], ['del', '⌫']].map(k => K(...k, 'f')),
    [['abs', '|x|'], ['root', 'ⁿ√'], ['³', 'x³'], ['!', 'x!'], ['°', '°'], ['left', '◀']].map(k => K(...k, 'f')),
    [['≤', '≤'], ['≥', '≥'], ['<', '<'], ['>', '>'], ['≠', '≠'], ['right', '▶']].map(k => K(...k, 'f')),
    [['±', '±'], ['⇒', '⇒'], ['→', '→'], ['∫', '∫'], ['∞', '∞'], ['up', '▲'], ['down', '▼']].map(k => K(...k, 'f'))],
  'abc': () => ['qwertyuiop', 'asdfghjkl', 'zxcvbnm'].map((r, i) => [...(i === 2 ? [K('caps', caps === 2 ? '⇪' : '⇧', caps ? 'on' : 'f')] : []), ...[...r].map(c => { const k = caps ? c.toUpperCase() : c; return K(k, k); }), ...(i === 2 ? [K('del', '⌫', 'f')] : [])])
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
    if (id.startsWith('wa')) { if (!P) return; const k = P.p.parts[P.r.at].label + id.slice(2); q.answers[id] = r.plain; P.r.maths ??= {}; if (r.empty) delete P.r.maths[k]; else P.r.maths[k] = 1; }
    else if (id[0] === 'w') { if (r.empty) r.plain = '&nbsp;'; work.lines.find(l => l.id === id).math = r.plain; }
    b.innerHTML = id === focus ? r.math : r.empty && id.startsWith('wa') ? '<span class="ph">Tap to answer</span>' : r.empty && id[0] === 'f' ? `<span class="ph">${q.fields[+id.slice(1)].list ? 'Values, separated by commas' : 'Tap to answer'}</span>` : r.plain;
  });
}
function press(k) {
  if (k === 'hide') return setFocus(null);
  if (k === 'caps') { const now = Date.now(); caps = caps === 1 && now - capsAt < 400 ? 2 : caps ? 0 : 1; capsAt = now; return keys(); }
  if (k === 'enter') return inLine() ? newLine(false) : setFocus(null);
  if (inLine()) unsay();
  ask('key', { entry: focus, key: k }); refresh(); stash(); seeEntry();
  if (caps === 1 && /^[A-Z]$/.test(k)) { caps = 0; keys(); }
  const b = document.querySelector(`[data-entry="${focus}"]`), c = b?.querySelector('.caret');
  if (c) { const x = c.getBoundingClientRect(), r = b.getBoundingClientRect(); if (x.right > r.right - 12) b.scrollLeft += x.right - r.right + 40; else if (x.left < r.left + 8) b.scrollLeft -= r.left - x.left + 40; }
}
// the screen stays on during a paper or a timed test, until nothing has been touched for 20 minutes
let lock = null, locking = false, touched = Date.now();
const wantLock = () => !document.hidden && !!q && !!(q.paper || get('test') && !q.done) && Date.now() - touched < 1200000;
async function awake() {
  if (!wantLock()) { lock?.release().catch(() => {}); lock = null; return; }
  if (lock || locking || !navigator.wakeLock) return; locking = true;
  try { const l = await navigator.wakeLock.request('screen'); l.onrelease = () => { if (lock === l) lock = null; }; if (wantLock()) lock = l; else l.release().catch(() => {}); } catch { /* such as when the battery is low */ }
  locking = false;
}
document.addEventListener('pointerdown', e => { if (e.target.closest?.('[data-wsym]')) e.preventDefault(); });
addEventListener('pointerdown', () => { touched = Date.now(); if (!lock) awake(); }, true); addEventListener('keydown', () => { touched = Date.now(); }, true);
document.addEventListener('visibilitychange', awake); setInterval(awake, 30000);
let timer;
const stash = () => { clearTimeout(timer); timer = setTimeout(() => { if (q) keep(); }, 400); };
function newLine(copy) {
  unsay();
  const id = 'w' + work.n++, from = work.lines.at(-1)?.id;
  const r = copy && from ? ask('copy', { entry: id, from }) : ask('key', { entry: id, key: '' });
  const i = inLine() && !copy ? work.lines.findIndex(l => l.id === focus) + 1 : work.lines.length;
  work.lines.splice(i, 0, { id, math: r.plain }); focus = id; workBody(); setFocus(id); stash();
}

// ---- Cards
let cardStart = 0;
// each subject keeps its own daily cards; they are never mixed
let cardSub = null;
const daily = d => d.due + d.new ? [d.due && `${d.due} to review`, d.new && `${d.new} new`].filter(Boolean).join(', ') : 'Done for today';
function cardHome() {
  const d = ask('deck'), size = s => d.topics.filter(t => t.subject === s).reduce((a, t) => a + t.n, 0);
  cardSub = null;
  cover();
  top_.innerHTML = '<h1>Cards</h1>' + CALC + FIND + '<button class="use" data-act="newcard">New card</button>';
  page.innerHTML = `<div class="decks">${SUBJECTS.map((s, i) => { const n = d.daily[i].due + d.daily[i].new; return `<button class="deck" style="background:var(--f${i})" data-cardsub="${i}"><span>${s}<small>${daily(d.daily[i])}</small><small>${size(i)} cards in all</small></span>${n ? `<b>${n}</b>` : ''}</button>`; }).join('')}</div>`;
}
function subjectCards(s) {
  const d = ask('deck'), t = d.daily[s], list = d.topics.filter(t => t.subject === s), sum = k => list.reduce((a, t) => a + t[k], 0), n = t.due + t.new;
  cardSub = s; tab = 'cards'; bar(); page.scrollTop = 0; cover(s);
  top_.innerHTML = `<button class="icon" data-tab="cards" aria-label="Back">‹</button><h1>${SUBJECTS[s]}</h1><button class="use" data-act="newcard">New card</button>`;
  const item = (attr, name, n, seen) => `<button class="item" ${attr}><span></span><span>${name}<small>${plural(n, 'card')}${seen ? `, ${seen} seen` : ''}</small></span><b class="muted">›</b></button>`;
  page.innerHTML = `<div class="card"><b>${n ? plural(n, 'card') + ' for today' : 'Today’s cards are done'}</b><p class="muted">${n ? daily(t) + '. ' : ''}Cards come back just before you’d forget them.</p>
  <div class="two">${n ? '<button class="btn" data-act="cards">Start</button>' : ''}<button class="btn quiet" data-act="morecards">${n ? 'Add 20 more' : '20 new cards'}</button></div></div>
  <h2>Pick a topic</h2><div class="card">${item('data-deckall="1"', `All of ${SUBJECTS[s]}`, sum('n'), sum('seen'))}${list.map(t => item(`data-deck="${t.id}"`, t.name, t.n, t.seen)).join('')}</div>`;
}
const startCards = (set, op = 'cards') => { quickNext = 0; tab = 'cards'; tabs.hidden = false; bar(); page.scrollTop = 0; const c = ask(op, set); cardSub = c.subject ?? cardSub; cards(c); };
// questions waiting for the cards of a quick session to be done
let quickNext = 0;
function quick() {
  const n = get('quickmins') ?? 10, plan = ask('quick', { subject, minutes: n }), both = [plan.cards && plural(plan.cards, 'card'), plan.questions && plural(plan.questions, 'question')].filter(Boolean).join(', then ');
  tab = 'practice'; page.scrollTop = 0; cover(subject);
  top_.innerHTML = '<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Quick session</h1>';
  page.innerHTML = `<p class="muted">${SUBJECTS[subject]}: cards for today, questions you got wrong before, then your weakest topics.</p><h2>How long have you got?</h2><div class="seg wide">${[5, 10, 20].map(m => `<button data-qmins="${m}" class="${m === n ? 'on' : ''}">${m} min</button>`).join('')}</div>
  <div class="card"><b>${both || 'Nothing to do yet'}</b>${both ? '' : '<p class="muted">Every topic is marked as not taught.</p>'}</div>${both ? `<button class="btn" data-act="quickgo" data-cards="${plan.cards}" data-questions="${plan.questions}">Start</button>` : ''}`;
}
function week() {
  const w = ask('week'), say = x => [x.questions && plural(x.questions, 'question'), x.cards && plural(x.cards, 'card'), x.papers && plural(x.papers, 'past paper'), x.minutes && plural(x.minutes, 'minute')].filter(Boolean).join(', ');
  tab = 'practice'; page.scrollTop = 0; cover();
  top_.innerHTML = '<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Your week</h1>';
  page.innerHTML = `<p class="muted">${w.from} to ${w.to}. Minutes are for questions and cards.</p><div class="card">${w.now.map((x, i) => `<div class="item">${dot(i)}<span>${SUBJECTS[i]}<small>${say(x) || 'Nothing in the last seven days'}</small>${say(w.before[i]) ? `<small>The week before: ${say(w.before[i])}</small>` : ''}</span></div>`).join('')}</div>
  <h2>Getting better</h2><div class="card">${w.better.length ? w.better.map(t => `<div class="item">${dot(t.subject)}<span>${t.name}<small>${t.from}% of marks before, ${t.to}% this week</small></span></div>`).join('') : '<p class="muted">Topics appear here when your marks go up. Each needs at least three questions this week and three from before.</p>'}</div>`;
}
// ---- the revision plan
let onPlan = false; // something from the plan is being done, so there's a way back to it
const planBack = () => onPlan ? '<button class="btn" data-act="plan" style="margin-bottom:10px">Back to your plan</button>' : '';
const long = m => m < 60 ? `${m} min` : `${Math.floor(m / 60)} hr${m % 60 ? ` ${m % 60} min` : ''}`;
function planLine() {
  const b = ask('planbrief');
  return b.setup ? 'What to do each day up to your exams' : !b.made ? 'See what’s on for today' : !b.of ? 'Nothing planned for today' : !b.left ? 'Finished for today' : `${b.left} left today, about ${long(b.minutes)}`;
}
async function shelf() {
  const have = new Set(await haveFiles()), can = [], open = {};
  for (let s = 0; s < 4; s++) for (const x of ask('papers', { subject: s }).flatMap(b => b.papers)) { const p = ask('paper', { id: x.id }); if (have.has(x.id + '-q') || fetchable(p.q)) can.push(x.id); }
  for (const id of await db.keys('papers')) {
    const r = await db.get('papers', id); if (!r || r.only || r.finished || !can.includes(id)) continue;
    const m = ask('paper', { id }).minutes; open[id] = Math.ceil(m * .2 + (r.marking ? 0 : Math.max(0, r.left) / 60));
  }
  return { have: can, open };
}
async function plan(again) {
  const now = ++turn, s = await shelf(); if (now !== turn) return;
  const r = ask('plan', { ...s, again: !!again });
  if (r.setup) return planTimes(true);
  save(); if (again) page.scrollTop = 0; closeOver(); stopClock(); q = null; focus = null; pad.hidden = true; tabs.hidden = false; tab = 'practice'; bar(); onPlan = false; cover();
  top_.innerHTML = '<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Revision plan</h1>';
  const [first, ...rest] = r.days, left = first.tasks.filter(t => !t.done);
  const say = t => [`${SUBJECTS[t.subject]}, ${long(t.minutes)}`, t.kind === 'read' ? 'read the chapter' : t.kind === 'topic' ? plural(t.want, 'question') : ''].filter(Boolean).join(', ');
  const exam = d => d.exams.map(e => `<div class="item">${dot(e.subject)}<span><b>Exam: ${e.name}</b><small>${e.am ? 'Morning' : 'Afternoon'}</small></span></div>`).join('');
  const none = d => d.tasks.length || d.exams.length ? '' : '<p class="muted">Nothing planned.</p>';
  page.innerHTML = `<h2>Today <small>${left.length ? `${long(left.reduce((a, t) => a + t.minutes, 0))} left` : first.tasks.length ? 'All done' : ''}</small></h2>
  <div class="card plan">${exam(first)}${first.tasks.map(t => `<div class="todo ${t.done ? 'done' : ''}"><button class="box" data-tickoff="${t.kind}" data-of="${t.of}" data-s="${t.subject}" aria-pressed="${t.done}" aria-label="Done: ${t.title}" ${t.done && !t.ticked ? 'disabled' : ''}></button><button class="item" data-doplan="${t.kind}" data-of="${t.of}" data-s="${t.subject}">${dot(t.subject)}<span>${t.title}<small>${say(t)}${t.n && !t.done ? `, ${t.n} done` : ''}</small>${t.why && !t.done ? `<small>${t.why}</small>` : ''}</span><b class="muted">›</b></button></div>`).join('')}${none(first)}</div>
  <h2>The next six days</h2><div class="card">${rest.map(d => `<details><summary><span>${d.name}<small class="why">${[d.date, ...d.exams.map(() => 'exam'), d.minutes ? long(d.minutes) : d.exams.length ? '' : 'day off'].filter(Boolean).join(', ')}</small></span><b class="muted">›</b></summary>${exam(d)}${d.tasks.map(t => `<div class="item">${dot(t.subject)}<span>${t.title}<small>${say(t)}</small></span></div>`).join('')}${none(d)}</details>`).join('')}</div>
  <p class="muted">These days change as you go. If you miss something or a paper goes badly, they’re worked out again.</p>
  <h2>So far</h2><div class="card"><p>You’ve tried ${r.tried} of ${plural(r.topics, 'topic')}.${r.by ? ` At this rate you’ll have tried them all by ${r.by}.${r.late ? ' That’s after your exams start, so add more time if you can.' : ''}` : ''}</p></div>
  <button class="btn quiet" data-act="plantimes" style="margin-bottom:10px">Change how much time you have</button><button class="btn quiet" data-act="planagain">Work today out again</button>`;
}
function planTimes(first) {
  const w = ask('settings').week, had = w.length === 7 ? w : [60, 60, 60, 60, 60, 120, 120], opts = [0, 15, 30, 45, 60, 90, 120, 150, 180, 240, 300, 360];
  turn++; tab = 'practice'; page.scrollTop = 0; cover();
  top_.innerHTML = `<button class="icon" ${first ? 'data-tab="practice"' : 'data-act="plan"'} aria-label="Back">‹</button><h1>${first ? 'Revision plan' : 'Your time'}</h1>`;
  page.innerHTML = `<p class="muted">Choose how long you can revise each day. Your plan shares it between your subjects, using your exam dates, your weakest topics and the marks you lose.</p>
  <div class="card">${['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'].map((n, i) => `<label class="item"><span></span><span>${n}</span><select class="entry daytime" data-day="${i}">${[...new Set([...opts, had[i]])].sort((a, b) => a - b).map(m => `<option value="${m}" ${m === had[i] ? 'selected' : ''}>${m ? long(m) : 'Day off'}</option>`).join('')}</select></label>`).join('')}</div>
  <button class="btn" data-act="plansave">${first ? 'Make my plan' : 'Save'}</button><p class="muted" style="margin-top:14px">Topics you’ve marked as not taught are left out.</p>`;
}
async function doPlan(b) {
  const { doplan: kind, of, s } = b.dataset; subject = +s; put('subject', subject);
  if (kind === 'cards') startCards({ subject });
  else if (kind === 'wrong') { localStorage.removeItem('test'); if (!ask('waiting', { subject }).due) return toast('None are left to try again today'); await begin(ask('pile', { subject })); }
  else if (kind === 'topic') { localStorage.removeItem('test'); await begin(ask('begin', { topic: of })); }
  else if (kind === 'read') openChapter(of, 0);
  else if (kind === 'paper') await openPaper(of);
  else { const v = ask('test', { paper: of, minutes: 20 }); if (v.error) return toast(v.error); put('test', { left: 1200, used: 0, of }); await begin(v); testClock(); }
  onPlan = true;
}
// ---- why marks were lost
const WHYS = [['know', 'Didn’t know it'], ['slip', 'Silly mistake'], ['read', 'Misread it'], ['detail', 'Not enough detail'], ['time', 'Ran out of time']];
const whyBox = (key, lost, about, on = ask('whyof', { key })[key]) => `<div class="whybox"><p class="muted">What went wrong? <small>Optional</small></p><div>${WHYS.map(([k, n]) => `<button data-why="${k}" class="${on === k ? 'on' : ''}" aria-pressed="${on === k}" data-key="${key}" data-lost="${lost}" data-topicis="${about.topic ?? ''}" data-paperis="${about.paper ?? ''}" data-label="${about.label ?? ''}">${n}</button>`).join('')}</div></div>`;
function giveWhy(b) {
  const d = b.dataset, on = !b.classList.contains('on');
  b.parentElement.querySelectorAll('button').forEach(o => { o.classList.toggle('on', on && o === b); o.ariaPressed = on && o === b; });
  if (d.key === 'written') { q.why = on ? d.why : ''; return; }
  ask('why', { key: d.key, reason: on ? d.why : '', lost: +d.lost, topic: d.topicis, paper: d.paperis, label: d.label }); save();
}
function whys() {
  const r = ask('whys', { subject }); turn++; q = null; tab = 'practice'; tabs.hidden = false; bar(); page.scrollTop = 0; cover(subject);
  top_.innerHTML = '<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Why you lose marks</h1>' + subs('wsub', subject);
  page.innerHTML = !r.total ? `<div class="card"><b>Nothing here yet</b><p class="muted">When you lose marks in ${SUBJECTS[subject]}, tap what went wrong. After a few papers you’ll see what costs you the most.</p></div>`
    : `<div class="card"><span class="big">${r.list[0].name}</span><p class="muted">${r.list[0].share}% of the ${plural(r.total, 'mark')} you’ve given a reason for.${r.change == null || Math.abs(r.change) < 5 ? '' : r.change < 0 ? ' It’s costing you a smaller share than it was a few weeks ago.' : ' It’s costing you a bigger share than it was a few weeks ago.'}</p>${r.say ? `<div>${r.say}</div>` : '<p class="muted">Give a few more reasons and this will suggest what to do.</p>'}</div>
  <h2>All your reasons</h2><div class="card">${r.list.map(x => `<details><summary><span>${x.name}<small class="why">${plural(x.lost, 'mark')}</small></span><div class="bar"><i style="width:${x.share}%"></i></div></summary>${x.topics.map(t => `<p style="margin:0 0 6px">${t.name}<small class="why">${plural(t.lost, 'mark')} lost</small></p>${topicLinks(t)}`).join('') || '<p class="muted">No single topic stands out.</p>'}</details>`).join('')}</div>`;
}
function cards(c) {
  cover(c.subject ?? cardSub);
  top_.innerHTML = `<button class="icon" ${cardSub == null ? 'data-tab="cards"' : `data-cardsub="${cardSub}"`} aria-label="Back">‹</button><h1>${SUBJECTS[c.subject ?? cardSub] ?? 'Cards'}</h1>${c.of ? `<small>${c.at + 1} of ${c.of}</small>` : ''}<button class="use" data-act="newcard">New card</button>`;
  if (c.none || c.finished) { page.innerHTML = `<div class="card"><b>${c.total ? 'All done' : 'Nothing due today'}</b><p class="muted">${c.total ? `You remembered ${c.good} of ${c.total}.` : "Pick a topic for as many as you like."}</p></div>${quickNext ? `<button class="btn" data-act="quickq" style="margin-bottom:10px">Now ${plural(quickNext, 'question')}</button>` : ''}${c.undo ? '<button class="btn quiet" data-act="ungrade" style="margin-bottom:10px">Undo last card</button>' : ''}${planBack()}<button class="btn ${quickNext || onPlan ? 'quiet' : ''}" ${cardSub == null ? 'data-tab="cards"' : `data-cardsub="${cardSub}"`}>Back to ${SUBJECTS[cardSub] ?? 'cards'}</button>`; return; }
  if (!c.shown) cardStart = Date.now();
  page.innerHTML = `<div class="card flash"><small style="margin-bottom:16px">${c.topic}</small>${c.front}${c.shown ? `<hr>${c.back}` : ''}</div>
  ${c.shown ? `<div class="grades">${c.grades.map((g, i) => `<button data-grade="${i}">${g.name}<small>${g.when}</small></button>`).join('')}</div>` : '<button class="btn" data-act="flip">Show answer</button>'}${c.undo ? '<button class="btn quiet" data-act="ungrade" style="margin-top:10px">Undo last card</button>' : ''}`;
}

// ---- taps
const secs = () => Math.min(3600, (Date.now() - started) / 1000);
const ACT = {
  sims: () => sims(), practicals: () => practicals(),
  cards: () => startCards({ subject: cardSub }), morecards: () => startCards({ subject: cardSub, more: 20 }), flip: () => cards(ask('flip')), ungrade: () => { cards(ask('ungrade')); save(); },
  quick: () => quick(), quickgo: b => { localStorage.removeItem('test'); const n = +b.dataset.questions; if (!+b.dataset.cards) return begin(ask('quickgo')); startCards({}, 'quickcards'); quickNext = n; },
  quickq: () => { quickNext = 0; begin(ask('quickgo')); }, week: () => week(), search: () => searchPage(), lookmore: b => { b.nextElementSibling.hidden = false; b.remove(); },
  mixed: b => { localStorage.removeItem("test"); return begin(ask('begin', { n: +b.dataset.n, ...(b.dataset.sub ? { subject: +b.dataset.sub } : {}) })); },
  resume: () => resume(),
  leave: () => { if (P?.r.mock && !P.r.marking && q.paper && !confirm('The clock keeps going while you’re away. Leave the mock?')) return; keep(); const p = q?.paper; if (p) P = null; syncSoon(); stopClock(); show(p ? "papers" : "practice"); },
  check: () => mark('check'), solution: () => mark('show'), hint: () => mark('hint'),
  next: () => begin(ask('go', { at: q.at + 1 })),
  finish: () => { const t = q.total; ask("end"); { const r = runs(); delete r[q.subject]; put('runs', r); } localStorage.removeItem("test"); closeOver(); stopClock(); q = null; focus = null; pad.hidden = true; tabs.hidden = false; tab = 'practice'; bar(); cover(subject); top_.innerHTML = '<h1>Finished</h1>'; page.innerHTML = `<div class="card"><span class="big">${+t.got.toFixed(1)} of ${t.outOf} marks</span></div>${planBack()}<button class="btn ${onPlan ? 'quiet' : ''}" data-tab="practice">Back to Practice</button>`; },
  work: () => { work.open = !work.open; if (!work.open && inLine()) focus = null; question(); if (work.open && !work.lines.length && work.mode === 'type' && !(q?.paper && P?.r.marking)) newLine(false); },
  line: () => newLine(false), copyline: () => newLine(true),
  checklines: () => checkLines(), given: b => { work.given.push(b.dataset.id); checkLines(); },
  free: b => begin({ free: true, id: 'free:' + subject, subject, calculator: true, fields: [], secs: 0 }),
  freewipe: () => { if (!work.lines.length && !work.ink.length || !confirm('Clear all of these lines?')) return; for (const l of work.lines) ask('drop', { entry: l.id }); work.lines = []; work.ink = []; focus = null; keep(); question(); },
  dropline: () => { unsay(); const id = inLine() ? focus : work.lines.at(-1).id; ask('drop', { entry: id }); work.lines = work.lines.filter(l => l.id !== id); focus = null; workBody(); keys(); keep(); },
  writeon: () => { const v = $('#view'), book = v.querySelector('[data-v=answer]'), b = v.querySelector('[data-v=write]'); if (b && !b.classList.contains('on')) b.click(); book?.click(); page.scrollTo({ top: 0, behavior: 'smooth' }); },
  undo: () => { work.ink.pop(); ink(); keep(); }, wipe: () => { work.ink = []; ink(); keep(); }, taller: () => { work.ih += 260; workBody(); keep(); },
};
function mark(op) { focus = null; q = ask(op, { secs: secs() }); if (q.done) save(); keep(); question(); (page.querySelector('.verdict') ?? page.querySelector('.note'))?.scrollIntoView({ block: 'center' }); }
document.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b || b.closest('#pad')) return; const d = b.dataset;
  if (d.sizeTo) { put('textsize', +d.sizeTo); size(); const y = page.scrollTop; themes(); page.scrollTop = y; }
  else if (d.themeTo || d.barTo || d.modeTo) { d.themeTo ? put('theme', d.themeTo) : d.barTo ? put('tabbar', d.barTo) : put('mode', d.modeTo); dress(); cover(); const y = page.scrollTop; themes(); page.scrollTop = y; }
  else if (d.moreAt) { moreAt = d.moreAt; page.scrollTop = 0; more(); }
  else if (d.act) ACT[d.act](b);
  else if (d.tab) show(d.tab);
  else if (d.subject) { subject = +d.subject; put('subject', subject); practice(); }
  else if (d.topic) localStorage.removeItem("test"), begin(ask('begin', { topic: d.topic }));
  else if (d.level) { openTopic = b.closest('details').dataset.t; const on = b.classList.contains('on'); ask('level', { topic: openTopic, level: on ? 0 : +d.level }); save(); const y = page.scrollTop; practice(); page.scrollTop = y; }
  else if (d.grade) { const r = ask('grade', { grade: +d.grade, secs: Math.round((Date.now() - cardStart) / 1000) }); save(); cards(r); }
  else if (d.entry) setFocus(d.entry);
  else if (d.choice) { ask('type', { field: +d.i, text: d.choice }); q.fields[+d.i].typed = d.choice; b.parentElement.querySelectorAll('.opt').forEach(o => o.classList.toggle('on', o === b)); stash(); }
  else if (d.mode) { work.mode = d.mode; if (inLine()) focus = null; question(); }
  else if (d.pen) { pen = d.pen; tool(); }
});
// keys act on touch, not release, so fast typing isn't lost
pad.addEventListener('pointerdown', e => { const b = e.target.closest('button'); if (!b) return; e.preventDefault(); if (b.dataset.pp) { padPage = b.dataset.pp; keys(); } else press(b.dataset.key); });
document.addEventListener('input', e => { const i = e.target.dataset?.i; if (i != null) { ask('type', { field: +i, text: e.target.value }); q.fields[+i].typed = e.target.value; stash(); } });
document.addEventListener('focusin', e => { if (e.target.matches('input') && focus) { focus = null; refresh(); keys(); } });
document.addEventListener('visibilitychange', () => { if (document.hidden) { if (q) keep(); if (syncTimer) sync(); } else { newDay(); sync(true); } });
// the countdown and the daily cards move on at midnight, even if the app is left open
let dated = day();
function newDay() {
  if (dated === day()) return; dated = day(); ask('day', { today: dated });
  if (!q && (tab === 'today' && page.querySelector('[data-act=dates]') || tab === 'cards' && page.querySelector('[data-cardsub]'))) show(tab);
}
setInterval(newDay, 30000);

// ---- storage on the phone, for papers, booklets and working
const db = {
  open: () => db.p ??= new Promise((ok, no) => { const r = indexedDB.open('revision', 1); r.onupgradeneeded = () => ['files', 'working', 'papers'].forEach(s => r.result.createObjectStore(s)); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); }),
  run: async (s, mode, f) => { const d = await db.open(); return new Promise((ok, no) => { const t = d.transaction(s, mode), r = f(t.objectStore(s)); t.oncomplete = () => ok(r.result); t.onerror = t.onabort = () => no(t.error); }); },
  get: (s, k) => db.run(s, 'readonly', o => o.get(k)),
  put: (s, k, v) => db.run(s, 'readwrite', o => o.put(v, k)).catch(() => toast('This device is out of space, so that wasn’t saved')),
  del: (s, k) => db.run(s, 'readwrite', o => o.delete(k)),
  keys: s => db.run(s, 'readonly', o => o.getAllKeys()),
};
function toast(t) { document.querySelector('.toast')?.remove(); const d = document.createElement('div'); d.className = 'toast'; d.setAttribute('role', 'status'); d.textContent = t; document.body.append(d); setTimeout(() => d.remove(), 4500); }

// ---- PDFs
// the Windows program fetches a paper itself when it isn't in the folder yet
const fetchable = u => native && u && !u.includes('ocr.org.uk');
// on the web, papers come from the owner's private store, opened with a key kept only on this device
const STORE = `https://api.github.com/repos/${location.hostname.endsWith('.github.io') ? location.hostname.split('.')[0] : 'edwardwyjo'}/revision-papers/contents/`;
async function cloud(path, kind, key = get('storekey')) {
  const r = await fetch(STORE + path, { headers: { Authorization: 'Bearer ' + key, Accept: `application/vnd.github.${kind}+json` }, cache: 'no-store' });
  if (!r.ok) throw Error(r.status === 401 ? 'GitHub didn’t accept that key. It may have run out' : r.status === 404 ? 'That key can’t open revision-papers. Check you chose that repository' : r.status === 403 ? 'That key isn’t allowed to read files. Check Contents is set to Read and write' : 'GitHub didn’t answer. Try again soon');
  return r;
}
async function cloudList(key) {
  const l = (await (await cloud('', 'object', key)).json()).entries.map(f => f.name).filter(f => /\.pdf$/.test(f)).map(f => f.slice(0, -4));
  put('storelist', l); return l;
}
async function haveFiles() {
  const k = await db.keys('files');
  return native ? [...k, ...await (await fetch('/local/papers')).json(), ...get('storekey') ? get('storelist') ?? [] : []] : get('storekey') ? [...k, ...get('storelist') ?? []] : k;
}
// the papers and mark schemes kept on this device, leaving out the booklets
async function savedPapers() {
  const k = [...await db.keys('files'), ...native ? await (await fetch('/local/papers')).json() : []];
  return [...new Set(k)].filter(x => /-[qm]$/.test(x));
}
// deletes the files only: answers, working and scores are kept elsewhere
async function deletePapers(keys, all) {
  for (const k of keys) { await db.del('files', k); docs.delete(k); }
  if (native) for (const u of all ? ['delete-all'] : keys.map(k => 'delete/' + k)) { const r = await fetch('/local/' + u, { method: 'POST' }); if (!r.ok) throw Error(await r.text()); }
}
async function paperBytes(key) {
  if (native) { const r = await fetch('/local/paper/' + key).catch(() => null); if (r?.ok) return r.arrayBuffer(); }
  const kept = await db.get('files', key); if (kept || !get('storekey')) return kept;
  try { const b = await (await cloud(key + '.pdf', 'raw')).arrayBuffer(); await store(key, b); return b; }
  catch (e) { toast(e instanceof TypeError ? 'You’re offline, and this one isn’t on this device yet' : e.message); return null; }
}
const KEYPAGE = 'https://github.com/settings/personal-access-tokens/new?name=Revision+papers&description=Lets+the+Revision+app+open+my+papers+and+sync+my+progress&expires_in=366&contents=write';
const connect = () => alfie ? `<h2>Get your papers</h2><div class="card"><p>Do this once on this device. After that, every paper opens with nothing to import.</p><p>Paste the key you’ve been given:</p><input class="entry" type="password" data-key placeholder="github_pat_…" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="Key"><button class="btn" data-act="connect" style="margin-top:10px">Connect</button><p class="muted" style="margin-top:10px">Keep it to yourself: it opens the owner’s private pages too. It stays on this device.</p></div>` : `<h2>Get your papers</h2><div class="card"><p>Do this once on this device. After that, every paper opens with nothing to import.</p><ol class="steps"><li><a href="${KEYPAGE}" target="_blank" rel="noopener">Make a key on GitHub</a>, signed in as yourself</li><li>Under Repository access, choose <b>Only select repositories</b>, then <b>revision-papers</b> and <b>revision-progress</b></li><li>Check Contents says <b>Read and write</b>, generate the key and copy it</li><li>Paste it here:</li></ol><input class="entry" type="password" data-key placeholder="github_pat_…" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="Key"><button class="btn" data-act="connect" style="margin-top:10px">Connect</button><p class="muted" style="margin-top:10px">The key stays on this device and only works on those two private repositories. The second is for syncing your progress, which you can turn on under More.</p></div>`;
let pdfCode; const docs = new Map();
async function openDoc(key) {
  if (docs.has(key)) return docs.get(key);
  const bytes = await paperBytes(key); if (!bytes) return null;
  pdfCode ??= WebAssembly.compileStreaming(fetch('pdf.wasm'));
  const e = (await WebAssembly.instantiate(await pdfCode)).exports, b = new Uint8Array(bytes), p = e.alloc(b.length);
  new Uint8Array(e.memory.buffer, p, b.length).set(b);
  const doc = { n: e.open(p, b.length), shape: i => e.shape(i), draw(i, w) { return this.take(e.draw(i, w)); }, cut(a, b, last, w, top = 0, bottom = 1) { const m = this.take(e.question(a, b, last, w, top, bottom)); if (m) { const s = new Float32Array(e.memory.buffer.slice(e.strips(), e.strips() + e.strip_count() * 20)); m.strips = Array.from({ length: s.length / 5 }, (_, i) => ({ n: s[i * 5], l: s[i * 5 + 1], o: s[i * 5 + 2], s: s[i * 5 + 3], h: s[i * 5 + 4] })); } return m; }, take(r) { return r ? new ImageData(new Uint8ClampedArray(e.memory.buffer.slice(r, r + e.width() * e.height() * 4)), e.width(), e.height()) : null; } };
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
// ---- writing on a question: typed into its gaps, ticked, or drawn on its diagrams
// Everything is kept by its place on the page of the paper, so it's the same on the question by itself, on the whole page, and on any screen.
const NIBS = [['text', 'Type'], ['tick', 'Tick'], ['pen', 'Pen'], ['line', 'Line'], ['rub', 'Rubber']];
const WSYMS = [...'→✓✗×÷−±°²³½≈≤≥∞√∝αβγδθλμπρσφωΔΩΦνε', 'ν̄', ...'⁰¹⁴⁵⁶⁷⁸⁹⁺⁻₀₁₂₃₄₅₆₇₈₉₊₋⇌•'];
let nib = 'text';
function writer(host, o, { r, label, to, from, width, picture }) {
  const bar = document.createElement('div'); bar.className = 'nibs'; bar.hidden = true;
  bar.innerHTML = `<div class="tools">${NIBS.map(n => `<button data-nib="${n[0]}">${n[1]}</button>`).join('')}<button data-nib="undo">Undo</button></div><div class="nibtext" hidden><input class="entry" data-nt autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" aria-label="What to write there" placeholder="Type here"><button data-nib="done">Done</button></div><div class="syms" hidden>${WSYMS.map(s => `<button data-nsym="${s}">${s}</button>`).join('')}</div><p class="muted niphint"></p>`;
  host.querySelector('.flip').after(bar);
  const g = o.getContext('2d'), field = bar.querySelector('input'), past = []; let on = false, now = null, cur = null, drag = null, moved = 0;
  r.inks ??= {}; r.notes ??= {}; r.on ??= {};
  const ink = n => (r.inks[n] ??= []), notes = n => (r.notes[n] ??= []);
  const did = n => { r.on[label] = Math.max(0, (r.on[label] ?? 0) + n); r.wrote = Date.now(); keepPaper(); syncSoon(); };
  const size = x => (x.t === '✓' || x.t === '✗' ? .032 : .0215) * width();
  const draw = () => {
    const k = width(); g.clearRect(0, 0, o.width, o.height); g.strokeStyle = g.fillStyle = '#1238b8'; g.lineWidth = k / 360; g.lineCap = g.lineJoin = 'round'; g.textAlign = 'center'; g.textBaseline = 'middle';
    for (const n in r.inks) for (const s of r.inks[n]) {
      g.beginPath(); let pen = false;
      for (let i = 0; i < s.length; i += 2) { const p = from(+n, s[i], s[i + 1]); if (!p) { pen = false; continue; } if (pen) g.lineTo(p[0] * k, p[1] * k); else g.moveTo(p[0] * k, p[1] * k); if (s.length === 2) g.lineTo(p[0] * k + 1, p[1] * k); pen = true; }
      g.stroke();
    }
    for (const n in r.notes) for (const x of r.notes[n]) {
      const p = from(+n, x.x, x.y); if (!p) continue; g.font = `${size(x)}px system-ui,sans-serif`;
      const half = g.measureText(x.t).width / 2, at = Math.max(half + 2, Math.min(o.width - half - 2, p[0] * k)); g.fillText(x.t, at, p[1] * k);
      if (x === now?.x) { g.fillRect(at + half + k / 500, p[1] * k - size(x) * .55, k / 450, size(x) * 1.1); }
    }
  };
  const spot = e => { const b = o.getBoundingClientRect(), z = o.width / b.width / width(); return [(e.clientX - b.left) * z, (e.clientY - b.top) * z]; };
  const page = e => to(...spot(e)), short = v => Math.round(v * 1e4) / 1e4;
  const hit = e => { const [X, Y] = spot(e), k = width(); for (const n in r.notes) for (const x of r.notes[n]) { const p = from(+n, x.x, x.y); if (!p) continue; g.font = `${size(x)}px system-ui,sans-serif`; if (Math.abs(p[0] - X) * k < g.measureText(x.t).width / 2 + k * .012 && Math.abs(p[1] - Y) * k < size(x) * .8) return { n: +n, x }; } return null; };
  // a tap just above a short printed line means that gap, so sit on the line and in the middle of it
  const gap = ([X, Y]) => {
    const c = picture(), k = width(), x = Math.round(X * k), y0 = Math.max(0, Math.round(Y * k)), h = Math.min(Math.round(.04 * k), c.height - y0); if (x < 0 || x >= c.width || h < 1) return [X, Y];
    const px = c.getContext('2d').getImageData(0, y0, c.width, h).data, dark = (i, j) => px[(j * c.width + i) * 4] < 170;
    for (let j = 0; j < h; j++) {
      let a = x, b = x; const reach = Math.round(.012 * k); if (!dark(x, j)) { let d = 1; while (d < reach && !dark(x - d, j) && !dark(x + d, j)) d++; if (d === reach) continue; a = b = dark(x - d, j) ? x - d : x + d; }
      while (a > 0 && dark(a - 1, j)) a--; while (b < c.width - 1 && dark(b + 1, j)) b++;
      const wide = (b - a) / k; if (wide < .018) continue;
      return wide > .24 ? [X, Math.min(Y, (y0 + j) / k - .012)] : [(a + b) / 2 / k, (y0 + j) / k - .012];
    }
    return [X, Y];
  };
  const finish = () => { if (!now) return; const { n, x, was, fresh } = now; now = null; x.t = x.t.trim(); if (!x.t) { const l = notes(n); l.splice(l.indexOf(x), 1); if (!fresh) { x.t = was; past.push(() => { l.push(x); did(1); }); did(-1); } } else if (fresh) { past.push(() => { const l = notes(n); l.splice(l.indexOf(x), 1); did(-1); }); did(1); } else if (x.t !== was) { past.push(() => { x.t = was; did(0); }); did(0); } show(); draw(); };
  const show = () => {
    const was = bar.offsetHeight; bar.querySelector('.nibtext').hidden = bar.querySelector('.syms').hidden = !now; bar.querySelectorAll('[data-nib]').forEach(b => b.classList.toggle('on', b.dataset.nib === nib)); o.style.touchAction = nib === 'text' || nib === 'tick' ? 'manipulation' : 'none'; bar.querySelector('.niphint').textContent = now ? '' : { text: 'Tap a gap, then type. Drag what you’ve typed to move it.', tick: 'Tap a box to tick it.', pen: 'Draw on the question.', line: 'Drag from one end of the line to the other.', rub: 'Tap or rub over anything you’ve added.' }[nib];
    // the question stays under your finger as the typing row opens above it, unless that would cover the gap
    const more = bar.offsetHeight - was, box = host.closest('main'); if (!box || !more || !on) return;
    const p = now && from(now.n, now.x.x, now.x.y), b = o.getBoundingClientRect(), y = p ? b.top + p[1] * b.width * width() / o.width : 0;
    if (more < 0) box.scrollTop += Math.max(more, -moved), moved = 0; else if (p) { const over_ = y - more - box.getBoundingClientRect().top - bar.offsetHeight - 24; moved = Math.max(0, Math.min(more, more + over_)); box.scrollTop += moved; }
  };
  const edit = (n, x, fresh) => { finish(); now = { n, x, was: x.t, fresh }; field.value = x.t; show(); field.focus({ preventScroll: true }); draw(); };
  const rub = e => {
    const [X, Y] = spot(e), h = hit(e); let gone = 0;
    if (h) { const l = notes(h.n); l.splice(l.indexOf(h.x), 1); past.push(() => { l.push(h.x); did(1); }); gone++; }
    for (const n in r.inks) for (const s of [...r.inks[n]]) for (let i = 0; i < s.length; i += 2) { const p = from(+n, s[i], s[i + 1]), q = i + 2 < s.length ? from(+n, s[i + 2], s[i + 3]) : p; if (!p || !q) continue; const dx = q[0] - p[0], dy = q[1] - p[1], t = Math.max(0, Math.min(1, ((X - p[0]) * dx + (Y - p[1]) * dy) / (dx * dx + dy * dy || 1))); if (Math.hypot(p[0] + t * dx - X, p[1] + t * dy - Y) < .013) { const l = r.inks[n]; l.splice(l.indexOf(s), 1); past.push(() => { l.push(s); did(1); }); gone++; break; } }
    if (gone) { did(-gone); draw(); }
  };
  bar.onpointerdown = e => { if (e.target.closest('[data-nsym]')) e.preventDefault(); };
  bar.onclick = e => {
    const b = e.target.closest('button'); if (!b) return; e.stopPropagation(); const { nib: v, nsym } = b.dataset;
    if (nsym) { field.setRangeText(nsym, field.selectionStart, field.selectionEnd, 'end'); field.oninput(); field.focus({ preventScroll: true }); }
    else if (v === 'undo') { finish(); past.pop()?.(); draw(); } else if (v === 'done') { finish(); field.blur(); } else if (v) { finish(); nib = v; show(); }
  };
  field.oninput = () => { if (now) { now.x.t = field.value; draw(); } };
  field.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter' || e.key === 'Escape') { finish(); field.blur(); } };
  o.addEventListener('touchstart', e => { if (on && nib === 'text' && hit(e.touches[0])) e.preventDefault(); }, { passive: false });
  let last = 0;
  o.onpointerdown = e => {
    if (!on || !e.isPrimary || !to(0, 0)) return; // not until it has been drawn
    if (nib === 'text') { const h = hit(e); drag = { h, x: e.clientX, y: e.clientY, was: h && [h.x.x, h.x.y] }; if (h) { e.preventDefault(); try { o.setPointerCapture(e.pointerId); } catch {} } return; }
    if (nib === 'tick') { drag = { x: e.clientX, y: e.clientY }; return; }
    e.preventDefault(); try { o.setPointerCapture(e.pointerId); } catch {}
    if (nib === 'rub') { cur = { rub: true }; return rub(e); }
    const p = page(e); cur = { n: p.n, s: [short(p.x), short(p.y)] }; ink(p.n).push(cur.s); draw();
  };
  o.onpointermove = e => {
    if (drag?.h) { if (drag.moved || Math.hypot(e.clientX - drag.x, e.clientY - drag.y) > 6) { drag.moved = true; const p = page(e); if (p.n === drag.h.n) { drag.h.x.x = short(p.x); drag.h.x.y = short(p.y); draw(); } } return; }
    if (!cur) return; if (cur.rub) return rub(e);
    const all = nib === 'pen' ? e.getCoalescedEvents?.() ?? [] : [];
    for (const v of all.length ? all : [e]) { const p = page(v); if (p.n !== cur.n) continue; if (nib === 'line') cur.s.splice(2, 2, short(p.x), short(p.y)); else cur.s.push(short(p.x), short(p.y)); }
    draw();
  };
  o.onpointerup = e => {
    if (cur) { const { n, s, rub } = cur; cur = null; if (!rub) { past.push(() => { const l = ink(n); l.splice(l.indexOf(s), 1); did(-1); }); did(1); } return; }
    const d = drag; drag = null; if (!d) return;
    if (d.moved) { const x = d.h.x, [a, b] = d.was; past.push(() => { x.x = a; x.y = b; did(0); }); return did(0); }
    if (Math.hypot(e.clientX - d.x, e.clientY - d.y) > 9) return;
    last = Date.now();
    if (nib === 'tick') { const h = hit(e); if (h && h.x.t === '✓') { const l = notes(h.n); l.splice(l.indexOf(h.x), 1); past.push(() => { l.push(h.x); did(1); }); did(-1); } else { const p = page(e), x = { x: short(p.x), y: short(p.y), t: '✓' }; notes(p.n).push(x); past.push(() => { const l = notes(p.n); l.splice(l.indexOf(x), 1); did(-1); }); did(1); } draw(); }
  };
  // the keyboard only opens on an iPhone from a real tap, so typing starts here
  o.onclick = e => { if (!on || !to(0, 0) || nib !== "text" || Date.now() - last > 500) return; last = 0; const h = hit(e); if (h) return h.x === now?.x ? field.focus({ preventScroll: true }) : edit(h.n, h.x, false); finish(); const p = to(...gap(spot(e))), x = { x: short(p.x), y: short(p.y), t: '' }; notes(p.n).push(x); edit(p.n, x, true); };
  o.onpointercancel = () => { if (drag?.moved) { [drag.h.x.x, drag.h.x.y] = drag.was; draw(); } drag = null; if (cur && !cur.rub) { const { n, s } = cur; ink(n).splice(ink(n).indexOf(s), 1); draw(); } cur = null; };
  const turn = (v = !on) => { finish(); on = v; bar.hidden = !on; o.style.pointerEvents = on ? 'auto' : 'none'; host.querySelector('[data-v=write]')?.classList.toggle('on', on); show(); };
  const w = { draw, turn, finish, get on() { return on; } }; writing = w; return w;
}
let writing = null;
const canWrite = r => r && !r.marking;
// one page with arrows; with a paper's answers, `r`, you can write on it
async function viewer(host, key, page, { onpage, r, label, write, wide, back } = {}) {
  const doc = await openDoc(key); if (!host.isConnected) return;
  if (!doc || !doc.n) { host.innerHTML = '<div class="card">This file couldn’t be opened.</div>'; return; }
  let i = Math.max(0, Math.min(doc.n - 1, page - 1)), zoom = wide ? 1.7 : 1;
  host.innerHTML = `<div class="flip"><button data-v="-1" aria-label="Previous page">‹</button><span></span><button data-v="1" aria-label="Next page">›</button><i></i>${canWrite(r) ? '<button data-v="write">Write</button>' : ''}<button data-v="zoom">Zoom</button>${back ? `<button data-v="back">Question only</button>` : ""}</div><div class="sheet"><div class="paper"><canvas></canvas><canvas class="over"></canvas></div></div>`;
  const [c, o] = host.querySelectorAll('canvas'), sheet = host.querySelector('.sheet'), box = host.querySelector('.paper'), t = TRIM(key);
  const pen = r && writer(host, o, { r, label, width: () => o.width, picture: () => c, to: (x, y) => ({ n: i + 1, x, y }), from: (n, x, y) => n === i + 1 ? [x, y] : null });
  const paint = () => {
    host.querySelector('span').textContent = `${i + 1} of ${doc.n}`;
    const w = sheet.clientWidth * zoom, full = w / (1 - 2 * t), h = full * doc.shape(i);
    box.style.cssText = `width:${w}px;height:${h * (1 - 1.1 * t)}px`;
    for (const x of [c, o]) x.style.cssText = `width:${full}px;height:${h}px;left:${-full * t}px;top:${-h * t * .55}px`;
    const px = Math.round(Math.min(2400, full * Math.min(3, devicePixelRatio || 1)));
    const at = i; requestAnimationFrame(() => setTimeout(() => { if (at !== i) return; const m = doc.draw(i, px); if (!m) return; c.width = o.width = m.width; c.height = o.height = m.height; c.getContext('2d').putImageData(m, 0, 0); pen?.draw(); }));
  };
  host.redraw = paint;
  host.goto = p => { pen?.finish(); i = Math.max(0, Math.min(doc.n - 1, p - 1)); sheet.scrollTo(0, 0); paint(); onpage?.(i + 1); };
  host.onclick = e => { const v = e.target.closest('[data-v]')?.dataset.v; if (!v) return; if (v === "back") { pen?.finish(); host.onclick = null; return back(); } if (v === 'zoom') { zoom = zoom > 1 ? 1 : 1.7; paint(); } else if (v === 'write') pen.turn(); else host.goto(i + 1 + +v); };
  paint(); if (write && pen) pen.turn(true); seeEntry();
}

// the files inside a zip, one at a time so a big one doesn't fill the memory
async function* unzip(f) {
  const view = async (a, b) => new DataView(await f.slice(a, b).arrayBuffer());
  const base = Math.max(0, f.size - 66000), end = await view(base, f.size); let e = end.byteLength - 22;
  while (e >= 0 && end.getUint32(e, true) !== 0x06054b50) e--;
  if (e < 0) throw Error('not a zip');
  const n = end.getUint16(e + 10, true), at = end.getUint32(e + 16, true), dir = await view(at, at + end.getUint32(e + 12, true));
  for (let i = 0, p = 0; i < n; i++) {
    const how = dir.getUint16(p + 10, true), size = dir.getUint32(p + 20, true), nl = dir.getUint16(p + 28, true), start = dir.getUint32(p + 42, true);
    const name = new TextDecoder().decode(new Uint8Array(dir.buffer, p + 46, nl)).split(/[\\/]/).pop();
    p += 46 + nl + dir.getUint16(p + 30, true) + dir.getUint16(p + 32, true);
    if (!/\.pdf$/i.test(name)) continue;
    const h = await view(start, start + 30), from = start + 30 + h.getUint16(26, true) + h.getUint16(28, true), part = f.slice(from, from + size);
    yield { name, of: n, i, arrayBuffer: () => how ? new Response(part.stream().pipeThrough(new DecompressionStream('deflate-raw'))).arrayBuffer() : part.arrayBuffer() };
  }
}
async function* everyFile(files) { for (const f of files) if (/\.zip$/i.test(f.name)) yield* unzip(f); else yield f; }

// just the question, without the paper's lines, margins or empty pages
async function questionOnly(host, p, part, r) {
  const key = p.id + '-q', doc = await openDoc(key); if (!host.isConnected) return;
  if (!doc?.n) { host.innerHTML = '<div class="card">This file couldn’t be opened.</div>'; return; }
  const known = part.marks != null;
  let from = known ? part.page : r.pages[part.label] ?? part.page, to = known ? Math.min(part.to, doc.n + 1) : from + 1, big = false;
  host.innerHTML = `<div class="flip">${known ? '' : '<button data-v="-1" aria-label="Previous page">‹</button><span></span><button data-v="1" aria-label="Next page">›</button>'}<i></i><button data-v="big">Bigger</button>${canWrite(r) ? '<button data-v="write">Write</button>' : ''}${part.book ? "<button data-v=\"answer\">Answer book</button>" : ""}<button data-v="page">Whole page</button></div><div class="sheet clean"><div class="cutout"><canvas class="just" role="img" aria-label="Question ${part.label}"></canvas><canvas class="over"></canvas></div></div>`;
  const sheet = host.querySelector('.sheet'), [c, o] = host.querySelectorAll('canvas'); let drawn = 0, strips = [];
  const pen = writer(host, o, { r, label: part.label, width: () => drawn, picture: () => c,
    to: (x, y) => { const s = strips.find(s => y < s.o + s.h) ?? strips.at(-1); return s && { n: s.n, x: x + s.l, y: s.s + y - s.o }; },
    from: (n, x, y) => { const mine = strips.filter(s => s.n === n); if (!mine.length) return null; const s = mine.find(s => y < s.s + s.h) ?? mine.at(-1), i = strips.indexOf(s), room = s.o - (i ? strips[i - 1].o + strips[i - 1].h : 0); if (s.s - y > room + .002 || y - s.s - s.h > .05) return null; return [x - s.l, s.o + y - s.s]; } });
  const paint = () => {
    const s = host.querySelector('span'); if (s) s.textContent = `${from} of ${doc.n}`;
    const cs = getComputedStyle(sheet), w = (sheet.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight)) * (big ? 1.6 : 1), px = Math.round(Math.min(2000, Math.max(900, w * 1.15 * Math.min(3, devicePixelRatio || 1))));
    if (Math.abs(px - drawn) > 80) { const m = doc.cut(from - 1, to - 1, (known ? part.last : from) - 1, px, ...known ? [part.top, part.bottom] : []); if (!m) { host.querySelector('.sheet').innerHTML = '<p class="muted pad16">Nothing is printed on this page.</p>'; return; } drawn = px; strips = m.strips; c.width = o.width = m.width; c.height = o.height = m.height; c.getContext('2d').putImageData(m, 0, 0); pen.draw(); }
    // short questions aren't blown up past a comfortable reading size
    host.querySelector('.cutout').style.width = Math.min(w, big ? 1500 : 860, c.width) + 'px';
  };
  host.onclick = e => { const v = e.target.closest('[data-v]')?.dataset.v; if (!v) return; if (v === 'big') { big = !big; e.target.closest('button').classList.toggle('on', big); paint(); } else if (v === 'write') pen.turn(); else if (v === "answer" || v === "page") { const write = pen.on; pen.finish(); host.onclick = null; viewer(host, key, v === "answer" ? part.book : from, { r, label: part.label, write, back: () => questionOnly(host, p, part, r) }); } else { from = Math.max(1, Math.min(doc.n, from + +v)); r.pages[part.label] = from; keepPaper(); questionOnly(host, p, part, r); } };
  let was = 0; new ResizeObserver(() => { const n = sheet.clientWidth; if (n && Math.abs(n - was) > 1) { was = n; paint(); } }).observe(sheet); if (canWrite(r) && groups(part).some(([bs], i) => bs.some(b => way(part, r, b, i) === 'on')) && !part.book) pen.turn(true); seeEntry();
}
// Turning an iPhone on its side and back can leave iOS putting the app below the clock rather than behind it, so the
// screen is shorter and has no gap at the top, and then scrolling it up by that much. So undo the scroll. Nothing else
// needs to move, apart from the small space iOS's blur needs under the clock.
const edge = document.createElement('i'); edge.style.cssText = 'position:fixed;top:0;left:0;width:1px;height:env(safe-area-inset-top,0px);visibility:hidden;pointer-events:none'; document.body.append(edge);
let notch = 0, pushed = 0; try { notch = +sessionStorage.notch || 0; } catch {}
function fit() {
  const r = document.documentElement, top = edge.offsetHeight, tall = innerHeight > innerWidth;
  if (tall && top && top !== notch) { notch = top; try { sessionStorage.notch = top; } catch {} }
  const low = !!(tall && !top && notch);
  r.classList.toggle('low', low);
  if (low) r.style.setProperty('--fade', `${Math.max(18, 84 - notch)}px`); else r.style.removeProperty('--fade');
  r.style.background = low ? getComputedStyle($('#cap')).backgroundColor : ''; // behind the clock
  if (scrollY && !document.activeElement?.matches('input,textarea,select')) { pushed = Math.round(scrollY); scrollTo(0, 0); }
}
const fits = () => { fit(); for (const t of [100, 400, 1000]) setTimeout(fit, t); };
for (const e of ['resize', 'orientationchange', 'pageshow']) addEventListener(e, fits);
for (const e of ['visibilitychange', 'focusout']) document.addEventListener(e, fits); addEventListener('scroll', fit); addEventListener('pointerdown', fit, true); new ResizeObserver(fit).observe(edge); fits();
// text wraps differently when the width changes, so go back to what was at the top of the screen
const places = new Map(), wide = box => { const s = getComputedStyle(box); return box.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight); };
let turned = 0;
document.addEventListener('scroll', e => {
  const box = e.target; if (box !== page && !box.classList?.contains('obody') || Date.now() - turned < 1100) return; // for a second after turning, it's settling and not a finger
  if (box.scrollTop < 4) return places.delete(box);
  const was = places.get(box); if (was && Math.abs(was.set - box.scrollTop) < 2) return; // still where keepPlace put it
  const top = box.getBoundingClientRect().top; let el = box, r;
  for (let i = 0; i < 9; i++) { const n = [...el.children].find(c => { const b = c.getBoundingClientRect(); return b.height && b.bottom > top + 1; }); if (!n || i && getComputedStyle(n).display.startsWith('inline')) break; el = n; r = n.getBoundingClientRect(); if (r.height < 60) break; }
  if (r) places.set(box, { el, w: wide(box), at: r.top < top ? (r.top - top) / r.height : null, px: r.top - top });
}, { capture: true, passive: true });
function keepPlace() {
  for (const [box, p] of places) {
    if (!box.isConnected || !box.contains(p.el)) { places.delete(box); continue; }
    const now = wide(box); if (Math.abs(p.w - now) < 1) continue;
    const r = p.el.getBoundingClientRect(); box.scrollTop += r.top - box.getBoundingClientRect().top - (p.at == null ? Math.min(p.px, 60) : p.at * r.height);
    p.w = now; p.set = box.scrollTop;
  }
}
addEventListener('resize', () => { turned = Date.now(); keepPlace(); for (const t of [100, 400, 1000]) setTimeout(keepPlace, t); });
let resized; addEventListener('resize', () => { clearTimeout(resized); resized = setTimeout(() => { document.querySelectorAll('.vhost').forEach(h => h.redraw?.()); if ($('#workbody canvas')) workBody(); }, 150); });

// a real keyboard types into the same boxes
const WORDS = [['arsin', 'asin('], ['arcos', 'acos('], ['artan', 'atan('], ['arcsin', 'asin('], ['arccos', 'acos('], ['arctan', 'atan('], ['asin', 'asin('], ['acos', 'acos('], ['atan', 'atan('], ['sqrt', 'sqrt'], ['theta', 'θ'], ['lambda', 'λ'], ['sin', 'sin('], ['cos', 'cos('], ['tan', 'tan('], ['ln', 'ln('], ['log', 'log('], ['pi', 'π']];
let word = '', opened = '', roots = [];
const typedAnew = () => { word = opened = ''; roots = []; };
// "sin(" already has its bracket, so typing one after it adds nothing, and a root ends where its bracket does
function bracket(k, send) {
  const was = opened; opened = '';
  if (k === '(' && was) { if (was === 'sqrt') roots.push(0); return true; }
  if (k === '(' && roots.length) roots[roots.length - 1]++;
  if (k !== ')') return false;
  if (roots.at(-1) === 0) { roots.pop(); send('endroot'); return true; }
  if (roots.length) roots[roots.length - 1]--;
  send('close'); return true;
}
document.addEventListener('keydown', e => {
  if (e.ctrlKey || e.metaKey || e.altKey || e.target.matches?.('input,textarea,select')) return;
  const calc = !over.hidden && over.classList.contains('calc') && (!focus || over.contains(document.activeElement) || calculator.active);
  if (e.key === 'Escape') { if (!over.hidden) closeOver(); else if (focus) setFocus(null); return; }
  if (!calc && !focus) return;
  const send = calc ? k => calculator({ press: k }) : press;
  const map = { Backspace: 'del', ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', Enter: calc ? 'exe' : 'enter', '*': '×', '/': 'frac', '-': '−', '^': 'pow' };
  let k = map[e.key] ?? (e.key.length === 1 && /[0-9a-zA-Z.,+=()!<>|]/.test(e.key) ? e.key : null);
  if (!k) return;
  e.preventDefault();
  if (/^[a-z]$/.test(k)) {
    const trig = /^a?(sin|cos|tan)$/.test(word);
    if (k === 'h' && trig) { send('del'); send(word + 'h('); word = ''; opened = 'fn'; return; }
    word = trig ? k : word + k; opened = '';
    const hit = WORDS.find(w => word.endsWith(w[0]));
    if (hit) { for (let i = 1; i < hit[0].length; i++) send('del'); send(hit[1]); word = /^a?(sin|cos|tan)\($/.test(hit[1]) ? hit[1].slice(0, -1) : ''; opened = hit[1] === 'sqrt' ? 'sqrt' : hit[1].endsWith('(') ? 'fn' : ''; return; }
  } else word = '';
  if (map[e.key] && !'*/-^'.includes(e.key)) typedAnew();
  if (!bracket(k, send)) send(k);
});
document.addEventListener('pointerdown', e => { calculator.active = over.contains(e.target); typedAnew(); }, true);

// ---- panels over the question: calculator and booklet
const over = $('#over');
const aids = x => `${x.calculator ? CALC : ''}${x.subject === 3 ? "" : `<button class="icon" data-act="book" aria-label="${bookName(x.subject)}"><svg viewBox="0 0 24 24"><path d="M12 6c-2-1.6-5-2-8-1.8V19c3-.2 6 .2 8 1.8 2-1.6 5-2 8-1.8V4.200c-3-.2-6 .2-8 1.800zM12 6v14.500"/></svg></button>`}`;
function closeOver() { over.hidden = true; over.innerHTML = ''; seeEntry(); }
let calcKeys;
const CI = {
  home: '<path d="M4 11.5 12 5l8 6.500M6.500 10v9h11v-9"/>', tabl: '<path d="M6 6v12M19 12H10M13.500 8 9.500 12l4 4"/>', tabr: '<path d="M18 6v12M5 12h9M10.500 8l4 4-4 4"/>',
  up: '<path d="m6 15 6-6 6 6"/>', down: '<path d="m6 9 6 6 6-6"/>', left: '<path d="m15 6-6 6 6 6"/>', right: '<path d="m9 6 6 6-6 6"/>', pgup: '<path d="m7 12 5-5 5 5M7 17l5-5 5 5"/>', pgdn: '<path d="m7 7 5 5 5-5M7 12l5 5 5-5"/>',
  settings: '<path d="M5 7h14M5 12h14M5 17h14"/><g fill="currentColor" stroke="none"><circle cx="15" cy="7" r="2.200"/><circle cx="9" cy="12" r="2.200"/><circle cx="14" cy="17" r="2.200"/></g>', back: '<path d="M9 5 5 9l4 4M5 9h9a5 5 0 0 1 0 10h-4"/>',
  shift: '<path d="M12 5 6 12h3.500v7h5v-7H18z" fill="currentColor"/>', vars: '<path d="M9 7h11v10H9zM12.500 10l4 4M16.500 10l-4 4M6 12H2.500M4.500 9.500 2 12l2.500 2.500"/>', catalog: '<path d="M12 8c-2-1.500-5-2-8-1.500V17c3-.5 6 0 8 1.500 2-1.500 5-2 8-1.500V6.500C17 6 14 6.500 12 8zM12 8v10.500"/>',
  tools: '<g fill="currentColor" stroke="none"><circle cx="6" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="18" cy="12" r="2"/></g>', del: '<path d="M9 6h11v12H9l-5-6zM12.500 10l4 4M16.500 10l-4 4"/>',
};
const CK = { frac: '<span class="fr"><i></i><b></b></span>', sqrt: '√<i class="bx"></i>', pow: '<i class="bx"></i><sup><i class="bx o"></i></sup>', '²': '<i class="bx"></i><sup>2</sup>', exp: '<em>e</em><sup><i class="bx"></i></sup>', sci: '×10<sup><i class="bx"></i></sup>', x: '<span class="xt"><em>x</em><small>θ,T</small></span>', format: '<span class="fmt">FORMAT</span>' };
// small squares are drawn, because phones turn the characters for them into emoji
const BX = '<i class="bx"></i>', BO = '<i class="bx o"></i>';
const SL = { 'ⁿ√': `<sup>${BX}</sup>√${BO}`, 'logₐ': `log<sub>${BX}</sub>${BO}`, 'a b/c': `${BX}<span class="fr s"><i></i><b></b></span>` };
const NAMES = { home: 'HOME', settings: 'SETTINGS', shift: 'SHIFT', alpha: 'A-LOCK', vars: 'VARIABLE', catalog: 'CATALOG', tools: 'TOOLS' };
// navy is the current colour, so that it turns white when highlighted
const HI = [
  '<g stroke-width="4"><path stroke="#35a7ff" d="M9 8l9 9M18 8l-9 9"/><path d="M31 12.5h12M37 6.500v.1M37 18.500v.1M8 32h12M14 26v12"/><path stroke="#ff8a1f" d="M31 32h12"/></g>',
  '<circle cx="15" cy="17" r="11"/><path fill="#35a7ff" stroke="none" d="M15 17V6a11 11 0 0 1 9.500 16.500z"/><path fill="currentColor" stroke="none" d="M27 29h5v9h-5zM34 22h5v16h-5zM41 14h5v24h-5z"/>',
  '<path fill="#f03a1c" stroke="none" d="M10 36c5-3 8-13 11-21v21z"/><path d="M3 38h44M5 36.500c11-1 12-28 20-28s9 27 20 28M25 8.500V38"/>',
  '<path stroke="#35a7ff" d="M4 25C9 4 15 4 20 17s8 10 13-7"/><path d="M4 31 34 6"/><path style="fill:var(--pf)" d="M24 24h22v15H24z"/><path d="M24 29h22M35 24v15M24 34h22"/>',
  '<g stroke="none" font-family="Arial" font-weight="700" font-size="12.5" fill="currentColor"><text x="1" y="20"><tspan fill="#35a7ff">a</tspan>x²+<tspan fill="#35a7ff">b</tspan>x</text><text x="9" y="37">+<tspan fill="#35a7ff">c</tspan>=0</text></g>',
  '<circle cx="25" cy="23" r="3.500" fill="#f03a1c" stroke="none"/><g stroke-width="2.500"><ellipse cx="25" cy="23" rx="19" ry="7"/><ellipse cx="25" cy="23" rx="19" ry="7" transform="rotate(60 25 23)"/><ellipse cx="25" cy="23" rx="19" ry="7" transform="rotate(120 25 23)" stroke="#35a7ff"/></g>',
];
const ci = n => `<svg viewBox="0 0 24 24">${CI[n]}</svg>`;
const keyFace = (id, l) => CI[id] ? ci(id) : CK[id] ?? l;
function keyHtml([id, l, s, a], tall) {
  const kind = /^[0-9.]$/.test(id) || id === 'sci' ? 'num' : ['+', '−', '×', '÷'].includes(id) ? 'op' : ['del', 'clear'].includes(id) ? 'del' : id === 'exe' || id === 'ok' ? 'go' : '';
  const top = tall ? `<small><i>${SL[s] ?? s}</i><u>${a}</u></small>` : `<small class="nm n-${id}">${NAMES[id] ?? ''}</small>`;
  return `<div class="k">${top}<button data-ck="${id}" class="${kind}" aria-label="${l}">${keyFace(id, l)}</button></div>`;
}
// a small drawing of each distribution, for the list that they are chosen from
const heights = { Binomial: [2, 5, 11, 19, 26, 28, 26, 19, 11, 5, 2], Poisson: [6, 14, 22, 27, 25, 20, 14, 9, 5, 3, 2], Geometric: [28, 21, 16, 12, 9, 7, 5, 4, 3, 2, 1] };
const curves = { Normal: 'M6 30C22 30 24 3 37 3S52 30 68 30', 'Chi-squared': 'M6 30C12 6 18 4 24 7 36 13 44 29 68 30' };
const distPic = n => `<svg class="dp" viewBox="0 0 74 34">${heights[n] ? heights[n].map((h, i) => `<path d="M${12 + i * 5} 30V${30 - h}"/>`).join('') : `<path class="f" d="${curves[n] ?? curves.Normal}"/>`}<path class="b" d="M2 31H72"/></svg>`;
// a thin bar at the side shows how much more there is
const thumb = (el, bar) => { const h = el.clientHeight, all = el.scrollHeight; bar.hidden = all <= h + 2; bar.style.height = Math.max(18, h * h / all) + 'px'; bar.style.top = el.offsetTop + el.scrollTop / Math.max(1, all - h) * (h - Math.max(18, h * h / all)) + 'px'; };
let held;
function letGo() { clearTimeout(held); held = null; }
addEventListener('pointerup', letGo); addEventListener('pointercancel', letGo); addEventListener('blur', letGo);
function calculator(more = {}) {
  if (q && !q.calculator) return;
  calcKeys ??= ask('keys');
  const first = !over.querySelector('.ckeys');
  const c = ask('calc', first && !calculator.loaded ? { saved: get('calc'), ...more } : more); calculator.loaded = true; put('calc', c.saved);
  if (c.off) { letGo(); return closeOver(); }
  if (first) {
    over.hidden = false; over.className = 'calc';
    over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close calculator">✕</button><b>Calculator</b><button data-act="useans" class="use"${q ? '' : ' hidden'}>Use answer</button></div>
    <div class="cdisp"><div class="cstat"></div><div class="cbody"><div class="cscreen"></div><i class="cbar" hidden></i><div class="cmenu" hidden></div></div><div class="ctabs"></div></div>
    <div class="ckeys">${calcKeys.map((r, i) => `<div class="row r${i + 1}">${r.map(k => keyHtml(k, i > 2)).join('')}</div>`).join('')}</div>`;
    over.querySelector('.ckeys').addEventListener('pointerdown', e => {
      const b = e.target.closest('button') ?? e.target.closest('.k')?.querySelector('button'); if (!b) return;
      e.preventDefault(); letGo(); const id = b.dataset.ck; calculator({ press: id });
      // the arrows and delete repeat while held, as on a real one
      if (['up', 'down', 'left', 'right', 'del'].includes(id)) { const again = () => { if (!over.querySelector('.ckeys')) return letGo(); calculator({ press: id }); held = setTimeout(again, 90); }; held = setTimeout(again, 420); }
    });
  }
  const $c = s => over.querySelector(s);
  $c('.use').hidden = !q || !focus || !c.answer;
  $c('.cstat').classList.toggle('home', !!c.home);
  $c('.cstat').innerHTML = c.home ? '<b>HOME</b>' : `<span class="${c.shift ? 'lit s' : ''}">${c.shift ? 'S' : ''}</span><span class="${c.alpha ? 'lit a' : ''}">${c.alpha ? 'A' : ''}</span>${c.decimal || !/^(Calc|Eq)/.test(c.title) ? '' : '<em class="pi">√π</em>'}<em>${c.deg ? 'Deg' : 'Rad'}</em><em>${c.display}</em><em class="fi">${c.mixed ? BX : ''}<span class="fr"><i></i><b></b></span></em>${c.title === 'Distribution' ? '' : `<em>${c.complex || 'Real'}</em>`}${c.mode ? `<em class="md">${c.mode}</em>` : ''}`;
  $c('.ckeys').classList.toggle('shifted', c.shift); $c('.ckeys').classList.toggle('alphaed', c.alpha);
  const scr = $c('.cscreen'), was = scr.scrollTop, same = scr.dataset.at === c.title + c.tab;
  scr.ariaLabel = c.title; scr.onscroll = () => thumb(scr, $c('.cbar'));
  const opt = o => `${o.key ? `<i class="on">${o.key}</i>` : ''}`;
  const cell = ([id, m, f]) => id ? `<td><button data-ct="${id}" class="${f ? 'hl' : ''}">${m || '&nbsp;'}</button></td>` : `<td>${m}</td>`;
  scr.innerHTML = c.home ? `<div class="chome">${c.home.apps.map((a, i) => `<button data-ct="app:${i}" ><span class="pic ${i === c.home.at ? 'hl' : ''}"><svg viewBox="0 0 50 46">${HI[i]}</svg><i class="on">${a[1]}</i></span><span>${a[0].replace('&', '&amp;')}</span></button>`).join('')}</div>`
    : c.rows.map(r => ({
      title: () => `<div class="ch">${r.html}</div>`, text: () => `<div class="ct">${r.html}</div>`, error: () => `<div class="ce" role="alert">${r.html}</div>`,
      input: () => r.label ? `<button data-ct="${r.id}" class="ci ${r.pick ? 'hl' : r.focus ? 'here' : ''} ${r.focus && r.math.replace(/<[^>]*>/g, '') === '□' ? 'none' : ''} ${r.off ? 'off' : ''} ${/^(y|xt|yt)\d$/.test(r.id) ? 'fn n' + (r.id.slice(-1) - 1) : ''}"><span class="${/=<\/mo>/.test(r.label) ? '' : 'co1'}">${/^(y|xt|yt|r)\d$/.test(r.id) ? `<i class="sw" style="--sw:var(--s${(r.id.slice(-1) - 1) % 5})"></i>` : ''}${r.label}</span><span class="v">${r.math || '&nbsp;'}</span></button>` : `<button data-ct="${r.id}" class="cline ${r.focus ? 'here' : ''}">${r.math}</button>`,
      item: () => r.id.startsWith('pick:dist:') ? `<button data-ct="${r.id}" class="cb ${r.focus ? 'hl' : ''}"><span>${r.label}</span>${distPic(r.label)}</button>`
        : `<button data-ct="${r.id}" class="cb ${r.focus ? 'hl' : ''} ${!r.key && (r.value || r.math) ? 'set' : ''}">${opt(r)}<span>${r.label}</span><span class="v">${r.value}${r.math}</span><em>›</em></button>`,
      go: () => `<button data-ct="${r.id}" class="cgo ${r.focus ? 'hl' : ''}">${r.label}</button>`,
      grid: () => `<div class="cgrid ${c.title === 'Statistics' && c.tab === 0 ? 'num' : c.title === 'Graph&Table' ? 'gt' : ''}"><table>${r.head.length ? `<tr>${r.head.map(h => { const n = c.title === 'Graph&Table' && /(\d)\D*$/.exec(h.replace(/<[^>]*>/g, ''))?.[1]; return `<th${n ? ` style="color:var(--s${(n - 1) % 5})"` : ''}>${h}</th>`; }).join('')}</tr>` : ''}${r.cells.map(x => `<tr>${x.map(cell).join('')}</tr>`).join('')}</table></div>`,
      out: () => `<div class="co"><span>${r.label}</span><span class="v">${r.math}</span></div>`,
      past: () => `<button data-ct="line:${r.id}" class="cline ${r.editing ? 'here' : ''}"><span class="${r.line ? 'hl' : ''}">${r.math}</span></button><button data-ct="res:${r.id}" class="cres"><span class="${r.answer ? 'hl' : ''}">${r.result}</span></button>`,
      graph: () => plot(r.graph),
    })[r.row]()).join('');
  // the picture takes the room the rows above it leave
  const pic = scr.querySelector('.plot'), g = c.rows?.find(r => r.row === 'graph')?.graph;
  if (pic && g) {
    const box = pic.getBoundingClientRect(), room = scr.clientHeight - 12 - (scr.scrollHeight - 12 - box.height), H = Math.round(Math.max(76, Math.min(g.bars.length || !g.lines.length ? 216 : 230, room / box.width * 360)));
    if (scr.scrollHeight > scr.clientHeight || H > 216) pic.outerHTML = plot(g, H);
  }
  scr.dataset.at = c.title + c.tab;
  scr.scrollTop = c.title === 'Calculate' && c.tab === 0 ? scr.scrollHeight : same ? was + c.scroll * 22 : 0;
  // two tabs at a time, with arrow shapes where one step leads to the next
  const flow = !/^(Calc|Graph)/.test(c.title), from = Math.max(0, Math.min(c.tab, c.tabs.length - 2)), round = c.title === 'Calculate';
  $c('.ctabs').className = `ctabs ${flow ? 'flow' : 'flat'}`;
  $c('.ctabs').innerHTML = c.home || c.tabs.length < 2 ? '' : `<button data-ck="tabl" aria-label="Previous tab" ${round || c.tab ? '' : 'disabled'}>${ci('tabl')}</button>${c.tabs.slice(from, from + 2).map((t, i) => `<button data-ct="tab:${from + i}" class="t ${from + i === c.tab ? 'on' : ''}">${t}</button>`).join('')}<button data-ck="tabr" aria-label="Next tab" ${round || c.tab < c.tabs.length - 1 ? '' : 'disabled'}>${ci('tabr')}</button>`;
  $c('.ctabs').onclick = e => { const b = e.target.closest('[data-ck]'); if (b) calculator({ press: b.dataset.ck }); };
  const menu = $c('.cmenu'), old = menu.dataset.t === c.menu?.title ? menu.querySelector('.cm')?.scrollTop : 0;
  menu.hidden = !c.menu; menu.dataset.t = c.menu?.title ?? '';
  const ticks = c.menu?.items.some(o => o.value === '✓');
  menu.innerHTML = c.menu ? `<div class="cbox"><b>${c.menu.head}</b><div class="cm">${c.menu.items.map((o, i) => `<button data-ct="m:${i}" class="cb ${i === c.menu.at ? 'hl' : ''}">${ticks ? `<span class="tk">${o.value === '✓' ? '✓' : ''}</span>` : ''}${opt(o)}<span>${o.label}</span><span class="v">${o.math}${ticks ? '' : o.value}</span>${o.more ? '<em>›</em>' : ''}</button>`).join('')}</div><i class="cbar" hidden></i></div>` : '';
  if (c.menu) { const m = menu.querySelector('.cm'), b = menu.querySelector('.cbar'); m.scrollTop = old ?? 0; m.onscroll = () => thumb(m, b); }
  menu.onclick = e => { if (e.target === menu) calculator({ press: 'back' }); };
  (c.menu ? menu.querySelector('.hl') : scr.querySelector('.hl,.here,td .hl'))?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  scr.querySelector('.ce')?.scrollIntoView({ block: 'nearest' });
  scr.querySelector('.caret')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  thumb(scr, $c('.cbar')); menu.querySelector('.cm')?.onscroll();
  if (first) seeEntry();
}
function plot(g, H = 216) {
  const W = 360, X = x => (x - g.x[0]) / (g.x[1] - g.x[0]) * W, Y = y => H - (y - g.y[0]) / (g.y[1] - g.y[0]) * H;
  const nice = (d, n) => { const p = 10 ** Math.floor(Math.log10(d / n)), m = d / n / p; return p * (m < 1.5 ? 1 : m < 3.5 ? 2 : m < 7.5 ? 5 : 10); };
  const ticks = ([a, b], n = 6) => { const s = nice(b - a, n), v = []; for (let k = Math.ceil(a / s); k * s <= b; k++) v.push(+(k * s).toPrecision(8)); return v; };
  const ax = Math.max(0, Math.min(W, X(0))), ay = Math.max(0, Math.min(H, Y(0))), cap = (v, m) => Math.max(-900, Math.min(m + 900, v)).toFixed(1), pt = ([x, y]) => `${cap(X(x), W)} ${cap(Y(y), H)}`, bw = g.bars.length ? Math.max(1, (X(g.bars[1]?.[0] ?? g.bars[0][0] + 1) - X(g.bars[0][0])) * .2) : 0;
  return `<svg class="plot" viewBox="0 0 ${W} ${H}" role="img" aria-label="Graph"><defs><clipPath id="gc"><rect width="${W}" height="${H}"/></clipPath></defs>
  ${ticks(g.x).map(t => `<path class="gr" d="M${X(t)} 0V${H}"/>${t ? `<text x="${Math.min(W - 10, Math.max(10, X(t)))}" y="${Math.min(H - 4, ay + 13)}" text-anchor="middle">${t}</text>` : ''}`).join('')}
  ${ticks(g.y, H / 36).filter(t => t > 0 || g.y[0] < -g.y[1] * .2).map(t => `<path class="gr" d="M0 ${Y(t)}H${W}"/>${t ? `<text x="${ax > W - 30 ? ax - 4 : ax + 4}" y="${Y(t) + 4}" text-anchor="${ax > W - 30 ? 'end' : 'start'}">${t}</text>` : ''}`).join('')}
  ${g.shade.length ? `<path class="area" clip-path="url(#gc)" d="M${g.shade.map(p => pt(p)).join('L')}Z"/>` : ''}${g.bars.map(([x, y, on]) => `<path class="bar ${on ? 'in' : ''}" d="M${(X(x) - bw / 2).toFixed(2)} ${Y(0)}V${Y(y).toFixed(2)}h${bw.toFixed(2)}V${Y(0)}z"/>`).join('')}
  <path class="ax" d="M0 ${ay}H${W}M${ax} 0V${H}"/><g clip-path="url(#gc)">${g.curves.map((c, i) => `<path class="cv c${g.lines[i] ?? i}" d="${c.map(p => 'M' + p.map(pt).join('L')).join('')}"/>`).join('')}
  ${g.curves.length && !(g.y[0] < 0 && g.y[0] > -g.y[1] * .2) ? `<text class="axn" x="${W - 5}" y="${Math.max(12, ay - 5)}" text-anchor="end">x</text><text class="axn" x="${ax > 20 ? ax - 5 : ax + 5}" y="12" text-anchor="${ax > 20 ? 'end' : 'start'}">y</text>` : ''}${g.curves.length && ax > 14 && ax < W && ay > 0 && ay < H - 14 ? `<text class="org" x="${ax - 4}" y="${ay + 14}" text-anchor="end">O</text>` : ''}${g.at ? `<path class="ptr" d="M${X(g.at[0]) - 9} ${Y(g.at[1])}h18M${X(g.at[0])} ${Y(g.at[1]) - 9}v18"/>` : ''}</g></svg>`;
}
const kinds = official => `<div class="turn"><div class="seg wideseg"><button data-kind="typed" class="${official ? '' : 'on'}">Typed</button><button data-kind="official" class="${official ? 'on' : ''}">Official</button></div></div>`;
// every page of a booklet in one long scroll, drawing only the ones near the screen
async function leaves(host, key, pages, onpage) {
  const doc = await openDoc(key); if (!host.isConnected) return;
  if (!doc || !doc.n) { host.innerHTML = '<div class="pad16">This file couldn’t be opened.</div>'; return; }
  const list = pages.filter(p => p <= doc.n), t = key === 'maths-book' ? .098 : TRIM(key); let i = -1, zoom = 1, busy = false, width = 0;
  host.innerHTML = list.map(p => `<div class="paper" data-leaf="${p}"><canvas></canvas></div>`).join('');
  const kids = [...host.children], full = () => host.clientWidth * zoom / (1 - 2 * t);
  const layout = () => { width = host.clientWidth; const w = full(); kids.forEach((d, k) => { const h = w * doc.shape(list[k] - 1); d.style.cssText = `width:${width * zoom}px;height:${h * (1 - 1.1 * t)}px`; d.firstChild.style.cssText = `width:${w}px;height:${h}px;left:${-w * t}px;top:${-h * t * .55}px`; }); };
  const fill = () => {
    if (busy || !host.isConnected) return;
    kids.forEach((d, k) => { if (Math.abs(k - i) > 3 && d.firstChild.width > 1 && d.dataset.px) { d.firstChild.width = d.firstChild.height = 1; delete d.dataset.px; } });
    const px = Math.round(Math.min(2400, full() * Math.min(3, devicePixelRatio || 1)));
    const k = [i, i + 1, i - 1, i + 2].find(k => kids[k] && +kids[k].dataset.px !== px); if (k == null) return;
    busy = true; setTimeout(() => { busy = false; if (!host.isConnected) return; const m = doc.draw(list[k] - 1, px), c = kids[k].firstChild; kids[k].dataset.px = px; if (m) { c.width = m.width; c.height = m.height; c.getContext('2d').putImageData(m, 0, 0); } fill(); }, 0);
  };
  const look = () => { const y = host.scrollTop + host.clientHeight * .4; let n = kids.findIndex(d => d.offsetTop + d.offsetHeight > y); if (n < 0) n = kids.length - 1; if (n !== i) { i = n; onpage(list[i], i, list.length); } fill(); };
  const jump = k => { host.scrollTop = kids[k].offsetTop; look(); };
  host.onscroll = look;
  host.goto = p => { let k = list.findIndex(x => x >= p); jump(k < 0 ? list.length - 1 : k); };
  host.step = d => jump(Math.max(0, Math.min(list.length - 1, i + d)));
  host.zoom = () => { const d = kids[i], at = (host.scrollTop - d.offsetTop) / d.offsetHeight; zoom = zoom > 1 ? 1 : 1.7; layout(); host.scrollTop = d.offsetTop + at * d.offsetHeight; look(); return zoom > 1; };
  new ResizeObserver((_, o) => { if (!host.isConnected) return o.disconnect(); if (host.clientWidth === width || !host.clientWidth) return; const d = kids[Math.max(0, i)], at = (host.scrollTop - d.offsetTop) / d.offsetHeight; layout(); host.scrollTop = d.offsetTop + at * d.offsetHeight; look(); }).observe(host);
  layout();
}
// the arrow keys turn the pages when nothing is being typed
document.addEventListener('keydown', e => {
  const h = over.hidden ? null : over.querySelector('.leaves'); if (!h?.step || focus || e.ctrlKey || e.altKey || e.metaKey || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) return;
  const d = { ArrowRight: 1, PageDown: 1, ArrowLeft: -1, PageUp: -1 }[e.key]; if (d) { e.preventDefault(); h.step(d); }
});
async function officialBook(subject) {
  const { key, sections, pages } = ask('official', { subject }), topic = q?.topicId, here = sections.find(s => topic && s.topics.includes(topic));
  over.hidden = false; over.className = 'book';
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close booklet">✕</button><b>${bookName(subject)}</b><small class="count muted"></small><button class="zoom" hidden>Zoom</button></div>${kinds(true)}
  <div class="turn"><button class="icon" data-step="-1" aria-label="Previous page">‹</button><select class="entry" aria-label="Section">${sections.map(s => `<option value="${s.page}">${s.name}</option>`).join('')}</select><button class="icon" data-step="1" aria-label="Next page">›</button></div><div class="obody leaves"><p class="muted pad16">Opening…</p></div>`;
  over.querySelectorAll('[data-kind]').forEach(b => b.onclick = () => { put('bookkind', b.dataset.kind); booklet(subject); });
  const host = over.querySelector('.leaves'), sel = over.querySelector('select'), z = over.querySelector('.zoom'), steps = over.querySelectorAll('[data-step]');
  if (!native && !get('storekey') && !(await db.keys('files')).includes(key)) { host.innerHTML = '<div class="pad16"><p>To use the official booklet, connect your papers first: open <b>Papers</b> and follow the steps there. The typed one works without it.</p></div>'; return; }
  const mark = (n, i, of) => { put('officialat' + subject, n); const s = sections.filter(s => s.page <= n).pop(); if (s) sel.value = s.page; over.querySelector('.count').textContent = `${i + 1} of ${of}`; steps[0].disabled = i === 0; steps[1].disabled = i === of - 1; };
  const from = here?.page ?? get('officialat' + subject) ?? 1;
  await leaves(host, key, pages, mark); if (!host.goto) return;
  host.goto(from); z.hidden = false; z.onclick = () => z.classList.toggle('on', host.zoom());
  steps.forEach(b => b.onclick = () => host.step(+b.dataset.step));
  sel.onchange = () => { host.goto(+sel.value); sel.blur(); };
}
function booklet(subject, open) {
  const { pages } = ask('book', { subject }); if (!pages.length) return;
  if (!open && get('bookkind') === 'official') return officialBook(subject);
  const pins = new Set(ask('marks')), all = pages.flatMap(p => p.blocks.map((b, k) => [b, p.keys[k]])).filter(x => pins.has(x[1]));
  if (all.length) pages.unshift({ name: 'Pinned', topics: [], blocks: all.map(x => x[0]), keys: all.map(x => x[1]) });
  const face = (p, k) => p.keys[k] ? `<div class="pinbox">${p.blocks[k]}<button class="mk ${pins.has(p.keys[k]) ? 'on' : ''}" data-pin="${esc(p.keys[k])}" aria-label="Pin this" aria-pressed="${pins.has(p.keys[k])}">${MARK}</button></div>` : p.blocks[k];
  over.hidden = false; over.className = 'book';
  const topic = q?.topicId, here = pages.findIndex(p => topic && p.topics.includes(topic));
  const named = pages.findIndex(p => p.name === (open ?? get('bookat' + subject)));
  let i = open && named >= 0 ? named : here >= 0 ? here : Math.max(0, named);
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close booklet">✕</button><b>${bookName(subject)}</b></div>${kinds(false)}
  <div class="turn"><button class="icon" data-turn="-1" aria-label="Previous page">‹</button><select class="entry" aria-label="Page">${pages.map((p, n) => `<option value="${n}">${p.name}</option>`).join('')}</select><button class="icon" data-turn="1" aria-label="Next page">›</button></div>
  <div class="turn"><input class="entry" type="search" placeholder="Search the booklet" aria-label="Search the booklet"></div><div class="obody pad16"></div>`;
  const body = over.querySelector('.obody'), sel = over.querySelector('select'), find = over.querySelector('input');
  const plain = document.createElement('div'), words = pages.map(p => p.blocks.map(b => { plain.innerHTML = b; return (p.name + ' ' + plain.textContent).toLowerCase(); }));
  const go = n => { i = Math.max(0, Math.min(pages.length - 1, n)); find.value = ''; sel.value = i; body.innerHTML = `<h2>${pages[i].name}</h2>` + pages[i].blocks.map((_, k) => face(pages[i], k)).join(''); body.scrollTop = 0; put('bookat' + subject, pages[i].name); over.querySelectorAll('[data-turn]').forEach(b => b.disabled = +b.dataset.turn < 0 ? i === 0 : i === pages.length - 1); };
  over.querySelectorAll('[data-kind]').forEach(b => b.onclick = () => { put('bookkind', b.dataset.kind); booklet(subject); });
  sel.onchange = () => go(+sel.value);
  over.querySelectorAll('[data-turn]').forEach(b => b.onclick = () => go(i + +b.dataset.turn));
  find.oninput = () => {
    const w = find.value.toLowerCase().split(/\s+/).filter(Boolean); if (!w.length) return go(i);
    const out = pages.map((p, n) => { if (all.length && !n) return ''; const hit = p.blocks.map((_, k) => k).filter(k => w.every(x => words[n][k].includes(x))); return hit.length ? `<h2>${p.name}</h2>${hit.slice(0, 6).map(k => face(p, k)).join('')}` : ''; }).join('');
    body.innerHTML = out || '<p class="muted">Nothing found.</p>'; body.scrollTop = 0;
  };
  body.onclick = e => {
    const b = e.target.closest('[data-pin]'); if (!b) return; const y = body.scrollTop, name = pages[i].name, text = find.value;
    ask('mark', { key: b.dataset.pin }); save(); toast(pins.has(b.dataset.pin) ? 'Unpinned' : 'Pinned. It’s now at the front of this booklet');
    booklet(subject, name); if (text) { const f = over.querySelector('input'); f.value = text; f.oninput(); } over.querySelector('.obody').scrollTop = y;
  };
  // a sideways flick turns the page, unless it is scrolling something wide
  let at = null;
  body.ontouchstart = e => { let n = e.target; while (n !== body && n.scrollWidth <= n.clientWidth + 2) n = n.parentElement; at = n === body && e.touches.length === 1 && !find.value ? [e.touches[0].clientX, e.touches[0].clientY] : null; };
  body.ontouchend = e => { if (!at) return; const x = e.changedTouches[0].clientX - at[0], y = e.changedTouches[0].clientY - at[1]; at = null; if (Math.abs(x) > 60 && Math.abs(x) > 2 * Math.abs(y)) go(i + (x < 0 ? 1 : -1)); };
  go(i);
}
const getFile = (key, url, board, fetches) => fetches
  ? `<button class="btn" data-fetch="${key}" data-url="${url}">Download from ${board}</button>`
  : native && url ? `<p class="muted">OCR only gives papers to a person using a browser. This opens it there. Save it to Downloads, and it appears here by itself.</p><button class="btn" data-byhand="${key}">Get it from ${board}</button>`
  : `<ol class="steps"><li>${url ? `<a href="${url}" target="_blank" rel="noopener">Open it on ${board}’s site</a>` : `Find it on <a href="https://www.ocr.org.uk/qualifications/as-and-a-level/computer-science-h046-h446-from-2015/assessment/" target="_blank" rel="noopener">${board}’s past paper page</a>`}</li><li>Tap Share, then Save to Files</li><li><label class="btn quiet">Choose the file<input type="file" accept="application/pdf,.pdf" data-put="${key}" hidden></label></li></ol>`;

// ---- Textbooks
let bsub = get('bsub') ?? 0, chaps;
const chapters = () => chaps ??= ask('chapters');
// results from the books, the booklets, the cards and the topics
function found(text) {
  const r = ask('search', { text }), n = r.all ?? {}, more = l => l.length ? `<button class="btn quiet" data-act="lookmore">Show ${l.length} more</button><div class="card" hidden>${l.join('')}</div>` : '';
  // a few of each, so that every kind is near the top
  const part = (name, k, f) => { const l = r[k].map(f); return l.length ? `<h2>${name}</h2><div class="card">${l.slice(0, 4).join('')}</div>${more(l.slice(4))}${n[k] > l.length ? `<p class="muted" style="margin-top:8px">These are the best ${l.length} of ${n[k]}. Add another word to narrow it down.</p>` : ''}` : ''; };
  return part('Books', 'books', h => `<button class="item hit" data-${h.guide ? 'guide' : 'chapter'}="${h.id}" data-at="${h.at}">${dot(h.subject)}<span>${h.name}<small>${h.chapter}</small><small class="said">${h.line}</small></span></button>`)
    + part('Formulas', 'formulas', f => `<div class="item hit">${dot(f.subject)}<span>${f.html}<button class="use" data-bookof="${f.book}" data-page="${f.page}">${f.page} ›</button></span></div>`)
    + part('Simulations', 'labs', l => `<button class="item hit" data-lab="${l.id}">${dot(2)}<span>${l.name}<small>${l.about}</small></span></button>`)
    + part('Cards', 'cards', c => `<details><summary>${dot(c.subject)}<span>${c.front}<small>${c.topic}</small></span><b class="muted">›</b></summary><div class="ans">${c.back}</div></details>`)
    + part('Topics to practise', 'topics', t => `<details><summary>${dot(t.subject)}<span>${t.name}<small class="why">${t.line}</small></span><b class="muted">›</b></summary>${topicLinks(t)}</details>`)
    || (text.trim().length < 2 ? '' : '<p class="muted">Nothing found. Try fewer words.</p>');
}
let looked = '', lookSoon;
const lookIn = (box, host, then) => box.oninput = () => { clearTimeout(lookSoon); lookSoon = setTimeout(() => { if (!host.isConnected) return; looked = box.value; host.innerHTML = found(looked); then?.(looked.trim().length > 1); }, 120); };
function searchPage() {
  turn++; page.scrollTop = 0; cover();
  top_.innerHTML = `<button class="icon" data-tab="${tab}" aria-label="Back">‹</button><h1>Search</h1>`;
  page.innerHTML = `<input class="entry" type="search" placeholder="Search everything" aria-label="Search everything" style="margin:12px 0"><p class="muted">Books, formulas, cards and topics to practise.</p><div data-found></div>`;
  const box = page.querySelector('input'), host = page.querySelector('[data-found]'); lookIn(box, host);
  box.value = looked; host.innerHTML = found(looked); box.focus(); box.select();
}
// how far you've read, one place for each subject
const reading = () => { const r = get('reading') ?? {}, c = r.id && chapters().find(c => c.id === r.id); return r.id ? c ? { [c.subject]: r } : {} : r; };
const readTo = (id, at) => { const c = chapters().find(c => c.id === id); if (c) put('reading', { ...reading(), [c.subject]: { id, at } }); };
function books() {
  cover(bsub); top_.innerHTML = '<h1>Books</h1>' + tools(bsub) + subs('bsub', bsub);
  const marked = ask('bookmarks').filter(b => b.subject === bsub), list = chapters().filter(c => c.subject === bsub), last = reading()[bsub], lc = last && chapters().find(c => c.id === last.id), groups = [...new Set(list.map(c => c.paper))];
  page.innerHTML = `<input class="entry" type="search" placeholder="Search everything" aria-label="Search everything" style="margin:12px 0"><div data-hits hidden></div><div data-shelf>
  ${lc ? `<button class="btn" data-chapter="${lc.id}" data-at="${last.at}" style="margin-bottom:4px">Carry on: ${lc.sections[last.at] ?? lc.name}</button>` : ''}
  ${marked.length ? `<h2>Bookmarks</h2><div class="card">${marked.map(b => `<button class="item" data-${b.guide ? 'guide' : 'chapter'}="${b.id}" data-at="${b.at}"><span></span><span>${b.name}<small>${b.chapter}</small></span><b class="muted">›</b></button>`).join('')}</div>` : ''}
  ${groups.map(g => `<h2>${g}</h2><div class="card">${list.filter(c => c.paper === g).map(c => `<button class="item" data-chapter="${c.id}"><span></span><span>${c.name}<small>${c.covers}</small></span><b class="muted">›</b></button>`).join('')}</div>`).join('') || '<div class="card"><p class="muted">This book isn’t written yet.</p></div>'}${beyond(bsub)}</div>`;
  const hits = page.querySelector('[data-hits]'), shelf = page.querySelector('[data-shelf]'); lookIn(page.querySelector('input'), hits, on => { hits.hidden = !on; shelf.hidden = on; });
}
// one chapter, in the page or beside a question
function chapterIn(host, id, at, keepPlace, given) {
  const c = given ?? ask('chapter', { id }); if (!c) return; host.chapter = id;
  host.innerHTML = `<div class="read"><details class="card toc"><summary>${given ? 'On this page' : 'In this chapter'}</summary>${c.sections.map((s, i) => `<button class="item" data-sec="${i}"><span></span><span>${s.name}</span></button>`).join('')}</details>${c.sections.map((s, i) => `<section data-s="${i}"><h2>${s.name}<button class="mk" data-mk="${i}" aria-label="Bookmark this section">${MARK}</button></h2>${s.html}</section>`).join('')}</div>`;
  const key = i => `b:${id}:${c.sections[i].name}`, has = new Set(ask('marks'));
  host.querySelectorAll('[data-mk]').forEach(b => { const on = v => { b.classList.toggle('on', v); b.ariaPressed = v; }; on(has.has(key(b.dataset.mk))); b.onclick = () => { const v = !b.classList.contains('on'); ask('mark', { key: key(b.dataset.mk) }); save(); on(v); toast(v ? 'Bookmarked' : 'Bookmark removed'); }; });
  const go = i => { const s = host.querySelector(`[data-s="${i}"]`); if (s) host.scrollTop += s.getBoundingClientRect().top - host.getBoundingClientRect().top - 4; };
  host.querySelectorAll('[data-sec]').forEach(b => b.onclick = () => { host.querySelector('.toc').open = false; go(b.dataset.sec); });
  host.scrollTop = 0; if (at) go(at);
  let wait; host.onscroll = !keepPlace ? null : () => { clearTimeout(wait); wait = setTimeout(() => {
    if (!host.querySelector('.read')) return host.onscroll = null;
    if (host.chapter !== id) return;
    const top = host.getBoundingClientRect().top + 80; let n = 0; host.querySelectorAll('[data-s]').forEach((s, i) => { if (s.getBoundingClientRect().top <= top) n = i; }); readTo(id, n); }, 200); };
  return c;
}
function openChapter(id, at = 0) {
  const c = chapters().find(x => x.id === id); if (!c) return;
  if (tab !== 'books') { tab = 'books'; bar(); } bsub = c.subject; put('bsub', bsub); readTo(id, at); cover(bsub);
  top_.innerHTML = `<button class="icon" data-tab="books" aria-label="Back">‹</button><div class="mid"><b>${c.name}</b><small>${c.paper}</small></div>`;
  chapterIn(page, id, at, true);
  const same = chapters().filter(x => x.paper === c.paper && x.subject === c.subject), next = same[same.indexOf(c) + 1], n = ask('topics')[c.subject].topics.find(t => t.id === id)?.questions;
  page.insertAdjacentHTML('beforeend', `<h2>Now try it</h2>${n ? `<button class="btn" data-topic="${id}">Practise this</button>` : ''}<button class="btn quiet" data-deck="${id}" style="margin-top:10px">Flashcards on this</button>${next ? `<button class="btn quiet" data-chapter="${next.id}" style="margin-top:10px">Next: ${next.name}</button>` : ''}`);
  const sims = c.subject === 2 ? ask('labs').filter(l => l.topic === id || id === (alfie ? 'ch.prac' : 'p.prac') && l.rp) : [];
  if (sims.length) page.insertAdjacentHTML('beforeend', `<h2>Simulations</h2><div class="card">${sims.map(simRow).join('')}</div>`);
}
function readBeside(id) {
  over.hidden = false; over.className = 'book';
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close book">✕</button><b>${chapters().find(c => c.id === id).name}</b></div><div class="obody pad16"></div>`;
  chapterIn(over.querySelector('.obody'), id, 0, false);
}

// ---- Simulations: physics experiments to run, measure and plot
const labs = {}; // settings and readings, kept while the app is open
const simRow = l => `<button class="item" data-lab="${l.id}"><span></span><span>${l.name}<small>${l.about}</small></span><b class="muted">›</b></button>`;
function sims() {
  turn++; page.scrollTop = 0; cover(2);
  top_.innerHTML = '<button class="icon" data-tab="books" aria-label="Back">‹</button><h1>Simulations</h1>';
  const all = ask('labs'), rest = all.filter(l => !l.rp);
  page.innerHTML = `<h2>Required practicals</h2><div class="card">${all.filter(l => l.rp).sort((a, b) => a.rp - b.rp).map(l => `<button class="item" data-lab="${l.id}"><b class="rp">${l.rp}</b><span>${l.name}<small>${l.about}</small></span><b class="muted">›</b></button>`).join('')}</div>
  ${[...new Set(rest.map(l => l.topicName))].map(t => `<h2>${t}</h2><div class="card">${rest.filter(l => l.topicName === t).map(simRow).join('')}</div>`).join('')}`;
}
function lab(id) {
  const L = ask('lab', { id }); if (L.error) return;
  if (tab !== 'books') { tab = 'books'; bar(); } bsub = 2; put('bsub', 2);
  turn++; page.scrollTop = 0; cover(2);
  const k = labs[id] ??= { v: L.set.map(s => s.start), rows: [], at: null };
  const shown = (s, x) => L.id === 'vernier' && !s.names.length && !k.v[1] ? '' : `${x.toFixed((String(s.step).split('.')[1] ?? '').length).replace('-', '−')}${s.unit && !/^[°%]/.test(s.unit) ? ' ' : ''}${s.unit}`;
  top_.innerHTML = `<button class="icon" data-act="sims" aria-label="Back">‹</button><div class="mid"><b>${L.name}</b><small>${L.rp ? `Required practical ${L.rp}` : L.topicName}</small></div>`;
  page.innerHTML = `<div class="split lab"><div>
    <p class="labsay">${L.about}</p>
    <svg class="labpic" viewBox="0 0 360 220" role="img" aria-label="${L.name}"></svg>
    <div class="labplay" hidden><button class="btn quiet" data-l="play">Play</button><button class="btn quiet" data-l="again">Start again</button></div>
    <dl class="labout"></dl>
    ${L.set.map((s, i) => s.names.length ? `<div class="labset"><span>${s.name}</span><div class="labpick">${s.names.map((n, j) => `<button data-l="pick" data-n="${i}" data-to="${j}">${n}</button>`).join('')}</div></div>`
      : `<div class="labset"><label for="lab${i}">${s.name}</label><output data-out="${i}"></output><div class="labslide"><button data-l="step" data-n="${i}" data-to="-1" aria-label="Less">−</button><input id="lab${i}" type="range" data-set="${i}" min="${s.min}" max="${s.max}" step="${s.step}"><button data-l="step" data-n="${i}" data-to="1" aria-label="More">+</button></div></div>`).join('')}
  </div><div>
    ${L.cols.length ? `<h2>Your readings</h2><p class="muted">${L.vary == null ? 'Press play, and take readings as it runs.' : `Change the ${L.set[L.vary].name[0].toLowerCase() + L.set[L.vary].name.slice(1)} between readings, and keep everything else the same.`}</p>
    <div class="labtake"><button class="btn" data-l="take">Take a reading</button>${L.vary == null ? '' : '<button class="btn quiet" data-l="all">Take a full set</button>'}</div><p class="muted" data-note hidden></p><div data-rows></div>` : ''}
    <h2>What to do</h2><ol class="labsteps">${L.steps.map(s => `<li>${s}</li>`).join('')}</ol>
    <h2>Check yourself</h2><div class="card">${L.asks.map(([a, b]) => `<details><summary><span>${a}</span><b class="muted">›</b></summary><div class="ans">${b}</div></details>`).join('')}</div>
    ${ask('guides').filter(g => g.labs.includes(id)).map(g => `<button class="btn quiet" data-guide="${g.id}" style="margin-bottom:10px">Read the full practical</button>`).join('')}<button class="btn quiet" data-chapter="${L.topic}">Read the chapter</button>
  </div></div>`;
  const $l = s => page.querySelector(s), pic = $l('.labpic'), play = $l('[data-l=play]'), root = $l('.lab');
  let t = 0, end = 0, on = false, last = 0;
  const draw = () => {
    const f = ask('labframe', { id, v: k.v, t }); end = f.end ?? Infinity; pic.innerHTML = f.svg;
    $l('.labout').innerHTML = f.out.map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('');
    $l('.labplay').hidden = end === 0; $l('[data-l=again]').hidden = end === Infinity;
    play.textContent = on ? 'Pause' : t >= end ? 'Play again' : 'Play';
  };
  const tick = now => {
    if (!pic.isConnected || !on) return;
    requestAnimationFrame(tick);
    if (now - last < 30) return;
    t = Math.min(end, t + Math.min(.1, (now - last) / 1000)); last = now;
    if (t >= end) on = false;
    if (document.visibilityState === 'visible') draw();
  };
  const run = yes => { on = yes; if (yes) { if (t >= end) t = 0; last = performance.now(); requestAnimationFrame(tick); } draw(); };
  const stale = () => k.rows.length > 0 && k.v.some((x, i) => i !== L.vary && x !== k.at[i]);
  const note = say => { const n = $l('[data-note]'); if (n) { n.hidden = !say; n.textContent = say; } };
  const settings = () => {
    L.set.forEach((s, i) => { if (s.names.length) root.querySelectorAll(`[data-l=pick][data-n="${i}"]`).forEach(b => { const y = +b.dataset.to === k.v[i]; b.classList.toggle('on', y); b.ariaPressed = y; }); else { $l(`[data-set="${i}"]`).value = k.v[i]; $l(`[data-out="${i}"]`).textContent = shown(s, k.v[i]); } });
    note(stale() ? 'You’ve changed the setup, so your next reading starts a new table.' : '');
  };
  const set = (i, x) => {
    const s = L.set[i], to = Math.min(s.max, Math.max(s.min, s.min + Math.round((x - s.min) / s.step) * s.step));
    k.v[i] = +to.toFixed(6); settings();
    if (end !== Infinity) { t = 0; on = false; }
    draw();
  };
  const table = () => {
    const host = $l('[data-rows]'); if (!host) return;
    if (!k.rows.length) return host.innerHTML = '';
    const g = L.graph && ask('labgraph', { id, v: k.at, rows: k.rows }), open = host.querySelector('details')?.open;
    host.innerHTML = `<div class="scroll"><table><tr>${L.cols.map(c => `<th>${c.name}${c.unit ? ` / ${c.unit}` : ''}</th>`).join('')}</tr>${k.rows.map(r => `<tr>${r.map((x, i) => `<td>${x.toFixed(L.cols[i].dp).replace('-', '−')}</td>`).join('')}</tr>`).join('')}</table></div>
    <div class="labtake"><button class="btn quiet" data-l="undo">Undo last</button><button class="btn quiet" data-l="clear">Clear</button></div>
    ${g ? `<h2>Your graph</h2><p class="labaxis">${g.y}</p><svg class="labpic" viewBox="0 0 360 212" role="img" aria-label="Graph of your readings">${g.svg}</svg><p class="labaxis x">${g.x}</p>
    ${!g.line ? '' : g.gradient == null ? '<p class="muted">Take at least three different readings to draw a line of best fit.</p>' : `<dl class="labout"><div><dt>Gradient</dt><dd>${g.gradient}</dd></div><div><dt>Intercept</dt><dd>${g.intercept}</dd></div></dl>
    ${g.results.length ? `<div class="card"><details${open ? ' open' : ''}><summary><span>What does that give?</span><b class="muted">›</b></summary><div class="ans">${g.results.map(r => `<p>${r.name}: <b>${r.value}</b><br><span class="muted">It should be ${r.want}, so you’re ${r.off}% out.</span></p>`).join('')}</div></details></div>` : ''}`}` : ''}`;
  };
  // back to an empty table if the setup isn't the one the last readings were for
  const fresh = () => { if (stale()) k.rows = []; k.at = [...k.v]; };
  const sort = () => k.rows.sort((a, b) => a[0] - b[0]);
  root.addEventListener('input', e => { if (e.target.dataset.set) set(+e.target.dataset.set, +e.target.value); });
  root.addEventListener('click', e => {
    const b = e.target.closest('[data-l]'); if (!b) return; const { l, n, to } = b.dataset;
    if (l === 'play') run(!on);
    else if (l === 'again') { t = 0; run(true); }
    else if (l === 'pick') set(+n, +to);
    else if (l === 'step') set(+n, k.v[n] + L.set[n].step * to);
    else if (l === 'take') { const r = ask('labread', { id, v: k.v, t }); if (r.error) return toast(r.error); fresh(); if (k.rows.length >= 30) return toast('That’s plenty of readings'); k.rows.push(r.row); sort(); settings(); table(); }
    else if (l === 'all') {
      const s = L.set[L.vary], got = [];
      for (let i = 0; i < 8; i++) { const v = [...k.v]; v[L.vary] = +(s.min + Math.round((s.max - s.min) * i / 7 / s.step) * s.step).toFixed(6); const r = ask('labread', { id, v, t }); if (!r.error && !got.some(g => g[0] === r.row[0] && s.max - s.min < 8 * s.step)) got.push(r.row); }
      if (!got.length) return toast('Nothing to measure with this setup'); k.rows = got; k.at = [...k.v]; sort(); settings(); table();
    }
    else if (l === 'undo') { k.rows.pop(); settings(); table(); }
    else if (l === 'clear') { k.rows = []; settings(); table(); }
  });
  settings(); table(); draw();
  if (end === Infinity && !matchMedia('(prefers-reduced-motion:reduce)').matches) run(true);
}

// ---- Practise and explore: the part below the chapters in each subject's book
const lastly = (say, small, attr) => `<button class="item" ${attr}><span></span><span>${say}<small>${small}</small></span><b class="muted">›</b></button>`;
function beyond(s) {
  const rows = s === 0 ? lastly('The large data set', 'A full guide, the real weather data to explore, and questions', 'data-guide="lds"')
    : s === 2 ? lastly('Required practicals', 'All 12, written up in full', 'data-act="practicals"') + lastly('Simulations', `${ask('labs').length} experiments to run, measure and plot`, 'data-act="sims"')
    : s === 3 ? lastly('OCR reference language', 'A full guide, an editor that runs your code, and tasks', 'data-guide="erl"') + lastly('Little Man Computer', 'A full guide, a working LMC, and tasks', 'data-guide="lmc"') + lastly('Logic gates', 'A full guide, circuits to switch on and off, and questions', 'data-guide="logic"') : '';
  return rows ? `<h2 class="beyond">Practise and explore</h2><div class="card">${rows}</div>` : '';
}
const inBooks = s => { if (tab !== 'books') { tab = 'books'; bar(); } bsub = s; put('bsub', s); turn++; page.onscroll = null; page.scrollTop = 0; cover(s); };
const topBar = (back, name, small, s) => top_.innerHTML = `<button class="icon" ${back} aria-label="Back">‹</button><div class="mid"><b>${name}</b><small>${small}</small></div>${tools(s)}`;
function practicals() {
  inBooks(2); topBar('data-tab="books"', 'Required practicals', SCIENCE, 2);
  page.innerHTML = `<p class="muted" style="margin:14px 0">Each one has the method, the graph, what goes wrong, and exam questions.</p><div class="card">${ask('guides').filter(g => g.number).map(g => `<button class="item" data-guide="${g.id}"><b class="rp">${g.number}</b><span>${g.name}${g.labs.length ? '<small>With a simulation</small>' : ''}</span><b class="muted">›</b></button>`).join('')}</div>`;
}
// what each one has beside its guide, and the one last open
const PARTS = { lds: [['Explore', dataLook], ['Practice', dataAsk]], erl: [['Editor', h => coder(h, 'erl')], ['Tasks', h => taskList(h, 'erl')]], lmc: [['Editor', h => coder(h, 'lmc')], ['Tasks', h => taskList(h, 'lmc')]], logic: [['Explore', gates], ['Practice', gateAsk]] }, partAt = {};
function guide(id, at, part) {
  const G = ask('guide', { id }); if (!G) return;
  const more = PARTS[id]; if (at != null) partAt[id] = 0; else if (part != null) partAt[id] = part;
  const n = more ? partAt[id] ?? 0 : 0;
  inBooks(G.subject); topBar(G.number ? 'data-act="practicals"' : 'data-tab="books"', G.name, G.place, G.subject);
  const tabs = more ? `<div class="seg wideseg parts" role="tablist">${['Guide', ...more.map(m => m[0])].map((m, i) => `<button role="tab" aria-selected="${i === n}" class="${i === n ? 'on' : ''}" data-guide="${id}" data-part="${i}">${m}</button>`).join('')}</div>` : '';
  if (n) { page.innerHTML = tabs + '<div data-host></div>'; more[n - 1][1](page.querySelector('[data-host]')); return; }
  chapterIn(page, id, at ?? 0, false, G);
  const runs = G.labs.map(l => `<button class="btn quiet" data-lab="${l.id}" style="margin-top:10px">Run it: ${l.name}</button>`).join('');
  page.insertAdjacentHTML('afterbegin', tabs + (G.labs.length ? `<div class="runs">${runs}</div>` : ''));
  if (at) page.querySelector(`[data-s="${at}"]`)?.scrollIntoView();
  if (G.number) { const next = ask('guides').find(g => g.number === G.number + 1); page.insertAdjacentHTML('beforeend', `${next ? `<button class="btn quiet" data-guide="${next.id}" style="margin-top:14px">Next: ${next.name}</button>` : ''}`); }
}

// ---- Writing code
const codes = () => get('codes') ?? {}, keepCode = (id, src) => put('codes', { ...codes(), [id]: src });
const FIRST = { erl: 'total = 0\nfor i = 1 to 5\n    total = total + i\n    print("So far: " + str(total))\nnext i', lmc: '      INP\nloop  OUT\n      SUB one\n      BRZ end\n      BRA loop\nend   HLT\none   DAT 1' };
const CODEKEYS = { erl: ['⇥', '=', '"', '(', ')', '[', ']', ',', '.', ':', '+', '-', '*', '/', '<', '>', '!', '^', '//'], lmc: ['⇥', 'LDA', 'STA', 'ADD', 'SUB', 'INP', 'OUT', 'BRA', 'BRZ', 'BRP', 'HLT', 'DAT'] };
const safe = t => String(t).replace(/[&<>"]/g, c => `&#${c.charCodeAt(0)};`);
function coder(host, lang, task) {
  const id = task?.id ?? lang, first = task ? task.start : FIRST[lang];
  host.innerHTML = `${task ? `<div class="said">${task.brief}</div>${task.example?.in.length ? `<p class="muted">For example, entering ${task.example.in.map(safe).join(', then ')} gives ${task.example.out.map(safe).join(', then ')}.</p>` : ''}` : `<p class="muted" style="margin:12px 0">${lang === 'erl' ? 'Write a program and press Run. It can read the files scores.txt and words.txt.' : 'Write a program and press Run. Then step through it, or play it to the end.'}</p>`}
  <div class="split"><div><div class="code"><div class="nums" aria-hidden="true"></div><textarea wrap="off" autocapitalize="off" autocorrect="off" autocomplete="off" spellcheck="false" aria-label="Your code"></textarea></div>
  <div class="ckeysrow">${CODEKEYS[lang].map(k => `<button data-k="${safe(k)}"${k === '⇥' ? ' aria-label="Indent"' : ''}>${safe(k)}</button>`).join('')}</div>
  <div class="labtake"><button class="btn" data-c="run">Run</button>${task ? '<button class="btn" data-c="check">Check it</button>' : ''}<button class="btn quiet" data-c="reset">Start again</button></div><div data-say role="status"></div></div><div data-out></div></div>
  ${task ? `<div class="card" style="margin-top:14px"><details><summary><span>Show an answer</span><b class="muted">›</b></summary><pre>${safe(task.answer)}</pre></details></div><button class="btn quiet" data-guide="${lang}" data-part="2" style="margin-top:12px">All the tasks</button>` : ''}`;
  const box = host.querySelector('textarea'), nums = host.querySelector('.nums'), out = host.querySelector('[data-out]'), say = host.querySelector('[data-say]');
  let wrong = 0;
  const number = () => { const n = box.value.split('\n').length; nums.innerHTML = Array.from({ length: n }, (_, i) => `<span class="${i + 1 === wrong ? 'bad' : ''}">${i + 1}</span>`).join(''); box.rows = Math.min(22, Math.max(8, n + 1)); };
  const fault = l => { wrong = l; number(); };
  const edited = () => { keepCode(id, box.value); say.innerHTML = ''; wrong = 0; number(); };
  const type = t => { box.focus(); if (!document.execCommand('insertText', false, t)) { box.setRangeText(t, box.selectionStart, box.selectionEnd, 'end'); edited(); } };
  box.value = codes()[id] ?? first; number();
  box.oninput = edited; box.onscroll = () => { nums.scrollTop = box.scrollTop; };
  box.onkeydown = e => {
    if (e.key === 'Escape') { box.blur(); e.stopPropagation(); return; }
    if (e.key === 'Tab' && !e.shiftKey && !e.ctrlKey && !e.altKey) { e.preventDefault(); type('    '); }
    else if (e.key === 'Enter' && !e.isComposing && !e.ctrlKey) {
      e.preventDefault();
      const line = box.value.slice(0, box.selectionStart).split('\n').pop(), pad = line.match(/^ */)[0];
      type('\n' + (lang === 'lmc' ? '      ' : pad + (/^\s*(if|elseif|else|for|while|do|switch|case|default|function|procedure|public (function|procedure)|private (function|procedure)|class)\b/.test(line) && !/^\s*(do\w|for\w)/.test(line) ? '    ' : '')));
    }
  };
  // a key mustn't take the cursor away from the code
  host.querySelector('.ckeysrow').onpointerdown = e => { if (e.target.closest('button') && e.pointerType === 'mouse') e.preventDefault(); };
  host.querySelector('.ckeysrow').onclick = e => { const k = e.target.closest('button')?.dataset.k; if (k) type(k === '⇥' ? '    ' : lang === 'lmc' ? k + (/INP|OUT|HLT/.test(k) ? '' : ' ') : k); };
  const run = lang === 'erl' ? () => runErl(out, box.value, fault) : () => runLmc(out, box.value, fault);
  host.onclick = e => {
    const c = e.target.closest('[data-c]')?.dataset.c; if (!c) return;
    if (c === 'run') { say.innerHTML = ''; run(); if (innerWidth < 900) out.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); }
    else if (c === 'reset') { if (box.value === first || confirm('Clear what you’ve written here?')) { box.value = first; edited(); out.innerHTML = ''; } }
    else if (c === 'check') { const r = ask('taskcheck', { id, src: box.value }); if (r.ok) save(); say.innerHTML = `<div class="tb ${r.ok ? 'key' : 'slip'}"><b>${r.ok ? 'Correct' : `Passed ${r.passed} of ${r.of} tests`}</b><p>${safe(r.say)}</p></div>`; }
  };
}
const asking = (host, label, then) => {
  host.insertAdjacentHTML('beforeend', `<form class="give"><label>${safe(label || 'Input')}<input class="entry" autocapitalize="off" autocomplete="off" autocorrect="off" spellcheck="false" enterkeyhint="done"></label><button class="btn">Enter</button></form>`);
  const f = host.querySelector('form'), i = f.querySelector('input'); i.focus({ preventScroll: true }); f.onsubmit = e => { e.preventDefault(); then(i.value); };
};
function runErl(host, src, fault) {
  const given = [], seed = Date.now() % 1e9;
  const go = () => {
    const r = ask('erlrun', { src, in: given, seed }), names = [...new Set(r.trace.flatMap(t => t[1].map(s => s[0])))]; fault(r.bad?.line ?? 0);
    const open = host.querySelector('details')?.open;
    host.innerHTML = `<h2>Output</h2><div class="console">${r.out.map(l => `<div>${safe(l) || '&nbsp;'}</div>`).join('') || (r.asks == null && !r.bad ? '<span class="muted">Nothing was printed</span>' : '')}${r.bad ? `<div class="oops">Line ${r.bad.line}: ${safe(r.bad.say)}</div>` : ''}</div>`;
    if (r.asks != null) asking(host, r.asks, v => { given.push(v); go(); });
    if (r.trace.length) host.insertAdjacentHTML('beforeend', `<div class="card" style="margin-top:14px"><details${open ? ' open' : ''}><summary><span>Trace table</span><b class="muted">›</b></summary><div class="scroll"><table class="trace"><tr><th>Line</th>${names.map(n => `<th>${safe(n)}</th>`).join('')}<th>Output</th></tr>${r.trace.map(t => `<tr><td>${t[0]}</td>${names.map(n => `<td>${safe(t[1].find(s => s[0] === n)?.[1] ?? '')}</td>`).join('')}<td>${safe(t[2] ?? '')}</td></tr>`).join('')}</table></div>${r.trace.length >= 400 ? '<p class="muted">Only the first 400 rows are shown.</p>' : ''}</details></div>`);
  };
  go();
}
function runLmc(host, src, fault) {
  const given = []; let r, at = 0, playing = 0;
  const load = () => { r = ask('lmcrun', { src, in: given }); fault(r.bad?.line ?? 0); };
  const draw = () => {
    if (!r.lines.length) { host.innerHTML = r.bad ? `<div class="console"><div class="oops">Line ${r.bad.line}: ${safe(r.bad.say)}</div></div>` : '<p class="muted">There’s no program yet.</p>'; return; }
    const done = r.steps.slice(0, at), mem = [...r.memory], last = done.at(-1), end = at >= r.steps.length, pc = last ? last.next : 0;
    for (const s of done) if (s.store) mem[s.store[0]] = s.store[1];
    const out = done.filter(s => s.out != null).map(s => s.out), took = done.filter(s => s.took != null).map(s => s.took), halted = end && !r.asks && !r.bad;
    const used = Math.max(r.lines.length, ...mem.map((m, i) => m ? i + 1 : 0)), now = halted ? last?.at : pc;
    host.innerHTML = `<div class="regs"><div><small>Program counter</small><b>${pc}</b></div><div><small>Accumulator</small><b>${last?.acc ?? 0}</b></div><div><small>Input</small><b>${took.join(', ') || '–'}</b></div><div><small>Output</small><b>${out.join(', ') || '–'}</b></div></div>
    <div class="labtake"><button class="btn quiet" data-m="back" ${at ? '' : 'disabled'}>Back</button><button class="btn quiet" data-m="step" ${end ? 'disabled' : ''}>Step</button><button class="btn quiet" data-m="play" ${end && !playing ? 'disabled' : ''}>${playing ? 'Pause' : 'Play'}</button><button class="btn quiet" data-m="end" ${end ? 'disabled' : ''}>To the end</button></div>
    <p class="muted" role="status">${halted ? `Stopped at HLT after ${plural(r.steps.length, 'instruction')}.` : r.bad && end ? `<span class="oops">Line ${r.bad.line}: ${safe(r.bad.say)}</span>` : end && r.asks ? 'It’s waiting for an input.' : `Instruction ${at + 1} is next.`}</p><div data-in></div>
    <div class="mem">${Array.from({ length: Math.min(100, Math.ceil(used / 5) * 5) }, (_, i) => `<div class="${i === now ? 'on' : ''}${last?.store?.[0] === i ? ' hit' : ''}"><small>${i}${r.names[i] ? ` ${safe(r.names[i])}` : ''}</small><b>${r.lines[i] && r.lines[i].code !== 'DAT' ? safe(r.lines[i].code) + (r.lines[i].to != null ? ' ' + r.lines[i].to : '') : mem[i]}</b></div>`).join('')}</div>`;
    if (end && r.asks) asking(host.querySelector('[data-in]'), 'Input a number', v => { if (!/^\s*[-−]?\d{1,3}\s*$/.test(v)) return toast('Type a whole number from −999 to 999'); given.push(+v.replace('−', '-')); load(); at++; draw(); });
  };
  const stop = () => { clearInterval(playing); playing = 0; };
  host.onclick = e => {
    const m = e.target.closest('[data-m]')?.dataset.m; if (!m) return;
    if (m === 'play') { if (playing) stop(); else playing = setInterval(() => { if (!host.isConnected) return stop(); at++; if (at >= r.steps.length) { at = r.steps.length; stop(); } draw(); }, 600); }
    else { stop(); at = m === 'back' ? at - 1 : m === 'step' ? at + 1 : r.steps.length; }
    draw();
  };
  load(); draw();
}
function taskList(host, lang) {
  const l = ask('tasks', { lang }), n = l.filter(t => t.done).length;
  host.innerHTML = `<p class="muted" style="margin:12px 0">${n ? `${n} of ${l.length} done.` : `${l.length} to try.`} Each one is checked by running your code.</p>${['Easy', 'Medium', 'Hard'].map(k => `<h2>${k}</h2><div class="card">${l.filter(t => t.level === k).map(t => `<button class="item" data-task="${t.id}"><span class="tick">${t.done ? '✓' : ''}</span><span>${t.name}<small>${t.line}</small></span><b class="muted">›</b></button>`).join('')}</div>`).join('')}`;
}
function openTask(id) {
  const t = ask('task', { id }); if (!t) return;
  inBooks(3); partAt[t.lang] = 2; topBar(`data-guide="${t.lang}" data-part="2"`, t.name, t.lang === 'erl' ? 'OCR reference language' : 'Little Man Computer', 3);
  page.innerHTML = '<div data-host style="padding-top:12px"></div>'; coder(page.firstElementChild, t.lang, t);
}

// ---- Logic gates
const LOGICKEYS = ['A', 'B', 'C', 'D', '∧', '∨', '⊻', '¬', '(', ')'];
const logicBox = (value, label) => `<div class="lbox"><input class="entry" value="${safe(value)}" aria-label="${label}" autocapitalize="characters" autocomplete="off" autocorrect="off" spellcheck="false"><div class="ckeysrow">${LOGICKEYS.map(k => `<button data-k="${k}">${k}</button>`).join('')}<button data-k="del" aria-label="Delete">⌫</button></div></div>`;
function logicKeys(host, changed) {
  const box = host.querySelector('.lbox input'); box.oninput = changed;
  host.querySelector('.ckeysrow').onpointerdown = e => { if (e.target.closest('button')) e.preventDefault(); };
  host.querySelector('.ckeysrow').onclick = e => {
    const k = e.target.closest('button')?.dataset.k; if (!k) return;
    const at = document.activeElement === box ? [box.selectionStart, box.selectionEnd] : box.at ?? [box.value.length, box.value.length], [a, b] = at;
    if (k === 'del') box.setRangeText('', a === b ? Math.max(0, a - 1) : a, b, 'end'); else box.setRangeText(k, a, b, 'end');
    box.at = [box.selectionStart, box.selectionStart]; changed();
  };
  box.onblur = () => { box.at = [box.selectionStart, box.selectionEnd]; };
  return box;
}
const bits = b => b ? '1' : '0';
const truth = (vars, cells, now) => `<div class="scroll"><table class="truth"><tr>${vars.map(v => `<th>${v}</th>`).join('')}<th>Q</th></tr>${cells.map((c, i) => `<tr class="${i === now ? 'now' : ''}">${vars.map((_, k) => `<td>${i >> (vars.length - 1 - k) & 1}</td>`).join('')}<td>${c}</td></tr>`).join('')}</table></div>`;
let logicText = '(A ∧ B) ∨ ¬C', logicOn = [];
function gates(host) {
  const READY = [['Half adder: sum', 'A ⊻ B'], ['Half adder: carry', 'A ∧ B'], ['Full adder: sum', 'A ⊻ B ⊻ C'], ['Full adder: carry', '(A ∧ B) ∨ (C ∧ (A ⊻ B))'], ['NAND', '¬(A ∧ B)'], ['NOR', '¬(A ∨ B)']];
  host.innerHTML = `<p class="muted" style="margin:12px 0">Type any expression with up to four letters. Tap an input to switch it.</p>${logicBox(logicText, 'Expression')}<div class="labpick" style="margin-top:10px">${READY.map(r => `<button data-ready="${r[1]}">${r[0]}</button>`).join('')}</div><div data-view></div><h2>D-type flip-flop</h2><p class="muted">Change D, then pulse the clock. Q takes D’s value only when the clock rises.</p><div class="labpick"><button data-f="d"></button><button data-f="c"></button></div><div data-flip></div>`;
  const view = host.querySelector('[data-view]');
  const draw = () => {
    logicText = box.value; const r = ask('logiclook', { text: logicText, on: logicOn });
    if (r.error) { view.innerHTML = `<p class="muted" style="margin-top:12px">${r.error}.</p>`; return; }
    logicOn = r.on; const open = [...view.querySelectorAll('details')].map(d => d.open), now = r.on.reduce((a, b) => a * 2 + +b, 0);
    view.innerHTML = `<h2>Circuit</h2><div class="labpick">${r.vars.map((v, i) => `<button data-in="${i}" class="${r.on[i] ? 'on' : ''}" aria-pressed="${r.on[i]}">${v} = ${bits(r.on[i])}</button>`).join('')}<b class="q">Q = ${bits(r.q)}</b></div><div class="scroll">${r.circuit}</div>
    <div class="split"><div><h2>Truth table</h2>${truth(r.vars, r.table.map(bits), now)}</div><div>${r.map ? `<h2>Karnaugh map</h2>${r.map}` : ''}</div></div>
    <div class="card"><details${open[0] ? ' open' : ''}><summary><span>Show it simplified</span><b class="muted">›</b></summary><div class="ans"><p><b>Q = ${r.simple}</b></p>${r.groups.length > 1 ? `<p class="muted">The groups are ${r.groups.join(' and ')}.</p>` : ''}<p class="muted">${r.fewer < r.gates ? `That’s ${plural(r.fewer, 'gate')} in place of ${r.gates}.` : 'It doesn’t need fewer gates than yours.'}</p></div></details></div>`;
  };
  const box = logicKeys(host, draw);
  const F = { d: 0, c: 0, q: 0, was: [] }, f = host.querySelector('[data-flip]');
  const flip = () => {
    F.was.push([F.d, F.c, F.q]); if (F.was.length > 16) F.was.shift();
    host.querySelector('[data-f=d]').textContent = `D = ${F.d}`; host.querySelector('[data-f=c]').textContent = `Clock = ${F.c}`;
    for (const k of ['d', 'c']) { const b = host.querySelector(`[data-f=${k}]`); b.classList.toggle('on', !!F[k]); b.ariaPressed = !!F[k]; }
    const line = (i, y, c) => `<path d="M40 ${y - F.was[0][i] * 22}${F.was.map((w, n) => `V${y - w[i] * 22}H${40 + (n + 1) * 18}`).join('')}" fill="none" stroke="${c}" stroke-width="2.2"/>`;
    f.innerHTML = `<svg class="gates" viewBox="0 0 340 120" style="max-width:520px" role="img" aria-label="Timing diagram. Q is ${F.q}">${[['D', 34, 0, 'var(--s0)'], ['Clock', 72, 1, 'var(--muted)'], ['Q', 110, 2, 'var(--good)']].map(([n, y, i, c]) => `<text x="0" y="${y - 6}" fill="var(--text)">${n}</text>${line(i, y, c)}`).join('')}</svg>`;
  };
  host.onclick = e => {
    const { in: i, ready, f: k } = e.target.closest('button')?.dataset ?? {};
    if (i != null) { logicOn[+i] = !logicOn[+i]; draw(); }
    else if (ready) { box.value = ready; logicOn = []; draw(); }
    else if (k) { F[k] ^= 1; if (k === 'c' && F.c) F.q = F.d; flip(); }
  };
  draw(); flip();
}
const LQ = { kind: 'table', level: 0 };
function gateAsk(host) {
  const KINDS = [['table', 'Truth tables'], ['circuit', 'Circuits'], ['simplify', 'Simplify'], ['map', 'Karnaugh maps']];
  let Q, tries;
  const fresh = () => {
    Q = ask('logicask', LQ); tries = Q.key?.map(() => null);
    host.innerHTML = `<div class="labpick" style="margin-top:12px">${KINDS.map(k => `<button data-kind2="${k[0]}" class="${k[0] === LQ.kind ? 'on' : ''}" aria-pressed="${k[0] === LQ.kind}">${k[1]}</button>`).join('')}</div><div class="labpick" style="margin-top:8px">${['Easy', 'Medium', 'Hard'].map((k, i) => `<button data-lev="${i}" class="${i === LQ.level ? 'on' : ''}" aria-pressed="${i === LQ.level}">${k}</button>`).join('')}</div>
    <h2>${Q.say}</h2>${Q.text ? `<p class="expr">Q = ${Q.text}</p>` : ''}${Q.show ? `<div class="scroll">${Q.show}</div>` : ''}${LQ.kind === 'table' ? '<div data-tt></div>' : logicBox('', 'Your answer')}<div data-say role="status"></div><div class="labtake"><button class="btn" data-g="check">Check</button><button class="btn quiet" data-g="next">Another one</button></div>`;
    if (LQ.kind === 'table') cells(); else logicKeys(host, () => {});
  };
  const cells = bad => host.querySelector('[data-tt]').innerHTML = truth(Q.vars, tries.map((t, i) => `<button data-cell="${i}" class="${bad?.[i] ? 'bad' : ''}" aria-label="Row ${i + 1}">${t == null ? '&nbsp;' : bits(t)}</button>`));
  const tell = (good, head, text) => host.querySelector('[data-say]').innerHTML = `<div class="tb ${good ? 'key' : 'slip'}"><b>${head}</b><p>${text}</p></div>`;
  host.onclick = e => {
    const { kind2, lev, g, cell } = e.target.closest('button')?.dataset ?? {};
    if (kind2) { LQ.kind = kind2; fresh(); } else if (lev) { LQ.level = +lev; fresh(); }
    else if (cell) { tries[cell] = !tries[cell]; cells(); }
    else if (g === 'next') fresh();
    else if (g === 'check') {
      if (LQ.kind === 'table') { if (tries.includes(null)) return toast('Fill in every row first'); const bad = tries.map((t, i) => t !== Q.key[i]), n = bad.filter(Boolean).length; cells(bad); return n ? tell(false, 'Not quite', `${plural(n, 'row')} ${n === 1 ? 'is' : 'are'} wrong. Check the ones marked.`) : tell(true, 'Correct', 'Every row is right.'); }
      const box = host.querySelector('.lbox input'); if (!box.value.trim()) return toast('Write an answer first');
      const r = ask('logicmark', { kind: LQ.kind, key: Q.key, vars: Q.vars, answer: box.value }); if (r.error) return toast(r.error);
      tell(r.mark === 2, ['Not quite', 'Nearly', 'Correct'][r.mark], r.say + (r.mark < 2 ? ` <button class="linkish" data-g="show">Show an answer</button>` : '')); host.querySelector('[data-say]').best = Q.answer ?? r.best;
    }
    else if (g === 'show') { const s = host.querySelector('[data-say]'); tell(true, 'An answer', `Q = ${s.best}`); }
  };
  fresh();
}

// ---- The large data set: Pearson's file, from the owner's store or from Pearson
let dataReady = false;
async function dataFile() {
  if (dataReady) return ask('ldsabout');
  let b = await db.get('files', 'lds');
  if (!b && native) { const r = await fetch('/local/paper/lds').catch(() => null); if (r?.ok) b = await r.arrayBuffer(); }
  if (!b && get('storekey')) { b = await (await cloud('lds.xls', 'raw')).arrayBuffer(); }
  if (!b) return null;
  const u = new Uint8Array(b); let s = ''; for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000));
  const r = ask('ldsload', { file: btoa(s) }); if (r.error) { await db.del('files', 'lds'); throw Error(r.error); }
  dataReady = true; if (!native) await db.put('files', 'lds', u).catch(() => {}); return r;
}
async function withData(host, then) {
  host.innerHTML = '<p class="muted" style="margin-top:14px">Getting the data…</p>'; let a, why;
  try { a = await dataFile(); } catch (e) { why = e instanceof TypeError ? 'You’re offline, and the data isn’t on this device yet.' : e.message + '.'; }
  if (!host.isConnected) return;
  if (a?.ready) return then(a);
  host.innerHTML = `<div class="card" style="margin-top:14px"><p>${why ?? (native ? 'Pearson’s website didn’t send the data. Check you’re online, then try again.' : 'The data is Pearson’s, so it’s kept with your papers. Open Papers, connect with your key, and it appears here by itself.')}</p>${why || native ? '<button class="btn quiet" data-again>Try again</button>' : '<button class="btn quiet" data-tab="papers">Open Papers</button>'}</div>`;
  const b = host.querySelector('[data-again]'); if (b) b.onclick = () => withData(host, then);
}
const DL = { kind: 'one', set: 0, other: 2, v: 0, w: 2, month: 0, how: 'simple', n: 10, seed: 1 };
function dataLook(host) {
  withData(host, a => {
    const KINDS = [['one', 'One variable'], ['both', 'Compare two sets'], ['two', 'Correlation'], ['sample', 'Take a sample'], ['days', 'Every day']];
    const pick = (k, label, list) => `<label class="pick">${label}<select class="entry" data-d="${k}">${list.map(([v, n]) => `<option value="${v}"${String(DL[k]) === String(v) ? ' selected' : ''}>${n}</option>`).join('')}</select></label>`;
    const facts = f => `<dl class="labout">${f.map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join('')}</dl>`;
    const chart = (svg, h, x, y) => `<p class="labaxis">${y ?? ''}</p><svg class="labpic" viewBox="0 0 360 ${h}" role="img" aria-label="${y ? y + ' against ' : ''}${x}">${svg}</svg><p class="labaxis x">${x}</p>`;
    const draw = () => {
      const sets = a.sets.map((s, i) => [i, `${s.place} ${s.year}`]), vars = a.vars.map((v, i) => [i, v.name]).filter(([i]) => a.sets[DL.set].uk && (DL.kind !== 'both' || a.sets[DL.other].uk) || a.vars[i].abroad);
      for (const k of ['v', 'w']) if (!vars.some(v => v[0] === DL[k])) DL[k] = vars[k === 'v' ? 0 : 1][0];
      const r = ask('ldslook', DL), k = DL.kind;
      host.innerHTML = `<div class="labpick" style="margin-top:12px">${KINDS.map(([v, n]) => `<button data-look="${v}" class="${v === k ? 'on' : ''}" aria-pressed="${v === k}">${n}</button>`).join('')}</div>
      <div class="picks">${pick('set', k === 'both' ? 'First set' : 'Station and year', sets)}${k === 'both' ? pick('other', 'Second set', sets) : ''}${pick('v', k === 'two' ? 'Across' : 'Variable', vars)}${k === 'two' ? pick('w', 'Up', vars) : ''}${pick('month', 'Months', [[0, 'May to October'], ...['May', 'June', 'July', 'August', 'September', 'October'].map((m, i) => [i + 5, m])])}${k === 'sample' ? pick('how', 'Method', [['simple', 'Simple random'], ['systematic', 'Systematic'], ['stratified', 'Stratified by month'], ['opportunity', 'Opportunity']]) + pick('n', 'Sample size', [5, 10, 20, 30].map(n => [n, n])) : ''}</div>
      ${r.error ? `<p class="muted">${r.error}</p>` : `<h2>${r.title}</h2>${r.svg ? chart(r.svg, r.h, r.x, r.y) : ''}${r.box ? chart(r.box, r.boxh, r.x) : ''}
      ${r.pair ? `<div class="split">${r.pair.map(p => `<div><h3>${p.name}</h3>${facts(p.facts)}</div>`).join('')}</div>` : ''}${r.facts ? facts(r.facts) : ''}${r.say ? `<p class="${k === 'one' || k === 'days' ? 'muted' : ''}">${r.say}</p>` : ''}
      ${k === 'sample' ? '<button class="btn quiet" data-newone>Take another sample</button>' : ''}${r.days ? `<div class="days">${r.days.map(d => `<div><small>${d[0]}</small><b>${d[1]}</b></div>`).join('')}</div>` : ''}${k === 'one' ? '<p class="muted">Quartiles are found from the list of values, and outliers are more than 1.5 × IQR beyond them.</p>' : ''}`}
      <p class="muted small">Weather data: Met Office, © Crown Copyright, supplied by Pearson.</p>`;
    };
    host.onchange = e => { const k = e.target.dataset.d; if (!k) return; DL[k] = k === 'how' ? e.target.value : +e.target.value; const y = page.scrollTop; draw(); page.scrollTop = y; host.querySelector(`[data-d=${k}]`)?.focus({ preventScroll: true }); };
    host.onclick = e => { const b = e.target.closest('button'); if (b?.dataset.look) { DL.kind = b.dataset.look; draw(); } else if (b?.hasAttribute('data-newone')) { DL.seed = Date.now() % 1e9; const y = page.scrollTop; draw(); page.scrollTop = y; } };
    draw();
  });
}
function dataAsk(host) {
  withData(host, () => {
    let Q, n = 0, right = 0, done;
    const fresh = () => {
      Q = ask('ldsask'); done = false;
      host.innerHTML = `${n ? `<p class="muted" style="margin-top:12px">${right} right out of ${n}.</p>` : '<p class="muted" style="margin-top:12px">These use the real data. The calculator is at the top.</p>'}<div class="said" style="margin-top:8px">${Q.say}</div><form class="give"><label>Answer${Q.unit ? ` (${Q.unit})` : ''}<input class="entry" inputmode="text" autocomplete="off" autocorrect="off" enterkeyhint="done"></label><button class="btn">Check</button></form><div data-say role="status"></div><button class="btn quiet" data-next style="margin-top:10px">Another one</button>`;
      host.querySelector('form').onsubmit = e => {
        e.preventDefault(); const t = host.querySelector('input').value.replace('−', '-').replace(',', '.').trim(), f = t.match(/^(-?[\d.]+)\s*\/\s*([\d.]+)$/), x = f ? f[1] / f[2] : t === '' ? NaN : Number(t);
        if (!Number.isFinite(x)) return toast('Type a number');
        const ok = Math.abs(x - Q.key) <= Q.tol; if (!done) { n++; right += ok; done = true; }
        host.querySelector('[data-say]').innerHTML = `<div class="tb ${ok ? 'key' : 'slip'}"><b>${ok ? 'Correct' : 'Not quite'}</b>${Q.why}</div>`;
      };
      host.querySelector('[data-next]').onclick = fresh;
    };
    host.onclick = null; host.onchange = null; fresh();
  });
}

// ways to revise a topic: its chapter, its cards and its questions
const topicLinks = t => `<div class="links">${chapters().some(c => c.id === t.id) ? `<button class="btn quiet" data-chapter="${t.id}">Read the chapter</button>` : ''}${t.cards ? `<button class="btn quiet" data-deck="${t.id}">Cards</button>` : ''}${t.questions ? `<button class="btn quiet" data-topic="${t.id}">Questions</button>` : ''}</div>`;

// ---- Papers
let psub = get('psub') ?? 0, clock;
const stopClock = () => { clearInterval(clock); clock = null; };
async function papers() {
  // the heading straight away, as looking for saved papers can take a moment
  cover(psub); top_.innerHTML = '<h1>Papers</h1>' + tools(psub) + subs('psub', psub); if (!page.querySelector('[data-paper]')) page.innerHTML = '';
  const list = ask('papers', { subject: psub }), have = new Set(await haveFiles()), kept = new Set(await savedPapers()), done = get('papersdone') ?? {};
  if (tab !== 'papers' || q) return;
  const scores = ask('scores', { subject: psub });
  const missing = list.some(b => b.papers.some(p => !p.fetched && !have.has(p.id + '-q')));
  const setup = !native && !get('storekey');
  const addBox = `<h2>${setup ? "Or add files yourself" : "Add more papers"}</h2><div class="card"><p class="muted">Choose PDFs or a zip. They’re recognised by name, so don’t rename them.</p><label class="btn quiet"><span data-saying>Choose files</span><input type="file" accept=".zip,application/zip,application/pdf,.pdf" multiple data-many hidden></label></div>`;
  page.innerHTML = `${setup ? connect() : `<div class="card"><button class="item" data-act="mock"><span></span><span>Mock exam<small>A whole paper in one go, timed like the real thing</small></span><b class="muted">›</b></button></div>`}
  ${scores.grade ? `<div class="card est"><span class="big">Working at about ${an(scores.grade)}</span><p class="muted">${scores.papers > 1 ? `From your last ${scores.papers} ${SUBJECTS[psub]} papers.` : 'From one paper so far, so treat it as a rough guide.'}${scores.change ? ` ${scores.change}.` : ''}</p></div>` : ''}
  ${list.map(b => `<h2>${b.name} <small>${b.marks} marks, ${b.minutes} min</small></h2><div class="card">${b.papers.map(p => `<button class="item" data-paper="${p.id}"><span></span><span>${p.when}<small>${done[p.id] === 'open' ? 'Started' : done[p.id] ? done[p.id] : kept.has(p.id + '-q') ? 'Saved' : have.has(p.id + '-q') || (native && p.fetched) ? 'Ready' : 'Not added yet'}</small></span><b class="muted">›</b></button>`).join('')}</div>`).join('')}
  ${(native && !missing) || get("storekey") ? "" : addBox}
  ${scores.list.length ? `<h2>Your scores</h2><div class="card">${scores.list.map(s => { const x = `${dot(s.subject)}<span>${s.name}<small>${s.series}${s.mock ? ', mock' : ''}. Marked on ${s.day}</small></span><b>${s.marks}/${s.outOf}${s.grade ? ` <span class="gr">${s.grade}</span>` : ''}</b>`; return s.id ? `<button class="item" data-result="${s.id}">${x}</button>` : `<div class="item">${x}</div>`; }).join('')}</div>` : ''}`;
}
const an = g => /^[AE]/.test(g) ? `an ${g}` : `a ${g}`;
// what a marked paper is worth and where its marks went
function resultCards(id) {
  const s = ask('result', { id }); if (s.error) return '';
  const g = s.grade, p = ask('paper', { id });
  return `<div class="card"><span class="big">${s.marks} of ${s.outOf} marks</span><p class="muted">${Math.round(s.marks / s.outOf * 100)}%${g ? `, about ${an(g.grade)}.${g.next ? ` ${plural(g.next.marks, 'more mark')} would make it ${an(g.next.grade)}.` : ''}` : ''}</p>
  ${g ? `<p class="muted" style="font-size:calc(15px*var(--z,1))">This is a guide. Grades are only set for the whole A-Level, so it’s what you’d get if every paper went like this one. ${g.own ? `It uses the ${g.from} boundaries.` : `It uses the ${g.from} boundaries, as we don’t have ${p.when}’s.`}${s.subject === 3 ? ' Your project counts for a fifth of the real grade.' : ''}</p>` : ''}</div>
  ${s.topics.length ? `<h2>Where the marks went</h2><div class="card">${s.topics.map(t => `<details><summary><span>${t.name}<small class="why">${t.got} of ${plural(t.of, 'mark')}</small></span><b class="muted">›</b></summary>${topicLinks({ ...t, cards: true, questions: ask('topics')[s.subject].topics.find(x => x.id === t.id)?.questions })}</details>`).join('')}</div>` : ''}`;
}
function resultScreen(id) {
  const p = ask('paper', { id }); cover(p.subject); tabs.hidden = false; page.scrollTop = 0;
  top_.innerHTML = `<button class="icon" data-tab="papers" aria-label="Back">‹</button><div class="mid"><b>${p.name}</b><small>${p.when}</small></div>`;
  page.innerHTML = `${resultCards(id)}${redoSpot(id)}<button class="btn" data-paper="${id}">Open this paper</button>`; fillRedo();
}
// a mock runs on real time: nothing stops the clock, and it ends by itself
async function mock() {
  const have = new Set(await haveFiles()), started = new Set(await db.keys('papers')), all = ask('papers', { subject: psub }).flatMap(b => b.papers.map(p => p.id));
  const can = all.filter(id => { const p = ask('paper', { id }); return p.parts.length && (have.has(id + '-q') || fetchable(p.q)); }), fresh = can.filter(id => !started.has(id));
  const { id } = ask('mock', { subject: psub, have: fresh.length ? fresh : can });
  if (!id) return toast('There are no papers here to sit yet');
  mockIntro(id);
}
async function mockIntro(id) {
  const p = ask('paper', { id }), old = await db.get('papers', id);
  tabs.hidden = true; page.scrollTop = 0; cover(p.subject);
  top_.innerHTML = `<button class="icon" data-tab="papers" aria-label="Back">‹</button><div class="mid"><b>Mock exam</b><small>${SUBJECTS[p.subject]}</small></div>`;
  page.innerHTML = `<div class="card"><span class="big">${p.name}, ${p.when}</span><p class="muted">${p.marks} marks in ${p.minutes} minutes</p></div>
  <div class="card"><div class="step">The clock starts straight away and keeps going, even if you close the app.</div><div class="step">When time runs out, your answers are locked and you go on to marking.</div><div class="step">${p.calculator ? `You can use the calculator and the ${bookName(p.subject).toLowerCase()}.` : 'No calculator is allowed in this paper.'}</div><div class="step">The mark scheme stays shut until you’ve finished.</div></div>
  ${old ? '<p class="muted">You’ve already started this paper. Your earlier answers will be deleted, but any score you were given stays.</p>' : ''}<button class="btn" data-mock="${id}">Start the clock</button>`;
}
async function openPaper(id) {
  const now = ++turn, p = ask('paper', { id }), have = new Set(await haveFiles()), kept = (await savedPapers()).filter(k => k === id + '-q' || k === id + '-m');
  const rec = await db.get('papers', id);
  if (now !== turn) return;
  tabs.hidden = true; page.scrollTop = 0; q = null; cover(p.subject);
  top_.innerHTML = `<button class="icon" data-tab="papers" aria-label="Back">‹</button><div class="mid"><b>${p.name}</b><small>${p.when}</small></div>`;
  const hasQ = have.has(id + '-q') || fetchable(p.q), hasM = have.has(id + '-m') || fetchable(p.m);
  page.innerHTML = `<div class="card"><span class="big">${p.marks} marks, ${p.minutes} minutes</span><p class="muted">${p.calculator ? `You can use a calculator and the ${bookName(p.subject).toLowerCase()}.` : 'No calculator is allowed in this paper, so there isn’t one here.'}</p></div>
  ${hasQ ? `<button class="btn" data-start="${id}">${!rec ? 'Start' : rec.finished ? 'See your answers and marks' : rec.marking ? 'Carry on marking' : 'Carry on'}</button>${rec ? `<button class="btn quiet" data-restart="${id}" style="margin-top:10px">Start again</button>` : ''}${rec?.mock && !rec.marking ? '' : `<button class="btn quiet" data-mockof="${id}" style="margin-top:10px">Sit it as a mock exam</button>`}${rec?.finished && !ask('result', { id }).error ? `<button class="btn quiet" data-result="${id}" style="margin-top:10px">See your result</button>` : ''}${redoSpot(id)}` : ''}
  ${hasQ ? '' : `<h2>Question paper</h2>${getFile(id + '-q', p.q, p.board, p.fetches && p.q)}`}
  ${hasM ? '' : `<h2>Mark scheme</h2>${p.m || !p.fetches ? getFile(id + '-m', p.m, p.board, p.fetches && p.m) : '<p class="muted">Pearson’s list doesn’t have one for this paper.</p>'}`}
  ${kept.length ? `<h2>Saved on this device</h2><div class="card"><p class="muted">${kept.length === 2 ? 'The question paper and mark scheme are' : kept[0].endsWith('q') ? 'The question paper is' : 'The mark scheme is'} saved here.</p><button class="btn quiet" data-unsave="${id}">Delete from this device</button></div>` : ''}`;
  page.again = () => openPaper(id); fillRedo();
}
let P = null;
// Questions that lost marks can be tried again. That's kept beside the paper as its own record, so the first score stays
const paperOf = id => id.replace('.again', '');
async function lostIn(id) {
  const main = await db.get('papers', id), p = ask('paper', { id }); if (!main?.finished || !p.parts.length) return null;
  const old = await db.get('papers', id + '.again'), re = old?.from === main.began ? old : null; if (re && !re.finished) return { on: true };
  const lost = r => p.parts.filter(x => (!r.only || r.only.includes(x.label)) && (r.got[x.label] ?? 0) < x.marks).map(x => x.label);
  const still = re ? lost(re) : [], only = still.length ? still : lost(main);
  return { only, still: still.length > 0, won: !!re && !still.length, from: main.began, was: only.reduce((a, l) => a + (main.got[l] ?? 0), 0) };
}
const redoSpot = id => `<div data-redohere="${id}"></div>`;
async function fillRedo() {
  const h = page.querySelector('[data-redohere]'); if (!h) return; const id = h.dataset.redohere, l = await lostIn(id); if (!h.isConnected || !l || !l.on && !l.only.length) return;
  h.innerHTML = `<button class="btn quiet" data-redo="${id}" style="margin:10px 0">${l.on ? 'Carry on trying the ones you lost marks on' : l.won ? 'Go over the ones you lost marks on once more' : l.only.length === 1 ? `Try the question you ${l.still ? 'still ' : ''}lost marks on` : `Try the ${l.only.length} questions you ${l.still ? 'still ' : ''}lost marks on`}</button>`;
}
async function redo(id) { const l = await lostIn(id); if (l) startPaper(id + '.again', !l.on, false, l.on ? null : l); }
async function startPaper(id, fresh, asMock, again) {
  const now = ++turn, p = ask('paper', { id: paperOf(id) }); let r = fresh ? null : await db.get('papers', id);
  const only = again?.only ?? r?.only;
  if (only) { p.parts = p.parts.filter(x => only.includes(x.label)); const m = p.parts.reduce((a, x) => a + x.marks, 0); p.minutes = Math.ceil(p.minutes * m / p.marks); p.marks = m; }
  if (fresh) for (const k of await db.keys('working')) if (String(k).startsWith(`p:${id}:`)) await db.del('working', k);
  if (!p.parts.length) p.parts = Array.from({ length: r?.count ?? 10 }, (_, i) => ({ label: String(i + 1), marks: null, page: 2 }));
  r ??= { began: Date.now(), saved: Date.now(), ...(asMock ? { mock: true, ends: Date.now() + p.minutes * 60000 } : {}), left: p.minutes * 60, at: 0, text: {}, choice: {}, got: {}, inks: {}, pages: {}, mpage: 1, ...(again ? { only, from: again.from, was: again.was } : {}) };
  if (r.finished) r.marking = true;
  const real = r.mock && !r.marking; if (real) r.left = Math.round((r.ends - Date.now()) / 1000);
  const hasM = fetchable(p.m) || (await haveFiles()).includes(p.id + '-m');
  if (now !== turn) return;
  P = { id, p, r, side: r.marking ? 'm' : 'q', hasM }; P.sig = paperSig(r);
  if (!r.finished && !only) put('papersdone', { ...get('papersdone'), [id]: 'open' });
  stopClock(); if (real && r.left <= 0) return startMarking('Time ran out, so it’s time to mark it');
  gotoPart(r.at);
  if (!r.marking) clock = setInterval(() => { if (r.mock) { r.left = Math.round((r.ends - Date.now()) / 1000); if (r.left <= 0) { keep(); return startMarking('Time’s up. Your answers are locked, so now mark them'); } } else { if (document.hidden) return; r.left--; } const t = $('#clock'); if (t) { t.textContent = time(r.left); t.classList.toggle('late', r.left < 300); } if (r.left === 300) toast('5 minutes left'); if (r.left === 0) toast('Time’s up. You can carry on, but the clock will show how far over you are'); if (r.left % 15 === 0) keepPaper(); }, 1000);
}
function startMarking(say) {
  stopClock(); clearTimeout(timer); P.r.marking = true; P.side = 'm'; if (P.r.mock) P.r.left = Math.max(0, P.r.left);
  for (const x of P.p.parts) if (x.answer) giveMark(x, x.label, picked(x, P.r) ? x.marks : 0);
  closeOver(); focus = null; gotoPart(0); if (say) toast(say); syncSoon();
}
// one question was marked right for either of two letters
const picked = (x, r) => !!r.choice[x.label] && x.answer.includes(r.choice[x.label]);
// when an answer or mark last changed, which decides whose copy is newer when syncing
const paperSig = r => JSON.stringify([r.wrote, r.text, r.choice, r.got, r.maths, r.how, r.part, r.flags, r.marking, r.finished, Math.floor(r.left / 60)]);
// ---- the answer boxes: one for each part, for words or for maths
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const groups = x => x.boxes?.length ? x.boxes : [[[''], x.marks]];
const answerId = b => 'wa' + b;
const partDone = (r, k) => !!(r.text[k] || r.maths?.[k] || r.draw?.[k]?.ink.length);
const answered = (r, x) => r.choice[x.label] || r.text[x.label] || groups(x).some(g => g[0].some(b => partDone(r, x.label + b))) || r.on?.[x.label] > 0;
// how an answer is being given: on the question, drawn, in words or as maths. It starts as whatever suits the question
const WAYS = { on: 'On the question', words: 'Words', maths: 'Maths', draw: 'Draw' };
const drawn = (r, k) => r.draw?.[k]?.ink.length > 0;
const way = (part, r, b, i) => { const k = part.label + b; return r.how?.[k] ?? (r.text[k] ? 'words' : r.maths?.[k] ? 'maths' : drawn(r, k) ? 'draw' : { q: 'on', d: 'draw', w: 'words', m: 'maths' }[part.ways?.[i]] ?? (P.p.subject > 1 ? 'words' : 'maths')); };
function answerBoxes(part, r, m) {
  return groups(part).map(([bs, marks], n) => `<div class="part">${bs.map((b, i) => {
    const k = part.label + b, how = way(part, r, b, n), made = q.answers[answerId(b)], fits = part.ways?.[n] === 'q' || how === 'on';
    const has = { words: !!r.text[k], maths: !!(made && r.maths?.[k]), draw: drawn(r, k) }, none = m && !has.words && !has.maths && !has.draw && !(r.on?.[part.label] > 0);
    const show = v => m ? has[v] : how === v;
    return `<div class="field"><div class="head"><b>${part.label}${b}${marks && i === bs.length - 1 && b ? `<small>${plural(marks, 'mark')}${bs.length > 1 ? ' together' : ''}</small>` : ''}</b></div>${m ? '' : `<div class="seg ways">${Object.entries(WAYS).filter(w => w[0] !== 'on' || fits).map(([v, name]) => `<button data-how="${v}" data-k="${k}" class="${how === v ? 'on' : ''}">${name}</button>`).join('')}</div>`}
    ${none ? '<p class="muted">Nothing written</p>' : ''}
    ${!m && how === 'on' ? `<p class="muted">${part.book ? 'This one is answered in the answer book. You can type in it, tick or draw.' : 'Tap a gap in the question to type there. You can also tick boxes and draw.'}</p><button class="btn quiet" data-act="writeon">${part.book ? 'Open the answer book' : 'Go to the question'}</button>` : ''}
    ${m && r.on?.[part.label] > 0 && n === 0 && i === 0 ? `<p class="muted">You wrote on ${part.book ? 'the question or its answer book' : 'the question'}.</p>${P.side === 'q' ? '' : '<button class="btn quiet" data-side="q">See what you wrote</button>'}` : ''}
    ${show('maths') ? `<button class="entry ${focus === answerId(b) ? 'on' : ''}" data-entry="${answerId(b)}" ${m ? 'disabled' : ''}>${made && (r.maths?.[k] || focus === answerId(b)) ? made : `<span class="ph">${m ? 'Nothing written' : 'Tap to answer'}</span>`}</button>` : ''}
    ${show('words') ? `<textarea class="entry" rows="3" data-written="${k}" ${m ? 'readonly' : ''} aria-label="Answer to ${k}" placeholder="Type your answer">${esc(r.text[k] ?? '')}</textarea>${m ? '' : `<div class="syms">${WSYMS.map(s => `<button data-wsym="${s}" tabindex="-1">${s}</button>`).join('')}</div>`}` : ''}
    ${show('draw') ? `<div class="work"><canvas class="ink ${m ? 'fixed' : ''}" data-draw="${k}"></canvas>${m ? '' : `<div class="tools"><button data-pen="pen">Pen</button><button data-pen="rub">Rubber</button><button data-dact="undo" data-k="${k}">Undo</button><button data-dact="wipe" data-k="${k}">Clear</button><button data-dact="taller" data-k="${k}">More space</button></div>`}</div>` : ''}</div>`;
  }).join('')}${m ? markRow(part, bs, marks, r) : ''}</div>`).join('');
}
// the canvases need a size before they can be drawn on
const pics = new Map();
function drawBoxes() {
  pics.clear();
  page.querySelectorAll('canvas[data-draw]').forEach(c => { const k = c.dataset.draw, d = (P.r.draw ??= {})[k] ??= { ink: [], ih: 300 }; c.style.height = d.ih + 'px'; pics.set(k, sketch(c, d, () => { P.r.wrote = Date.now(); keepPaper(); syncSoon(); })); });
}
function drawAct(k, what) {
  const d = P.r.draw[k]; if (what === 'wipe' && d.ink.length && !confirm('Clear this drawing?')) return;
  if (what === 'undo') d.ink.pop(); else if (what === 'wipe') d.ink = []; else d.ih += 200;
  P.r.wrote = Date.now(); keepPaper(); if (what === 'taller') drawBoxes(); else pics.get(k)?.();
}
const markRow = (part, bs, marks, r) => { const g = part.label + bs.join('+'), got = r.part?.[g] ?? (part.boxes?.length ? null : r.got[part.label]); return `<p class="muted">Marks for ${bs.map(b => part.label + b).join(' and ')}</p>${marks ? `<div class="marks">${Array.from({ length: marks + 1 }, (_, i) => `<button data-got="${i}" data-g="${g}" class="${got === i ? 'on' : ''}">${i}</button>`).join('')}</div>` : `<input class="entry" type="number" inputmode="numeric" min="0" max="${P.p.marks}" data-gotn value="${got ?? ''}" placeholder="Marks">`}${marks && !r.only ? `<div data-whyfor="${g}">${paperWhy(part, g, marks, got)}</div>` : ''}`; };
const whyKey = g => `p:${P.p.id}:${P.r.began}:${g}`;
const paperWhy = (part, g, marks, got) => got == null || got >= marks ? '' : whyBox(whyKey(g), marks - got, { paper: P.p.id, label: part.label });
// a question has its mark once all of its parts have
function giveMark(part, g, n) {
  const r = P.r, all = groups(part).map(x => part.label + x[0].join('+')); r.part ??= {}; r.part[g] = n;
  const m = groups(part).find(x => part.label + x[0].join('+') === g)?.[1];
  if (m && !r.only) { ask('why', { key: whyKey(g), lost: m - n }); const h = page.querySelector(`[data-whyfor="${g}"]`); if (h) h.innerHTML = paperWhy(part, g, m, n); save(); }
  if (all.every(x => r.part[x] != null)) r.got[part.label] = all.reduce((a, x) => a + r.part[x], 0); else delete r.got[part.label];
  keepPaper();
}
const time = s => `${s < 0 ? '+' : ''}${Math.floor(Math.abs(s) / 60)}:${String(Math.abs(s) % 60).padStart(2, '0')}`;
const keepPaper = () => { if (!P) return; const s = paperSig(P.r); if (s !== P.sig) { P.sig = s; P.r.saved = Date.now(); } return db.put('papers', P.id, P.r); };
function gotoPart(i) {
  const { p, r } = P; clearTimeout(timer); if (q) keep(); r.at = Math.max(0, Math.min(p.parts.length - 1, i));
  const part = p.parts[r.at];
  if (r.marking && part.scheme) r.mpage = part.scheme;
  begin({ paper: true, id: `p:${P.id}:${part.label}`, fields: [], subject: p.subject, calculator: p.calculator, secs: 0 }); keepPaper();
}
function paperScreen() {
  const { p, r } = P, part = p.parts[r.at], last = r.at === p.parts.length - 1, m = r.marking;
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop for now">✕</button><button class="mid" data-act="plist"><b>Question ${part.label} ▾</b><small>${part.marks ? plural(part.marks, 'mark') + (m ? '' : ', ') : ''}${m ? '' : `<span id="clock" class="${r.left < 300 ? 'late' : ''}">${time(r.left)}</span>`}</small></button>${m ? '' : `<button class="icon flag ${r.flags?.[part.label] ? 'on' : ''}" data-act="flag" aria-label="Flag to come back to" aria-pressed="${!!r.flags?.[part.label]}"><svg viewBox="0 0 24 24"><path d="M6 21V4h11l-2.5 4L17 12H6"/></svg></button>`}${aids(q)}`;
  const text = r.text[part.label] ?? '', pick = r.choice[part.label];
  page.innerHTML = `${m ? `<div class="seg wide"><button data-side="q" class="${P.side === 'q' ? 'on' : ''}">Question</button><button data-side="m" class="${P.side === 'm' ? 'on' : ''}">Mark scheme</button></div>` : ''}
  <div class="split"><div><div id="view" class="vhost"></div></div><div>
  ${part.choice ? `<div class="abcd">${['A', 'B', 'C', 'D'].map(c => `<button data-abcd="${c}" class="${pick === c ? 'on' : ''}" ${m ? 'disabled' : ''}>${c}</button>`).join('')}</div>` : ''}
  ${m && !work.lines.length && !work.ink.length ? '' : `<div class="work">${workHead()}<div id="workbody" ${work.open ? '' : 'hidden'}></div></div>`}
  ${part.choice ? (m ? (part.answer ? `<div class="verdict ${picked(part, r) ? 'right' : 'wrong'}"><b>${picked(part, r) ? 'Right' : pick ? 'Not right' : 'Not answered'}</b> ${picked(part, r) ? '' : `The answer is ${[...part.answer].join(' or ')}. `}This was marked for you.</div>` : '') + markRow(part, [''], part.marks, r) : '') : answerBoxes(part, r, m)}
  <div class="two" style="margin-top:16px"><button class="btn quiet" data-part="${r.at - 1}" ${r.at ? '' : 'disabled'}>Previous</button>${last ? `<button class="btn" data-act="${m ? 'pdone' : 'pmark'}">${m ? 'Finish marking' : 'Finish paper'}</button>` : `<button class="btn" data-part="${r.at + 1}">Next</button>`}</div></div></div>`;
  const v = $('#view');
  if (m && P.side === 'm') P.hasM ? viewer(v, p.id + '-m', r.mpage, { onpage: n => { r.mpage = n; keepPaper(); } }) : v.innerHTML = '<div class="card">You haven’t added the mark scheme for this paper. You can still enter your marks.</div>';
  else questionOnly(v, p, part, r);
  workBody(); drawBoxes(); keys();
}
function paperList() {
  const { p, r } = P; over.hidden = false; over.className = 'book';
  const did = x => r.marking ? r.got[x.label] != null : answered(r, x) || r.seen?.[x.label];
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close">✕</button><b>${r.only ? 'Trying again' : 'Questions'}</b></div><div class="obody pad16"><div class="marks">${p.parts.map((x, i) => `<button data-part="${i}" class="${i === r.at ? 'on' : did(x) ? 'did' : ''} ${!r.marking && r.flags?.[x.label] ? 'flagged' : ''}"${!r.marking && r.flags?.[x.label] ? ` aria-label="${x.label}, flagged"` : ''}>${x.label}</button>`).join('')}</div>${!r.marking && p.parts.some(x => r.flags?.[x.label]) ? '<p class="muted" style="margin-top:12px">The ones with a corner turned down are flagged.</p>' : ''}${ask('paper', { id: p.id }).parts.length ? '' : '<button class="btn quiet" data-act="padd" style="margin-top:14px">Add a question</button>'}
  <button class="btn quiet" data-act="${r.marking ? 'pdone' : 'pmark'}" style="margin-top:14px">${r.marking ? 'Finish marking' : 'Finish paper'}</button></div>`;
}
// before a paper is finished: what's flagged, and what has nothing written for it
async function checkPaper() {
  keep(); const { id, p, r } = P, blank = [], gaps = [], flagged = p.parts.filter(x => r.flags?.[x.label]);
  for (const x of p.parts) {
    const some = answered(r, x), empty = r.on?.[x.label] > 0 ? [] : groups(x).filter(g => !g[0].some(b => partDone(r, x.label + b)));
    if (some && (x.choice || !empty.length)) continue;
    const w = await db.get('working', `p:${id}:${x.label}`); if (w?.ink?.length || (w?.order ?? []).some(i => /^w\d/.test(i) && w.lines?.[i]?.row?.length)) continue;
    if (!some) blank.push(x); else for (const g of empty) gaps.push([p.parts.indexOf(x), x.label + g[0].join(' and ')]);
  }
  if (P?.r !== r || r.marking) return;
  const list = (name, l) => l.length ? `<h2>${name}</h2><div class="marks">${l.map(x => `<button data-part="${p.parts.indexOf(x)}">${x.label}</button>`).join('')}</div>` : '';
  over.hidden = false; over.className = 'book';
  over.innerHTML = `<div class="ohead"><button class="icon" data-act="shut" aria-label="Close">✕</button><b>Finish the paper?</b></div><div class="obody pad16">${list('Flagged', flagged)}${list('Nothing written', blank)}${gaps.length ? `<h2>Parts with nothing written</h2><div class="marks">${gaps.map(g => `<button data-part="${g[0]}">${g[1]}</button>`).join('')}</div>` : ''}<p class="muted" style="margin-top:14px">${flagged.length || blank.length || gaps.length ? 'Tap a question to go back to it.' : 'Every part has something written, and nothing is flagged.'} Once you finish, your answers are locked and you go on to marking.</p>
  <button class="btn" data-act="pfinish" style="margin-top:14px">Finish and start marking</button><button class="btn quiet" data-act="shut" style="margin-top:10px">Keep going</button></div>`;
}
function finishPaper() {
  const { p, r } = P, left = p.parts.filter(x => r.got[x.label] == null);
  if (p.parts[0].marks && left.length) {
    const names = left.flatMap(x => groups(x).map(g => x.label + g[0].join('+')).filter(k => r.part?.[k] == null));
    return toast(`Still to mark: ${names.slice(0, 6).join(', ')}${names.length > 6 ? '…' : ''}`);
  }
  const got = Object.values(r.got).reduce((a, b) => a + b, 0), lost = p.parts.filter(x => x.marks && r.got[x.label] < x.marks).map(x => `Q${x.label} (−${x.marks - r.got[x.label]})`);
  if (got > p.marks) return toast(`That’s more than ${p.marks} marks. Check what you’ve entered`);
  if (!r.only) ask('score', { id: p.id, again: !!r.finished, mock: !!r.mock, marks: got, outOf: p.marks, parts: p.parts.every(x => x.marks) ? p.parts.map(x => [x.label, Math.min(x.marks, r.got[x.label]), x.marks]) : [], lost: lost.length ? 'Lost marks on ' + lost.slice(0, 8).join(', ') : '' }); save();
  r.finished = true; keepPaper().then(fillRedo); if (!r.only) put('papersdone', { ...get('papersdone'), [p.id]: `${got} of ${p.marks}` });
  q = null; focus = null; P = null; closeOver(); pad.hidden = true; tabs.hidden = false;
  const mc = p.parts.filter(x => x.answer), mcr = mc.filter(x => picked(x, r)).length;
  if (r.only) {
    cover(p.subject); top_.innerHTML = '<h1>Second try finished</h1>'; page.scrollTop = 0;
    page.innerHTML = `<div class="card"><span class="big">${got} of ${p.marks} marks</span><p class="muted">You got ${r.was} on ${p.parts.length === 1 ? 'this question' : 'these questions'} the first time. Your score for the whole paper stays as it was.${lost.length ? '' : ' There’s nothing left to win back here.'}</p></div>${lost.length ? `<h2>Still losing marks</h2><div class="card"><div class="step">${lost.join(', ')}</div></div>` : ''}${redoSpot(p.id)}<button class="btn" data-tab="papers">Back to Papers</button>`;
    return;
  }
  cover(p.subject); top_.innerHTML = `<h1>${r.mock ? 'Mock finished' : 'Paper finished'}</h1>`; page.scrollTop = 0;
  page.innerHTML = `${resultCards(p.id)}${mc.length ? `<p class="muted">Multiple choice: ${mcr} of ${mc.length}, marked for you.</p>` : ''}${lost.length ? `<h2>Questions that lost marks</h2><div class="card"><div class="step">${lost.join(', ')}</div></div>` : ''}${redoSpot(p.id)}${ask('whys', { subject: p.subject }).total ? `<button class="btn quiet" data-act="whys" data-sub="${p.subject}" style="margin-bottom:10px">See why you lose marks</button>` : ''}${planBack()}<button class="btn ${onPlan ? 'quiet' : ''}" data-tab="papers">Back to Papers</button>`;
}

// ---- syncing: progress and started papers, through a private repository of the owner's
const VAULT = STORE.replace('revision-papers', 'revision-progress'), VAULTPAGE = VAULT.replace('https://api.github.com/repos/', 'https://github.com/').replace('/contents/', '');
// Alfie Mode is someone else with the same key, so it has its own folder there and its own switch here
const SYNC = alfie ? 'sync-alfie' : 'sync', BASE = alfie ? 'sync:base-alfie' : 'sync:base', FOLDER = alfie ? 'alfie/' : '';
const syncState = () => ({ shas: {}, stamps: {}, seen: [], ...get(SYNC) });
const pause = ms => new Promise(r => setTimeout(r, ms));
let syncTimer, syncing = null, syncError = '';
function syncSoon() { if (!get(SYNC)?.on) return; clearTimeout(syncTimer); syncTimer = setTimeout(() => sync(), 45000); }
async function vault(path, more = {}, kind = 'object') {
  let r;
  try { r = await fetch(VAULT + (path ? FOLDER + path : FOLDER.slice(0, -1)), { ...more, headers: { Authorization: 'Bearer ' + get('storekey'), Accept: `application/vnd.github.${kind}+json` }, cache: 'no-store' }); } catch { throw Object.assign(Error('You’re offline. It will sync when you’re back'), { offline: true }); }
  if (r.ok) return r;
  // the folder isn't there until something has been saved in it
  if (r.status === 404 && !path && FOLDER && (await fetch(VAULT, { headers: { Authorization: 'Bearer ' + get('storekey'), Accept: 'application/vnd.github.object+json' }, cache: 'no-store' })).ok) return new Response('{"entries":[]}');
  if (r.status === 409 || r.status === 422) throw Object.assign(Error('Another device was syncing too. Try again in a minute'), { clash: true });
  throw Error(r.status === 401 ? 'GitHub didn’t accept the key. It may have run out' : r.status === 404 ? 'Your key can’t open revision-progress yet. Add it to the key’s repositories' : r.status === 403 ? 'Your key can’t save to revision-progress yet. Set Contents to Read and write' : 'GitHub didn’t answer. Try again soon');
}
async function vaultPut(name, text, sha) {
  const b = enc.encode(text); let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768));
  const r = await vault(name, { method: 'PUT', body: JSON.stringify({ message: native ? 'From the Windows program' : 'From the web app', content: btoa(s), ...(sha ? { sha } : {}) }) });
  return (await r.json()).content.sha;
}
async function syncOnce() {
  const known = syncState(), note = () => { const now = get(SYNC); if (now?.on) put(SYNC, { ...known, on: true, at: now.at }); };
  const files = new Map((await (await vault('')).json()).entries.map(f => [f.name, f.sha]));
  // progress: join what's stored with what's here, then send it if that made a difference
  // GitHub can answer with a copy from just before the last save. Joining that would undo newer work
  const old = name => files.has(name) && files.get(name) !== known.shas[name] && known.seen.includes(files.get(name));
  const saw = sha => { if (sha && !known.seen.includes(sha)) known.seen = [...known.seen, sha].slice(-300); };
  // unless it stays that way, which means progress really did go back to what it was
  if (!old('progress.json')) delete known.stale;
  else if (known.stale?.sha !== files.get('progress.json')) { known.stale = { sha: files.get('progress.json'), since: Date.now() }; note(); }
  if (known.stale && Date.now() - known.stale.since < 120000) throw Object.assign(Error('GitHub is still catching up. Try again in a minute'), { clash: true });
  const at = files.get('progress.json'), base = await db.get('working', BASE);
  let changed = false, send = false, state;
  if (at && at !== known.shas['progress.json']) {
    const r = ask('merge', { theirs: await (await vault('progress.json', {}, 'raw')).text(), ...(base ? { base } : {}) });
    if (r.error) throw Error(r.error);
    ({ changed, send, state } = r); if (changed) save();
  } else { state = ask('state'); send = !at || state !== base; }
  const sha = send ? await vaultPut('progress.json', state, at) : at;
  await db.put('working', BASE, state); known.shas['progress.json'] = sha; delete known.stale; saw(at); saw(sha); note();
  // papers: whichever copy is newer, filling its gaps from the other
  const ids = new Set([...await db.keys('papers'), ...[...files.keys()].map(f => /^paper-(.+)\.json$/.exec(f)?.[1]).filter(Boolean)]);
  let reopen = false;
  for (const id of ids) {
    const name = `paper-${id}.json`, their = files.get(name); if (old(name)) continue; let rec = await db.get('papers', id);
    if (rec && !rec.saved) { rec.saved = 1; }
    const open = P?.id === id, here = !!rec && (rec.saved !== known.stamps[id] || !their), there = !!their && their !== known.shas[name];
    if (!here && !there || open && here && there) continue;
    const pre = `p:${id}:`, mine = {};
    for (const k of await db.keys('working')) if (String(k).startsWith(pre)) mine[k] = await db.get('working', k);
    let out = { rec, working: mine };
    if (there) {
      const got = JSON.parse(await (await vault(name, {}, 'raw')).text());
      if (!here) out = got; else {
        const [a, b] = got.rec.saved > rec.saved ? [got, out] : [out, got];
        out = a;
        if (a.rec.began === b.rec.began) {
          const both = k => a.rec[k] || b.rec[k] ? { [k]: { ...b.rec[k], ...a.rec[k] } } : {};
          out = { rec: { ...b.rec, ...a.rec, ...both('text'), ...both('choice'), ...both('maths'), ...both('how'), ...both('got'), ...both('part'), ...both('flags'), left: Math.min(a.rec.left, b.rec.left), saved: Date.now() }, working: { ...b.working, ...a.working } };
        }
      }
      if (P?.id === id && (!open || P.r.saved !== rec.saved)) continue; // it was opened or answered while this was loading
      for (const k in mine) if (!(k in out.working)) await db.del('working', k);
      for (const k in out.working) if (k.startsWith(pre)) await db.put('working', k, out.working[k]);
      await db.put('papers', id, out.rec);
      const all = Object.values(out.rec.got ?? {}).reduce((x, y) => x + y, 0);
      if (!out.rec.only) put('papersdone', { ...get('papersdone'), [id]: out.rec.finished ? `${all} of ${ask('paper', { id }).marks}` : 'open' });
      changed = true; reopen ||= open;
    }
    known.shas[name] = here ? await vaultPut(name, JSON.stringify(out), their) : their;
    known.stamps[id] = out.rec.saved; saw(their); saw(known.shas[name]); note();
  }
  if (reopen && P) { const id = P.id; clearTimeout(timer); q = null; toast('Carrying on from your other device'); closeOver(); startPaper(id); }
  return changed;
}
function sync(redraw) {
  if (!get(SYNC)?.on || !get('storekey')) return Promise.resolve();
  clearTimeout(syncTimer); syncTimer = null;
  if (syncing) { syncSoon(); return syncing; }
  return syncing = (async () => {
    try {
      let changed;
      for (let i = 0; ; i++) try { changed = await syncOnce(); break; } catch (e) { if (!e.clash || i === 2) throw e; await pause(2000 * (i + 1)); }
      syncError = ''; const s = get(SYNC); if (s?.on) put(SYNC, { ...s, at: Date.now() });
      if (changed && redraw && !q && ['Exams', 'Practice', 'Cards', 'Papers'].includes(top_.querySelector('h1')?.textContent) && !top_.querySelector('[aria-label=Back]')) { const y = page.scrollTop; show(tab); page.scrollTop = y; }
    } catch (e) { syncError = e.message; if (e.clash) syncSoon(); }
    finally { syncing = null; const l = $('#synced'); if (l) l.textContent = syncSays(); }
  })();
}
function syncSays() {
  if (syncing) return 'Syncing…'; const s = get(SYNC), m = s?.at ? Math.round((Date.now() - s.at) / 60000) : null;
  const ago = m == null ? 'Not synced yet' : m < 1 ? 'Synced just now' : m < 60 ? `Synced ${plural(m, 'minute')} ago` : m < 1440 ? `Synced ${plural(Math.round(m / 60), 'hour')} ago` : `Synced ${plural(Math.round(m / 1440), 'day')} ago`;
  return syncError ? `${syncError}. ${ago}.` : ago + '.';
}
const syncCard = () => `<h2>Sync between your devices</h2><div class="card">${get(SYNC)?.on ? `<p class="muted"><span id="synced">${syncSays()}</span></p><p class="muted" style="font-size:calc(15px*var(--z,1))">Your progress and any papers you’ve started are kept the same on every device you turn this on for. They’re still saved here too, so everything works offline.</p><button class="btn" data-act="syncnow">Sync now</button><button class="btn quiet" data-act="syncoff" style="margin-top:10px">Turn off on this device</button>`
  : `<p>Start a paper on one device and finish it on another. Everything goes through ${alfie ? 'a private page on GitHub, in a folder just for Alfie Mode' : `<a href="${VAULTPAGE}" target="_blank" rel="noopener">a private page of yours on GitHub</a>`}.</p>${get('storekey') ? alfie ? '' : `<ol class="steps"><li><a href="https://github.com/settings/personal-access-tokens" target="_blank" rel="noopener">Open your keys on GitHub</a>, choose <b>Revision papers</b>, then <b>Edit</b></li><li>Under Repository access, add <b>revision-progress</b></li><li>Under Permissions, change Contents to <b>Read and write</b>, then save</li></ol><p class="muted">The key itself doesn’t change, so there’s nothing to paste.</p>` : `${alfie ? '<p>Paste the key you’ve been given:</p>' : `<ol class="steps"><li><a href="${KEYPAGE}" target="_blank" rel="noopener">Make a key on GitHub</a>, signed in as yourself</li><li>Under Repository access, choose <b>Only select repositories</b>, then <b>revision-papers</b> and <b>revision-progress</b></li><li>Check Contents says <b>Read and write</b>, generate the key and copy it</li><li>Paste it here:</li></ol>`}<input class="entry" type="password" data-synckey placeholder="github_pat_…" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="Key">`}<button class="btn" data-act="syncon" style="margin-top:10px">Turn on sync</button>${get('storekey') ? '<button class="btn quiet" data-act="newkey" style="margin-top:10px">Use a different key</button>' : ''}`}</div>`;

// ---- More
let moreAt = 'settings';
const moreTop = () => top_.innerHTML = `<h1>More</h1><div class="subs few">${[['settings', 'Settings'], ['themes', 'Themes']].map(([k, n]) => `<button data-more-at="${k}" class="${moreAt === k ? 'on' : ''}">${n}</button>`).join('')}</div>`;
function themes() {
  moreTop();
  const t = theme(), one = k => `<button data-theme-to="${k}" aria-pressed="${t === k}"><span class="pv" data-theme="${k}"><b>Maths</b><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></span>${THEMES[k][0]}</button>`;
  page.innerHTML = `<h2>Light or dark</h2><div class="seg wide">${MODES.map(([k, n]) => `<button data-mode-to="${k}" class="${mode() === k ? 'on' : ''}">${n}</button>`).join('')}</div>${DARK.includes(t) ? `<p class="muted">${THEMES[t][0]} is always dark.</p>` : ''}
  <h2>Theme</h2><p class="chosen"><b>${THEMES[t][0]}</b> <span class="muted">${THEMES[t][1]}</span></p>${SHELVES.map(([n, l]) => `<h3>${n}</h3><div class="themes">${l.map(one).join('')}</div>`).join('')}
  <h2>Tab bar</h2><div class="themes bars">${Object.entries(BARS).map(([k, n]) => `<button data-bar-to="${k}" aria-pressed="${tabbar() === k}"><span class="bv ${k === 'auto' ? BARFOR[t] ?? 'words' : k}"><i></i><i></i><i></i><i></i></span>${n}</button>`).join('')}</div>
  <h2>Text size</h2><div class="seg wide">${SIZES.map(([n, v]) => `<button data-size-to="${v}" class="${textSize() === v ? 'on' : ''}">${n}</button>`).join('')}</div><p class="sample">A particle moves in a straight line with constant acceleration.</p><p class="muted">For questions, books and cards. The calculator, past papers and official booklets stay the same.</p>`;
}
async function more() {
  if (moreAt === 'themes') return themes();
  const s = ask('settings');
  const saved = (await savedPapers()).length;
  if (tab !== 'more' || q || moreAt !== 'settings') return;
  moreTop();
  page.innerHTML = `<div class="card"><button class="item" data-act="calc"><span></span><span>Calculator<small>For Maths, Further Maths and ${SCIENCE}</small></span><b class="muted">›</b></button>
  ${['Maths and Further Maths booklet', alfie ? 'Chemistry data booklet' : 'Physics booklet'].map((t, i) => `<button class="item" data-bookof="${i + 1}"><span></span><span>${t}</span><b class="muted">›</b></button>`).join('')}</div>

  <h2>Exams and cards</h2><div class="card"><button class="item" data-act="dates"><span></span><span>Exam dates</span><b class="muted">›</b></button><label class="item"><span></span><span>New cards a day<small>In each subject</small></span><input class="entry num" type="number" inputmode="numeric" data-set="newCards" value="${s.newCards}"></label></div>
  <h2>Subjects</h2><div class="card"><button class="item" data-act="alfie" role="switch" aria-checked="${alfie}"><span></span><span>Alfie Mode<small>AQA Chemistry in place of Physics</small></span><i class="switch"></i></button></div>
  ${syncCard()}
  <h2>Your progress</h2><div class="card"><p class="muted">${native ? "Progress is kept in the data folder beside this program, with a backup for each of the last 21 days you used it." : "Progress is kept on this device."} You can also save a copy yourself.</p><button class="btn" data-act="export">Save a copy</button><label class="btn quiet" style="margin-top:10px">Load a copy<input type="file" accept="application/json,.json" data-import hidden></label></div>
  ${!native && get("storekey") ? `<h2>Papers</h2><div class="card"><p class="muted">Each paper is saved here the first time you open it. To have them all without the internet, save them now (about 190 MB, so use Wi-Fi).</p><button class="btn quiet" data-act="keepall">Save them all on this device</button><button class="btn quiet" data-act="disconnect" style="margin-top:10px">Remove the key</button></div>` : !native ? `<h2>Papers</h2><div class="card"><p class="muted">No key on this device. Papers already saved here still open.</p><button class="btn quiet" data-act="addkey">Add a key</button></div>` : ""}
  ${native || saved ? `<h2>Saved papers</h2><div class="card"><p class="muted">${saved ? `${plural(saved, 'question paper and mark scheme file')} saved on this device.` : 'No past papers are saved on this device.'}</p>${saved ? '<button class="btn quiet" data-act="deleteall">Delete all saved papers</button>' : ''}${native ? `<button class="btn quiet" data-act="recollect"${saved ? ' style="margin-top:10px"' : ''}>Download any that are missing</button>` : ''}</div>` : ''}<button class="muted" data-act="screen" style="margin-top:8px;min-height:44px">Version ${ask('version')}</button>`;
}
// Physics and Chemistry are third in every list, so what's kept by place in the list changes over with them
async function setAlfie(on, drop) {
  const had = (await savedPapers()).filter(k => k.startsWith(alfie ? 'ch' : 'ph'));
  if (drop) try { await deletePapers(had); } catch (e) { return toast(e.message); }
  if (native) { const r = await fetch('/local/alfie/' + (on ? 'on' : 'off'), { method: 'POST' }).catch(() => null); if (!r?.ok) return toast('That couldn’t be changed. Check the Revision folder isn’t read-only'); }
  clearTimeout(syncTimer); await syncing; await sent;
  const away = {}, back = get('otherscience') ?? {};
  for (const k of ['runs', 'reading']) { const all = get(k) ?? {}; away[k] = all[2]; delete all[2]; if (back[k]) all[2] = back[k]; put(k, all); }
  for (const k of ['bookat2', 'officialat2']) { away[k] = get(k); if (back[k] == null) localStorage.removeItem(k); else put(k, back[k]); }
  put('otherscience', away); put('alfie', on); put('changed', true); location.reload();
}
Object.assign(ACT, {
  alfie: async () => {
    const n = (await savedPapers()).filter(k => k.startsWith(alfie ? 'ch' : 'ph')).length; if (!n) return setAlfie(!alfie);
    tabs.hidden = true; page.scrollTop = 0; top_.innerHTML = `<button class="icon" data-tab="more" aria-label="Back">‹</button><h1>${alfie ? 'Turn off' : 'Turn on'} Alfie Mode</h1>`;
    page.innerHTML = `<p>${OTHER} takes the place of ${SCIENCE} everywhere. Your ${SCIENCE} progress is kept for if you change back.</p><p>${plural(n, `${SCIENCE} question paper and mark scheme file`)} ${n === 1 ? 'is' : 'are'} saved on this device. Do you want to delete ${n === 1 ? 'it' : 'them'}?</p>
    <button class="btn" data-act="alfiekeep">Change and keep them</button><button class="btn quiet" data-act="alfiedrop" style="margin-top:10px">Change and delete them</button><button class="btn quiet" data-tab="more" style="margin-top:10px">Cancel</button>`;
  },
  alfiekeep: () => setAlfie(!alfie), alfiedrop: () => setAlfie(!alfie, true),
  connect: async b => {
    const k = page.querySelector('[data-key]').value.trim(); if (!k) return toast('Paste the key first');
    b.disabled = true; b.textContent = 'Checking…';
    try { const l = await cloudList(k); put('storekey', k); navigator.storage?.persist?.(); toast(`Connected. ${l.filter(x => /-[qm]$/.test(x) && studied(x)).length} papers and mark schemes are ready`); papers(); }
    catch (e) { b.disabled = false; b.textContent = 'Connect'; toast(e instanceof TypeError ? 'Check you’re online, then try again' : e.message); }
  },
  plan: () => plan(), planagain: () => { if (confirm('Work today’s list out again? What you’ve finished stays ticked.')) plan(true); }, plantimes: () => planTimes(),
  plansave: () => { ask('settings', { week: [...page.querySelectorAll('[data-day]')].map(s => +s.value) }); save(); plan(true); },
  whys: b => { if (b?.dataset.sub) { subject = +b.dataset.sub; put('subject', subject); } whys(); },
  readup: () => readBeside(q.topicId), mock: () => mock(),
  pile: () => { localStorage.removeItem('test'); begin(ask('pile', { subject })); },
  syncnow: async b => { b.disabled = true; const w = sync(); $('#synced').textContent = 'Syncing…'; await w; more(); },
  syncon: async b => {
    const box = page.querySelector('[data-synckey]'), k = box?.value.trim(), had = get('storekey'); if (box && !k) return toast('Paste the key first');
    if (k) put('storekey', k); b.disabled = true; b.textContent = 'Checking…'; put(SYNC, { ...get(SYNC), on: true }); navigator.storage?.persist?.();
    await sync();
    if (syncError) { const e = syncError; put(SYNC, { ...get(SYNC), on: false }); if (k && !had) localStorage.removeItem('storekey'); syncError = ''; b.disabled = false; b.textContent = 'Turn on sync'; return toast(e); }
    toast('Sync is on'); cloudList().catch(() => {}); more();
  },
  newkey: () => { if (!confirm('Take the key off this device, so you can paste another? Papers already here stay.')) return; localStorage.removeItem('storekey'); localStorage.removeItem('storelist'); more(); },
  syncoff: () => { put(SYNC, { ...get(SYNC), on: false }); clearTimeout(syncTimer); syncError = ''; toast('Sync is off on this device. Everything here is kept'); more(); },
  screen: () => toast(`Screen ${innerWidth} × ${innerHeight} of ${screen.height}. Edges ${edge.offsetHeight}, ${notch}. Moved ${pushed}, ${Math.round(visualViewport?.offsetTop ?? 0)}`),
  addkey: () => { document.querySelector('[data-tab=papers]').click(); setTimeout(() => document.querySelector('[data-key]')?.scrollIntoView({ block: 'center' }), 300); },
  disconnect: () => { if (!confirm('Remove the key from this device? Papers already on it stay.')) return; localStorage.removeItem('storekey'); localStorage.removeItem('storelist'); if (get(SYNC)?.on) put(SYNC, { ...get(SYNC), on: false }); more(); },
  deleteall: async b => {
    const k = await savedPapers(), back = native ? `Maths, Further Maths and ${SCIENCE} papers will download again if you open them, but you’ll have to add Computer Science papers again yourself.` : get('storekey') ? 'They’ll download again when you open them.' : 'There’s no key on this device, so you’ll have to add them again yourself.';
    if (!confirm(`Delete all ${k.length} saved paper and mark scheme files from this device? Your answers and scores are kept, and so are the booklets. ${back}`)) return;
    b.disabled = true; b.textContent = 'Deleting…';
    try { await deletePapers(k, true); toast('All saved papers deleted'); } catch (e) { toast(e.message); }
    more();
  },
  recollect: async () => { const r = await fetch('/local/collect', { method: 'POST' }); toast(r.ok ? 'Downloading in the background. Computer Science papers have to be added by hand' : await r.text()); },
  keepall: async b => {
    let l; try { l = await cloudList(); l = l.filter(studied); } catch (e) { return toast(e instanceof TypeError ? 'Check you’re online, then try again' : e.message); }
    const have = new Set(await db.keys('files')), want = l.filter(k => !have.has(k)); let n = 0; b.disabled = true;
    for (const k of want) { b.textContent = `Saving ${++n} of ${want.length}…`; try { await store(k, await (await cloud(k + '.pdf', 'raw')).arrayBuffer()); } catch { toast('That stopped part way. What’s saved so far is kept'); break; } }
    if (b.isConnected) more();
  },
  calc: () => calculator(), shut: () => closeOver(), book: () => { booklet(q.subject); seeEntry(); }, plist: () => paperList(),
  useans: () => { if (q && focus) { ask('useAnswer', { entry: focus }); closeOver(); refresh(); stash(); } },
  pmark: () => checkPaper(), pfinish: () => { keep(); startMarking(); },
  flag: b => { const l = P.p.parts[P.r.at].label, on = !P.r.flags?.[l]; (P.r.flags ??= {})[l] = on ? 1 : 0; b.classList.toggle('on', on); b.ariaPressed = on; keepPaper(); toast(on ? 'Flagged. You’ll be reminded before you finish' : 'Flag removed'); },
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
  else if (d.why) giveWhy(b);
  else if (d.tickoff) { ask('plantick', { kind: d.tickoff, of: d.of, subject: +d.s, on: b.ariaPressed !== 'true' }); save(); const y = page.scrollTop; await plan(); page.scrollTop = y; }
  else if (d.doplan) doPlan(b);
  else if (d.wsub) { subject = +d.wsub; put('subject', subject); whys(); }
  else if (d.bsub) { bsub = +d.bsub; put('bsub', bsub); books(); }
  else if (d.lab) lab(d.lab);
  else if (d.guide) guide(d.guide, d.at ? +d.at : null, d.part ? +d.part : null);
  else if (d.task) openTask(d.task);
  else if (d.chapter) openChapter(d.chapter, +(d.at ?? 0));
  else if (d.psub) { psub = +d.psub; put('psub', psub); papers(); }
  else if (d.paper) openPaper(d.paper);
  else if (d.start) startPaper(d.start);
  else if (d.result) resultScreen(d.result);
  else if (d.mockof) mockIntro(d.mockof);
  else if (d.mock) startPaper(d.mock, true, true);
  else if (d.unsave) {
    const p = ask('paper', { id: d.unsave }), back = (native ? fetchable(p.q) : get('storekey')) ? 'It will download again if you open it.' : 'To use it again, you’ll have to add it again yourself.';
    if (!confirm(`Delete ${p.name}, ${p.when} from this device? Your answers and marks are kept. ${back}`)) return;
    savedPapers().then(k => deletePapers(k.filter(x => x === p.id + '-q' || x === p.id + '-m'))).then(() => toast('Deleted'), e => toast(e.message)).then(() => openPaper(d.unsave));
  }
  else if (d.restart) { if (confirm('Start again? Your answers to this paper will be deleted.')) startPaper(d.restart, true); }
  else if (d.part) { closeOver(); gotoPart(+d.part); }
  else if (d.abcd) { P.r.choice[P.p.parts[P.r.at].label] = d.abcd; b.parentElement.querySelectorAll('button').forEach(o => o.classList.toggle('on', o === b)); keepPaper(); }
  else if (d.side) { P.side = d.side; const y = page.scrollTop; paperScreen(); page.scrollTop = y; }
  else if (d.dact) drawAct(d.k, d.dact);
  else if (d.wsym) { const t = e.target.closest('.field').querySelector('textarea'); t.setRangeText(d.wsym, t.selectionStart, t.selectionEnd, 'end'); t.focus({ preventScroll: true }); t.dispatchEvent(new Event('input', { bubbles: true })); }
  else if (d.how) { (P.r.how ??= {})[d.k] = d.how; if (focus) focus = null; keepPaper(); question(); }
  else if (d.got) { giveMark(P.p.parts[P.r.at], d.g, +d.got); b.parentElement.querySelectorAll('button').forEach(o => o.classList.toggle('on', o === b)); keepPaper(); }
  else if (d.cardsub) subjectCards(+d.cardsub);
  else if (d.deck) startCards({ topic: d.deck });
  else if (d.deckall) startCards({ all: true, subject: cardSub });
  else if (d.bookof) booklet(+d.bookof, d.page);
  else if (d.redo) redo(d.redo);
  else if (d.byhand) {
    const r = await fetch('/local/by-hand/' + d.byhand, { method: 'POST' }).catch(() => null); if (!r?.ok) return toast('That couldn’t be opened');
    b.textContent = 'Waiting for you to save it…';
    while (b.isConnected) { if ((await haveFiles()).includes(d.byhand)) { toast('Added'); again(); break; } await new Promise(k => setTimeout(k, 1000)); }
  }
  else if (d.fetch) { b.disabled = true; b.textContent = 'Downloading…'; try { await download(d.fetch, d.url); again(); } catch { b.disabled = false; b.textContent = "Try again"; toast("That didn’t download. Check you’re online, or save it by hand"); if (!b.nextElementSibling?.matches(".steps")) b.insertAdjacentHTML("afterend", `<p class="muted">Or save it by hand:</p>` + getFile(d.fetch, d.url, "Pearson", false)); } }
});
document.addEventListener('change', async e => {
  const i = e.target, d = i.dataset; if (!i.files) { if (d.set) { ask('settings', { [d.set]: Math.max(0, +i.value || 0) }); save(); } return; }
  const files = [...i.files]; i.value = '';
  if ('import' in d) {
    if (!files[0] || !confirm('Replace the progress on this device with this copy?')) return;
    const old = ask('state'), text = await files[0].text();
    const r = ask('start', { today: day(), seed: Date.now(), state: text });
    if (r.error) { ask('start', { today: day(), seed: Date.now(), state: old }); return toast('That isn’t a Revision progress file, so nothing changed'); }
    if (old) put('progress-before', old); localStorage.removeItem('runs'); localStorage.removeItem('test');
    // joined with what's on GitHub as if new, so an old copy can't undo newer work there
    await db.del('working', BASE); { const s = get(SYNC); if (s?.shas) { delete s.shas['progress.json']; delete s.stale; s.seen = []; put(SYNC, s); } }
    save(); toast('Progress loaded'); return more();
  }
  if (d.put) { try { await store(d.put, await files[0].arrayBuffer()); again(); } catch (x) { toast(x.message); } return; }
  if ('many' in d) {
    let ok = 0; const no = [];
    navigator.storage?.persist?.();
    try { for await (const f of everyFile(files)) { const say = document.querySelector("[data-saying]"); if (say) say.textContent = f.of ? `Adding ${f.i + 1} of ${f.of}…` : "Adding…"; const k = ask("which", { name: f.name }); if (!k) { no.push(f.name); continue; } try { await store(k, await f.arrayBuffer()); ok++; } catch { no.push(f.name); } } } catch { toast("That zip couldn’t be opened"); return papers(); }
    toast(`${plural(ok, 'file')} added.${no.length ? ` Not recognised: ${no.slice(0, 3).join(', ')}${no.length > 3 ? '…' : ''}` : ''}`); papers();
  }
});
document.addEventListener('input', e => {
  if (!P) return; const l = P.p.parts[P.r.at]?.label;
  if ('written' in e.target.dataset) { P.r.text[e.target.dataset.written || l] = e.target.value; clearTimeout(timer); timer = setTimeout(keepPaper, 500); }
  if ('gotn' in e.target.dataset) { if (e.target.value === '') delete P.r.got[l]; else P.r.got[l] = Math.max(0, Math.round(+e.target.value)); keepPaper(); }
});

// ---- written questions, timed tests and mistakes
function written(sub, id) {
  const w = ask("written", id ? { id } : sub == null ? {} : { subject: +sub });
  if (w.none) return toast("No written questions are due. Try another subject");
  begin({ written: true, wid: w.id, w, id: "wr:" + w.id, fields: [], subject: w.subject, topicId: w.topicId, calculator: w.calculator, answer: drafts()[w.id] ?? "", ticks: [], secs: 0 });
}
const SYMBOLS = ["²", "³", "√", "π", "×", "÷", "±", "≤", "≥", "≠", "≈", "∝", "⇒", "∴", "→", "∫", "Σ", "Δ", "θ", "λ", "μ", "σ", "ω", "ρ", "Ω", "°"];
function writtenScreen() {
  const w = q.w;
  top_.innerHTML = `<button class="icon" data-act="leave" aria-label="Stop">✕</button><div class="mid"><b>Written question</b><small>${w.topic}, ${plural(w.marks, "mark")}</small></div>${aids(q)}`;
  page.innerHTML = `<div class="split"><div><div class="card">${w.text}</div></div><div><div class="work">${workHead()}<div id="workbody" ${work.open ? "" : "hidden"}></div></div>
  <label class="field"><span>Your answer</span><textarea class="entry" rows="6" data-wtext ${q.marking ? "readonly" : ""}></textarea></label>${q.marking ? "" : `<div class="syms">${SYMBOLS.map(s => `<button data-sym="${s}">${s}</button>`).join("")}</div>`}
  ${q.marking ? `<h2>Tick what you got</h2><div class="card">${w.points.map((p, i) => `<label class="tick"><input type="checkbox" data-tick="${i}" ${q.ticks[i] ? "checked" : ""}><span>${p}</span></label>`).join("")}</div>${q.ticks.filter(Boolean).length < w.marks ? whyBox('written', 1, {}, q.why) : ''}<button class="btn" data-act="wdone">Save ${Math.min(w.marks, q.ticks.filter(Boolean).length)} of ${plural(w.marks, "mark")}</button>` : `<button class="btn" data-act="wmark">Show mark scheme</button>`}</div></div>`;
  page.querySelector("[data-wtext]").value = q.answer; workBody(); keys();
}
function tests() {
  const list = ask("tests"); tab = "practice"; page.scrollTop = 0;
  top_.innerHTML = `<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Timed test</h1>`;
  page.innerHTML = `<p class="muted">New questions on one paper’s topics, at that paper’s pace. You see the answers when you hand it in.</p><h2>How long</h2><div class="seg wide">${[20, 40, 60].map(m => `<button data-mins="${m}" class="${(get("mins") ?? 20) === m ? "on" : ""}">${m} min</button>`).join("")}</div><h2>Which paper</h2><div class="card">${list.map(p => `<button class="item" data-test="${p.id}">${dot(p.subject)}<span>${p.name}</span><b class="muted">›</b></button>`).join("")}</div>`;
}
function testClock() {
  stopClock(); clock = setInterval(() => { const t = get("test"); if (!t) return stopClock(); if (document.hidden || !q || q.paper) return; t.left--; t.used++; t.sub = q.subject; put("test", t); const c = $("#clock"); if (c) { c.textContent = time(t.left); c.classList.toggle("late", t.left < 60); } if (t.left === 0) toast("Time’s up. Hand it in when you’re ready"); }, 1000);
}
function mistakes() {
  const list = ask("mistakes", { subject }); tab = "practice"; page.scrollTop = 0;
  top_.innerHTML = `<button class="icon" data-tab="practice" aria-label="Back">‹</button><h1>Mistakes</h1>`;
  const due = ask('waiting', { subject }).due;
  page.innerHTML = `<p class="muted">${SUBJECTS[subject]} questions you got wrong. Each comes back after three days, once you’ve had time to forget the answer. Getting it right then takes it off the list.</p>${due ? `<button class="btn" data-act="pile" style="margin-bottom:14px">Try the ${due > 10 ? 'first 10' : due === 1 ? 'one that’s' : due + ' that are'} ready</button>` : ''}${list.length ? list.map(m => `<div class="card"><button class="item" data-retry="${m.skill}" data-seed="${m.seed}">${dot(m.subject)}<span>${m.name}<small>${m.when}. Got wrong on ${m.day}</small></span><b class="muted">›</b></button><input class="entry" data-mnote data-skill="${m.skill}" data-seed="${m.seed}" placeholder="What went wrong?" aria-label="What went wrong?"></div>`).join("") : `<div class="card">None waiting.</div>`}`;
  page.querySelectorAll("[data-mnote]").forEach((n, i) => n.value = list[i].note);
}
function dates() {
  top_.innerHTML = `<button class="icon" data-tab="${tab}" aria-label="Back">‹</button><h1>Exam dates</h1>`; page.scrollTop = 0;
  page.innerHTML = `<p class="muted">Check these against your own timetable.</p><div class="card">${ask("exams").map(p => `<label class="item">${dot(p.subject)}<span>${p.name}</span><input class="entry date" type="date" data-exam="${p.id}" value="${p.date}"></label>`).join("")}</div>`;
}
function newCard() {
  top_.innerHTML = `<button class="icon" ${cardSub == null ? 'data-tab="cards"' : `data-cardsub="${cardSub}"`} aria-label="Back">‹</button><h1>New card</h1>`; page.scrollTop = 0;
  const s = ask("topics");
  page.innerHTML = `<label class="field"><span>Topic</span><select class="entry" id="ct">${s.map((x, i) => cardSub != null && cardSub !== i ? "" : `<optgroup label="${SUBJECTS[i]}">${x.topics.map(t => `<option value="${t.id}">${t.name}</option>`).join("")}</optgroup>`).join("")}</select></label><label class="field"><span>Front</span><textarea class="entry" rows="3" id="cf"></textarea></label><label class="field"><span>Back</span><textarea class="entry" rows="4" id="cb"></textarea></label><button class="btn" data-act="addcard">Add card</button>`;
}
Object.assign(ACT, {
  written: b => written(b.dataset.sub), tests: () => tests(), mistakes: () => mistakes(), dates: () => dates(), newcard: b => newCard(b),
  wmark: () => { q.marking = true; focus = null; question(); page.querySelector("h2").scrollIntoView({ block: "start" }); },
  wdone: () => { ask("logWritten", { id: q.wid, got: q.ticks.filter(Boolean).length, secs: Math.round(secs()) }); if (q.why) ask('why', { key: `w:${q.wid}:${day()}`, reason: q.why, lost: q.w.marks - q.ticks.filter(Boolean).length, topic: q.topicId }); save(); db.del("working", q.id); draft(q.wid, ""); toast("Saved"); show("practice"); },
  handin: () => { if (!confirm("Hand in your test?")) return; keep(); const t = get("test"); stopClock(); localStorage.removeItem("test"); const v = ask("handin", { secs: t?.used ?? 0 }); if (t?.of) ask('plantick', { kind: 'test', of: t.of, subject: t.sub ?? q.subject, on: true }); save(); begin(v).then(() => keep()).then(() => toast(`${+v.total.got.toFixed(1)} of ${v.total.outOf} marks. Go through them to see where you lost marks`)); },
  addcard: () => { const r = ask("addCard", { topic: $("#ct").value, front: $("#cf").value, back: $("#cb").value }); if (r.error) return toast(r.error); save(); toast("Card added"); newCard(); },
});
document.addEventListener("click", async e => {
  const b = e.target.closest("button"); if (!b) return; const d = b.dataset;
  if (d.mins) { put("mins", +d.mins); tests(); }
  else if (d.qmins) { put('quickmins', +d.qmins); quick(); }
  else if (d.test) { const m = get("mins") ?? 20, v = ask("test", { paper: d.test, minutes: m }); if (v.error) return toast(v.error); put("test", { left: m * 60, used: 0, of: d.test }); await begin(v); testClock(); }
  else if (d.goto) { keep(); begin(ask("go", { at: +d.goto })); }
  else if (d.retry) { localStorage.removeItem("test"); begin(ask("retry", { skill: d.retry, seed: d.seed })); }
  else if (d.sym) { const t = page.querySelector("[data-wtext]"); t.setRangeText(d.sym, t.selectionStart, t.selectionEnd, "end"); q.answer = t.value; t.focus(); stash(); }
});
document.addEventListener("input", e => { const d = e.target.dataset; if ("wtext" in d) { q.answer = e.target.value; stash(); } if ("mnote" in d) { ask("note", { skill: d.skill, seed: d.seed, text: e.target.value }); save(); } });
document.addEventListener("change", e => { const d = e.target.dataset; if (d.tick) { q.ticks[+d.tick] = e.target.checked; page.querySelector("[data-act=wdone]").textContent = `Save ${Math.min(q.w.marks, q.ticks.filter(Boolean).length)} of ${plural(q.w.marks, "mark")}`; } if (d.exam && e.target.value) { ask("exams", { id: d.exam, date: e.target.value }); save(); } });

const kept = get("run");
if (native) fetch('/local/alfie/' + (alfie ? 'on' : 'off'), { method: 'POST' }).catch(() => {});
const s = ask('start', { today: day(), seed: Date.now(), state: native ? (await (await fetch('/local/progress')).text()) || null : localStorage.getItem('progress'), run: kept?.run, at: kept?.at, title: kept?.title });
if (!s.error && kept) { const v = kept.run?.length ? ask('question') : {}; if (v.subject != null) put('runs', { [v.subject]: { ...kept, test: get('test') }, ...runs() }); localStorage.removeItem('run'); } // before 0.10.0a there was only one
if (s.error) page.textContent = s.error; else if (get('changed')) { localStorage.removeItem('changed'); show('more'); toast(`Alfie Mode is ${alfie ? 'on' : 'off'}`); } else show('today');
navigator.storage?.persist?.();
if (!native && 'serviceWorker' in navigator && location.protocol === 'https:') navigator.serviceWorker.register('sw.js');
if (get('storekey')) cloudList().catch(() => {});
sync(true);
