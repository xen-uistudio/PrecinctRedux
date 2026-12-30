'use strict';
const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const $ = id => document.getElementById(id);

// Ort, Name in registry.txt, Text, kleinster und größter Wert, 100 Prozent
const SLIDERS = [
  ['picture', 'MouseSpeed', 'Mausempfindlichkeit', 20, 300, 100], ['picture', 'Brightness', 'Helligkeit in Missionen', 60, 200, 100],
  ['sound', 'SfxVolume', 'Soundeffekte', 0, 127, 127], ['sound', 'MusicVolume', 'Musik', 0, 127, 127], ['sound', 'MovieVolume', 'Videos', 0, 127, 127],
];
const SWITCHES = [
  ['look', 'ModernMenu', 'Modernes Startmenü'], ['look', 'ModernHud', 'Modernes HUD'], ['look', 'SmoothMotion', 'Flüssige Bewegung'],
  ['quality', 'Filtering', 'Texturen glätten'], ['quality', 'PerspectiveTextures', 'Texturen entzerren'], ['quality', 'Supersampling', 'Doppelte Auflösung'],
];

const FORMATS = ['4:3', '16:10', '16:9']; // wie in window.rs

let waiting = null; // { action, slot, button } wartet auf eine Taste

function fail(e) { $('error').textContent = String(e); }
function call(name, args) { $('error').textContent = ''; return invoke(name, args).catch(e => { fail(e); throw e; }); }
function make(tag, props = {}, ...children) {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
}

function show(v) {
  const values = Object.fromEntries(v.values), ok = v.version !== null;
  speak(v.language);
  for (const b of $('language').children) b.ariaChecked = b.dataset.code === v.language;
  $('path').textContent = v.folder ?? tr('Noch keine Spieldaten vorhanden');
  $('headline').textContent = tr(ok ? 'Bereit für den Einsatz' : 'Spieldaten fehlen noch');
  $('status').textContent = ok ? `${tr('Spielfassung')}: ${v.version}` : v.problem;
  $('status').classList.toggle('bad', !ok && v.folder !== null);
  playable(ok);
  for (const tab of document.querySelectorAll('nav button:not([data-page=game])')) tab.hidden = !ok;
  $('version').hidden = !v.versions.length;
  $('version').replaceChildren(...v.versions.map(x => new Option(x.name, x.folder, false, x.folder === v.folder)));
  if (!ok) $('version').value = '';
  if (!ok) return;

  for (const id of ['picture', 'sound', 'look', 'quality']) $(id).replaceChildren();
  for (const [place, name, text, min, max, full] of SLIDERS) {
    const out = make('output'), input = make('input', { type: 'range', min, max, value: values[name] });
    const label = () => {
      out.textContent = `${Math.round(input.value * 100 / full)} %`;
      input.style.setProperty('--part', `${(input.value - min) * 100 / (max - min)}%`);
    };
    input.oninput = label;
    input.onchange = () => call('set', { name, value: +input.value });
    label();
    $(place).append(make('label', { className: 'row' }, make('span', { textContent: tr(text) }), out, input));
  }
  const format = make('select', { id: 'format' }, ...FORMATS.map((text, i) => new Option(text, i, false, i === values.PictureFormat)));
  format.onchange = () => call('set', { name: 'PictureFormat', value: +format.value });
  $('quality').append(make('label', { className: 'row' }, make('span', { textContent: tr('Bildformat') }), format));
  for (const [place, name, text] of SWITCHES) {
    const input = make('input', { type: 'checkbox', checked: values[name] !== 0 });
    input.onchange = () => call('set', { name, value: +input.checked });
    $(place).append(make('label', { className: 'row' }, make('span', { textContent: tr(text) }), input));
  }
  showKeys(v.keys);
}

const JUMP = 7, TARGET = 13; // wie in controls.rs
const HINT = 'Klick ändert eine Taste, Rechtsklick löscht sie.';
function showKeys(rows, note = '') {
  waiting = null;
  $('note').textContent = note || tr(HINT);
  // Gruppen in der Reihenfolge der Liste: Bewegung, Waffen, der Rest; Springen gehört zur Bewegung, Ziel zu den Waffen
  const place = row => row.action === JUMP ? 0 : row.action === TARGET ? 1 : rows.indexOf(row) < 6 ? 0 : rows.indexOf(row) < 9 ? 1 : 2;
  for (const k of [0, 1, 2]) $(`keys${k}`).replaceChildren(...rows.filter(row => place(row) === k).map(row => make('div', { className: 'key' },
    make('span', { textContent: row.text }),
    ...[0, 1].map(slot => {
      if (slot === 0 && row.mouse) return make('i', { textContent: row.mouse });
      const button = make('button', { className: row.keys[slot] ? '' : 'none', textContent: row.names[slot], title: `${row.text}, ${tr(slot ? 'zweite Taste' : 'Taste')}` });
      button.onclick = () => wait({ action: row.action, slot, button, text: row.names[slot] });
      button.oncontextmenu = () => { if (!waiting) put(row.action, slot, 0); };
      return button;
    }))));
}

function wait(w) {
  cancel();
  waiting = w;
  w.button.textContent = tr('Drücken …');
  w.button.classList.add('wait');
  $('note').textContent = tr('Taste oder Maustaste drücken, Esc bricht ab.');
}
function cancel() {
  if (!waiting) return;
  waiting.button.textContent = waiting.text;
  waiting.button.classList.remove('wait');
  waiting = null;
  $('note').textContent = tr(HINT);
}
async function put(action, slot, key) {
  const [rows, note] = await call('assign', { action, slot, key });
  showKeys(rows, note);
}

addEventListener('keydown', e => {
  if (!waiting) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.keyCode === 27) cancel();
  else if (e.keyCode < 0xe0) put(waiting.action, waiting.slot, e.keyCode);
}, true);
// die Maustasten nach ihrem Windows-Code: links 1, Mitte 4, rechts 2, dann die beiden seitlichen
let swallow = false;
addEventListener('mousedown', e => {
  swallow = waiting !== null;
  if (!waiting) return;
  e.preventDefault();
  e.stopPropagation();
  put(waiting.action, waiting.slot, [1, 4, 2, 5, 6][e.button]);
}, true);
for (const kind of ['click', 'auxclick', 'contextmenu']) addEventListener(kind, e => {
  if (kind === 'contextmenu') e.preventDefault();
  if (swallow) { e.preventDefault(); e.stopPropagation(); }
}, true);
addEventListener('blur', cancel);

function playable(on) { for (const b of document.querySelectorAll('.play')) b.disabled = !on; }

const tabs = [...document.querySelectorAll('nav button')];
for (const tab of tabs) tab.onclick = () => {
  cancel();
  document.body.dataset.page = tab.dataset.page;
  for (const t of tabs) {
    t.setAttribute('aria-selected', t === tab);
    $(t.dataset.page).hidden = t !== tab;
  }
};
for (const b of $('language').children) b.onclick = async () => { if (!busy && !playing) show(await call('set_language', { code: b.dataset.code })); };
$('choose').onclick = async () => show(await call('choose'));
$('version').onchange = async e => show(await call('select', { folder: e.target.value }));

let busy = false; // Import läuft
async function bring(from) {
  if (busy || playing) return;
  busy = true;
  const [title, text] = [$('headline').textContent, $('status').textContent], playable = !$('play').disabled;
  document.body.classList.add('busy');
  try { show(await call('import_game', { from })); }
  catch { $('headline').textContent = title; $('status').textContent = text; $('play').disabled = !playable; }
  busy = false;
  document.body.classList.remove('busy');
  $('progress').hidden = true;
}
listen('import', e => {
  $('headline').textContent = tr('Import läuft');
  $('status').textContent = `${e.payload} %`;
  $('progress').hidden = false;
  $('progress').ariaValueNow = e.payload;
  $('progress').firstChild.style.width = `${e.payload}%`;
});
$('file').onclick = () => bring('file');
$('folder').onclick = () => bring('folder');
listen('tauri://drag-enter', () => { $('drop').hidden = busy || playing; });
listen('tauri://drag-leave', () => { $('drop').hidden = true; });
listen('tauri://drag-drop', e => {
  $('drop').hidden = true;
  if (!e.payload.paths.length) return;
  tabs[0].onclick();
  bring(e.payload.paths[0]);
});

let playing = false;
$('defaults').onclick = async () => showKeys(await call('default_keys'), tr('Standardbelegung geladen.'));
for (const button of document.querySelectorAll('.play')) button.onclick = async () => {
  if (busy || playing) return;
  playing = true;
  $('curtain').hidden = false; // darüber legt sich das Spiel
  document.body.classList.add('playing');
  try { show(await call('play')); } catch { }
  playing = false;
  $('curtain').hidden = true;
  document.body.classList.remove('playing');
};
call('load').then(show);
