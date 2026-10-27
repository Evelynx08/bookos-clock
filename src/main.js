// BookOS Clock — frontend
import { CITIES, flag } from './cities.js';

// El idioma y el tema se eligen en Ajustes de BookOS, no por ventana.
for (const id of ["theme-btn", "lang-btn"]) {
  const control = document.getElementById(id);
  if (control) control.hidden = true;
}
document.getElementById("seg-theme")?.closest(".detail-item")?.remove();
const selectorTema = document.getElementById("themePicker")?.closest(".settings-row");
if (selectorTema) selectorTema.hidden = true;

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const tauriWin = () => window.__TAURI__.window.getCurrentWindow();

// Selector de archivos: el explorador de BookOS (AI-DESIGN-SYSTEM §9). Toma las
// opciones de `dialog.open/save` de Tauri para que, si el explorador no está
// instalado, pasen tal cual al diálogo de siempre.
async function elegirRuta(modo, opciones = {}) {
  const filtros = opciones.filters || [];
  const exts = filtros.flatMap(f => f.extensions);
  // Un filtro «*» es «todo»; el explorador solo aplica uno, la unión del resto.
  const patrones = exts.includes('*') ? [] : exts.map(e => '*.' + e);
  const ruta = opciones.defaultPath || '';
  const corte = ruta.lastIndexOf('/');
  try {
    const rutas = await window.__TAURI__.core.invoke('elegir_ruta', { eleccion: {
      modo: opciones.directory ? 'folder' : modo,
      multiple: !!opciones.multiple,
      patrones,
      nombreFiltro: filtros.length === 1 ? filtros[0].name : undefined,
      titulo: opciones.title,
      nombre: modo === 'save' && ruta ? ruta.slice(corte + 1) : undefined,
      inicio: corte > 0 ? ruta.slice(0, corte) : undefined,
    } });
    if (!rutas) return null;
    return opciones.multiple ? rutas : rutas[0];
  } catch (e) {
    if (e !== 'sin-explorador') throw e;
    return window.__TAURI__.dialog[modo](opciones);
  }
}

const $ = (s, r=document) => r.querySelector(s);
const $$ = (s, r=document) => Array.from(r.querySelectorAll(s));
const el = (tag, attrs={}, ...kids) => {
  const e = document.createElement(tag);
  for (const k in attrs) {
    if (k === 'class') e.className = attrs[k];
    else if (k === 'style') Object.assign(e.style, attrs[k]);
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), attrs[k]);
    else if (k === 'html') e.innerHTML = attrs[k];
    else e.setAttribute(k, attrs[k]);
  }
  for (const k of kids.flat()) {
    if (k == null) continue;
    e.append(k.nodeType ? k : document.createTextNode(k));
  }
  return e;
};

// Heroicons (outline) — Sistema B: viewBox 24, fill none, stroke currentColor
const SVG = {
  plus: '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4.5v15m7.5-7.5h-15"/></svg>',
  trash: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"/></svg>',
  alarm: '<svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0"/></svg>',
  globe: '<svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M12 21a9.004 9.004 0 0 0 8.716-6.747M12 21a9.004 9.004 0 0 1-8.716-6.747M12 21c2.485 0 4.5-4.03 4.5-9S14.485 3 12 3m0 18c-2.485 0-4.5-4.03-4.5-9S9.515 3 12 3m0 0a8.997 8.997 0 0 1 7.843 4.582M12 3a8.997 8.997 0 0 0-7.843 4.582m15.686 0A11.953 11.953 0 0 1 12 10.5c-2.998 0-5.74-1.1-7.843-2.918m15.686 0A8.959 8.959 0 0 1 21 12c0 .778-.099 1.533-.284 2.253m0 0A17.919 17.919 0 0 1 12 16.5c-3.162 0-6.133-.815-8.716-2.247m0 0A9.015 9.015 0 0 1 3 12c0-1.605.42-3.113 1.157-4.418"/></svg>',
  note: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m9 9 10.5-3m0 6.553v3.75a2.25 2.25 0 0 1-1.632 2.163l-1.32.377a1.803 1.803 0 1 1-.99-3.467l2.31-.66a2.25 2.25 0 0 0 1.632-2.163Zm0 0V2.25L9 5.25v10.303m0 0v3.75a2.25 2.25 0 0 1-1.632 2.163l-1.32.377a1.803 1.803 0 0 1-.99-3.467l2.31-.66A2.25 2.25 0 0 0 9 15.553Z"/></svg>',
  chev: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19.5 8.25-7.5 7.5-7.5-7.5"/></svg>',
  play: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M5.25 5.653c0-.856.917-1.398 1.667-.986l11.54 6.347a1.125 1.125 0 0 1 0 1.972l-11.54 6.347a1.125 1.125 0 0 1-1.667-.986V5.653Z"/></svg>',
  upload: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 16.5v2.25A2.25 2.25 0 0 0 5.25 21h13.5A2.25 2.25 0 0 0 21 18.75V16.5m-13.5-9L12 3m0 0 4.5 4.5M12 3v13.5"/></svg>',
};

// ───────── STATE ─────────
const TABS = ['clock', 'alarms', 'world', 'stopwatch', 'timer', 'settings'];
const DEFAULT_SETTINGS = {
  defaultSound: 'alarm-clock-elapsed',
  timerSound: 'alarm-clock-elapsed',
  snoozeMin: 5,
  loopMaxMin: 5,
  showNavIcons: true,
  format24: true,
  showSeconds: true,
  respectMute: true
};
// i18n helper — uses global BookosI18n if loaded
const i18n = (k, v) => (window.BookosI18n ? window.BookosI18n.t(k, v) : k);
const locale = () => i18n("locale");
let state = { alarms: [], cities: [], theme: 'auto', settings: { ...DEFAULT_SETTINGS } };
let currentTab = 'clock';
let isFullscreen = false;
const TZ_LOCAL = Intl.DateTimeFormat().resolvedOptions().timeZone;

function applyNavIcons() {
  $('#navbar')?.classList.toggle('text-only', !state.settings.showNavIcons);
}

async function loadState() {
  try { state = await invoke('load_state'); }
  catch { state = { alarms: [], cities: [], theme: 'auto' }; }
  if (!state.alarms) state.alarms = [];
  if (!state.cities) state.cities = [];
  state.theme = 'auto';
  state.settings = { ...DEFAULT_SETTINGS, ...(state.settings || {}) };
  const idiomaBookOS = await invoke('bookos_language').catch(() => 'es');
  if (window.BookosI18n) BookosI18n.setLang(idiomaBookOS);
  applyNavIcons();
}
async function saveState() { try { await invoke('save_state', { state }); } catch(e){console.error(e);} }

// ───────── THEME ─────────
async function applyTheme() {
  const root = document.documentElement;
  root.classList.remove('light-mode','dark-mode');
  if (state.theme === 'light') root.classList.add('light-mode');
  else if (state.theme === 'dark') root.classList.add('dark-mode');
  else {
    // auto: ask system
    try {
      const sys = await invoke('detect_system_theme');
      if (sys === 'dark') root.classList.add('dark-mode');
      else if (sys === 'light') root.classList.add('light-mode');
    } catch {}
  }
}
function cycleTheme() {
  state.theme = state.theme === 'auto' ? 'light' : state.theme === 'light' ? 'dark' : 'auto';
  saveState();
  applyTheme();
}

// ───────── TIME UTILS ─────────
// Los formateadores se guardan: el tic de cada segundo creaba uno por ciudad
// más el local, y construirlo es lo caro (medido en node: 96 µs crearlo y
// formatear frente a 6 µs solo formatear), además de basura para el recolector.
// La clave lleva todo lo que cambia el resultado; son unas pocas entradas.
const formateadores = new Map();
function formateador(loc, opciones) {
  const clave = loc + JSON.stringify(opciones);
  let f = formateadores.get(clave);
  if (!f) formateadores.set(clave, f = new Intl.DateTimeFormat(loc, opciones));
  return f;
}
function partsInTz(date, tz) {
  const fmt24 = state.settings ? state.settings.format24 : true;
  const f = formateador(locale(), {
    timeZone: tz, hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: !fmt24,
    weekday: 'long', day: 'numeric', month: 'long', year: 'numeric'
  });
  const p = Object.fromEntries(f.formatToParts(date).map(x => [x.type, x.value]));
  return {
    hh: p.hour === '24' ? '00' : p.hour,
    mm: p.minute, ss: p.second,
    ampm: p.dayPeriod || '',
    date: `${p.weekday}, ${p.day} ${p.month} ${p.year}`
  };
}
function tzOffsetHours(tz, date=new Date()) {
  const dtf = formateador('en-US',{timeZone:tz,hour12:false,year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit'});
  const parts = Object.fromEntries(dtf.formatToParts(date).map(p=>[p.type,p.value]));
  const asUTC = Date.UTC(parts.year, parts.month-1, parts.day, parts.hour==='24'?0:parts.hour, parts.minute, parts.second);
  return (asUTC - date.getTime()) / 3_600_000;
}
function diffLabel(tz) {
  const local = tzOffsetHours(TZ_LOCAL);
  const there = tzOffsetHours(tz);
  const d = there - local;
  if (Math.abs(d) < 0.01) return i18n('sameTime');
  const sign = d > 0 ? '+' : '−';
  const abs = Math.abs(d);
  const h = Math.floor(abs);
  const m = Math.round((abs - h) * 60);
  return `${sign}${h}${m?`:${String(m).padStart(2,'0')}`:''} h`;
}

// ───────── TABS ─────────
const renderers = {};
let _swapping = false;
function setTab(t, dir = 0) {
  if (t === currentTab || _swapping) return;
  const prev = currentTab;
  currentTab = t;
  $$('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.tab === t));
  const page = $('#page');
  if (dir === 0) {
    const oldI = TABS.indexOf(prev), newI = TABS.indexOf(t);
    dir = newI > oldI ? 1 : -1;
  }
  _swapping = true;
  page.classList.remove('slide-in-l','slide-in-r','slide-out-l','slide-out-r');
  page.classList.add(dir > 0 ? 'slide-out-l' : 'slide-out-r');
  setTimeout(() => {
    page.classList.remove('slide-out-l','slide-out-r','page-center','page-top','page-clock');
    page.scrollTop = 0;
    // In fullscreen the clock tab keeps the big hero layout; other tabs render normally
    if (isFullscreen && t === 'clock') renderFullscreen();
    else renderers[t]();
    page.classList.add(dir > 0 ? 'slide-in-r' : 'slide-in-l');
    _swapping = false;
  }, 130);
}
function setTabInitial(t) {
  currentTab = t;
  $$('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.tab === t));
  renderers[t]();
}

// ───────── CLOCK (live time) ─────────
renderers.clock = () => {
  const page = $('#page');
  page.innerHTML = '';
  page.classList.remove('page-center','page-top');
  page.classList.add('page-clock');
  const next = nextAlarmInfo();
  page.append(el('div', { class:'live-clock' },
    el('div', { class:'lc-time', id:'hero-time' }),
    el('div', { class:'lc-date', id:'hero-date' }),
    next ? el('div', { class:'lc-next' },
      el('span', { class:'lc-next-icon', html: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" width="14" height="14"><path d="M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0"/></svg>' }),
      el('span', {}, i18n('next', { t: next }))
    ) : null
  ));
  tickWorld();
};

function nextAlarmInfo() {
  if (!state.alarms || !state.alarms.length) return null;
  const now = new Date();
  let best = null;
  state.alarms.forEach(a => {
    if (!a.enabled) return;
    for (let d = 0; d < 8; d++) {
      const cand = new Date(now);
      cand.setDate(cand.getDate() + d);
      cand.setHours(a.hour, a.minute, 0, 0);
      if (cand <= now) continue;
      const dow = (cand.getDay() + 6) % 7;
      if (a.days && a.days.length && !a.days.includes(dow)) continue;
      if (!best || cand < best.when) best = { when: cand, alarm: a };
      break;
    }
  });
  if (!best) return null;
  const dayDiff = Math.floor((best.when - new Date(now.getFullYear(),now.getMonth(),now.getDate())) / 86400000);
  let prefix;
  if (dayDiff === 0) prefix = i18n('today');
  else if (dayDiff === 1) prefix = i18n('tomorrow');
  else prefix = best.when.toLocaleDateString(locale(), { weekday: 'long' });
  const hm = `${String(best.when.getHours()).padStart(2,'0')}:${String(best.when.getMinutes()).padStart(2,'0')}`;
  const lbl = best.alarm.label ? ` · ${best.alarm.label}` : '';
  return `${prefix} ${hm}${lbl}`;
}

// ───────── WORLD CLOCK ─────────
renderers.world = () => {
  const page = $('#page');
  page.innerHTML = '';
  page.classList.remove('page-center','page-clock');
  page.classList.add('page-top');

  page.append(el('div', { class:'section-row', style:{margin:'14px 0 18px',width:'100%'} },
    el('div', { class:'h-title' }, 'Mundial'),
    el('button', { class:'btn btn-icon', title:'Añadir ciudad', html: SVG.plus, onclick: openAddCity })
  ));

  if (!state.cities.length) {
    page.append(el('div', { class: 'empty' },
      el('div', { html: SVG.globe }),
      el('div', { class:'empty-title' }, 'Sin ciudades'),
      el('div', { class:'empty-sub' }, 'Añade ciudades para ver su hora actual')
    ));
    return;
  } else {
    const list = el('div', { class: 'card-list' });
    state.cities.forEach((c, i) => {
      const tw = el('div', { class:'city-time-wrap' },
        el('div', { class:'city-time', 'data-tz':c.tz }, '--:--'),
        el('div', { class:'city-diff' }, diffLabel(c.tz))
      );
      const del = el('button', { class:'alarm-del', title:'Eliminar', html: SVG.trash,
        onclick: () => { state.cities.splice(i,1); saveState(); renderers.world(); } });
      list.append(el('div', { class:'row city-row' },
        el('div', { class:'row-main' },
          el('div', { class:'row-title' }, c.label || c.tz),
          el('div', { class:'row-sub' }, c.tz.replace(/_/g,' '))
        ),
        tw, del
      ));
    });
    page.append(list);
  }
  tickWorld();
};

function tickWorld() {
  const now = new Date();
  const localParts = partsInTz(now, TZ_LOCAL);
  const ht = $('#hero-time'), hd = $('#hero-date');
  if (ht) {
    const showSec = state.settings ? state.settings.showSeconds : true;
    const secHtml = showSec ? `<span class="sec">${localParts.ss}</span>` : '';
    ht.innerHTML = `<span class="hh-mm">${localParts.hh}:${localParts.mm}</span>${secHtml}`;
  }
  if (hd) hd.textContent = localParts.date;
  $$('.city-time').forEach(n => {
    const p = partsInTz(now, n.dataset.tz);
    n.textContent = `${p.hh}:${p.mm}`;
  });
}

// ───────── ALARMS ─────────
renderers.alarms = () => {
  const page = $('#page');
  page.innerHTML = '';
  page.classList.remove('page-center','page-clock');
  page.classList.add('page-top');
  page.append(el('div', { class:'section-row', style:{margin:'14px 0 18px',width:'100%'} },
    el('div', { class:'h-title' }, 'Alarmas'),
    el('button', { class:'btn btn-icon', title:'Nueva alarma', html: SVG.plus, onclick: () => openAlarmDialog() })
  ));

  if (!state.alarms.length) {
    page.append(el('div', { class:'empty' },
      el('div', { html: SVG.alarm }),
      el('div', { class:'empty-title' }, 'Sin alarmas'),
      el('div', { class:'empty-sub' }, 'Pulsa + para crear una alarma')
    ));
    return;
  }
  const list = el('div', { class:'card-list' });
  state.alarms.forEach((a, i) => {
    const time = el('div', { class:'alarm-time'+(a.enabled?'':' off') }, `${String(a.hour).padStart(2,'0')}:${String(a.minute).padStart(2,'0')}`);
    const meta = el('div', { class:'alarm-meta' }, alarmMeta(a));
    const toggle = el('div', { class:'toggle'+(a.enabled?' active':''),
      onclick: () => {
        a.enabled = !a.enabled;
        saveState();
        renderers.alarms();
        if (a.enabled) {
          const until = timeUntilAlarm(a);
          if (until) showToast(`Alarma en ${until}`, 'alarm');
        }
      } });
    const del = el('button', { class:'alarm-del', title:'Eliminar', html: SVG.trash,
      onclick: () => { state.alarms.splice(i,1); saveState(); renderers.alarms(); } });
    list.append(el('div', { class:'alarm-row' },
      el('div', { style:{flex:'1'}, onclick: () => openAlarmDialog(i) }, time, meta),
      toggle, del
    ));
  });
  page.append(list);
};

function alarmMeta(a) {
  const lbl = a.label ? a.label : 'Alarma';
  const dows = ['Lun','Mar','Mié','Jue','Vie','Sáb','Dom'];
  let days = 'Una vez';
  if (a.days && a.days.length) {
    if (a.days.length === 7) days = 'Todos los días';
    else if (a.days.length === 5 && [0,1,2,3,4].every(d=>a.days.includes(d))) days = 'Entre semana';
    else if (a.days.length === 2 && a.days.includes(5) && a.days.includes(6)) days = 'Fin de semana';
    else days = a.days.map(d=>dows[d]).join(', ');
  }
  return `${lbl} · ${days}`;
}

async function openAlarmDialog(editIdx = -1) {
  const existing = editIdx >= 0 ? state.alarms[editIdx] : null;
  const def = existing || { hour: new Date().getHours(), minute: 0, label: '', days: [], enabled: true, sound: state.settings.defaultSound };

  const hourWheel = makeWheel(24, def.hour, { compact:true });
  const minWheel = makeWheel(60, def.minute, { compact:true });

  const labelIn = el('input', { type:'text', value:def.label || '', placeholder:'Etiqueta (opcional)' });
  const dayChips = ['L','M','X','J','V','S','D'].map((d,i) => {
    const on = def.days?.includes(i);
    return el('button', { class:'dow-chip'+(on?' active':''), 'data-d':i,
      onclick: function() { this.classList.toggle('active'); }
    }, d);
  });

  // Custom sound picker
  let currentSound = def.sound || 'alarm-clock-elapsed';
  let allSounds = [];
  const trigger = el('button', { class:'sound-trigger', type:'button' },
    el('span', { class:'st-icon', html: SVG.note }),
    el('span', { class:'st-name' }, 'Cargando…'),
    el('span', { class:'st-chev', html: SVG.chev })
  );
  const previewBtn = el('button', { class:'sound-iconbtn', type:'button', title:'Probar',
    onclick: () => invoke('play_sound', { sound: currentSound, respectMute: false }),
    html: SVG.play
  });
  const uploadBtn = el('button', { class:'sound-iconbtn', type:'button', title:'Subir sonido',
    onclick: async () => {
      try {
        const sel = await elegirRuta('open', {
          multiple:false,
          filters: [{ name:'Audio', extensions:['mp3','ogg','oga','wav','flac','m4a','opus'] }]
        });
        if (!sel) return;
        const path = Array.isArray(sel) ? sel[0] : sel;
        const name = path.split('/').pop().replace(/\.[^.]+$/,'');
        const stored = await invoke('upload_sound', { src: path, name });
        currentSound = stored;
        await refreshSounds();
      } catch(e) { console.error(e); }
    },
    html: SVG.upload
  });

  function soundLabel(id) {
    const s = allSounds.find(x => x.id === id);
    if (s) return s.name;
    if (id && id.startsWith('/')) return id.split('/').pop().replace(/\.[^.]+$/,'');
    return id || '—';
  }
  function refreshTrigger() {
    trigger.querySelector('.st-name').textContent = soundLabel(currentSound);
  }
  async function refreshSounds() {
    let sys = [], usr = [];
    try { sys = await invoke('list_system_sounds'); } catch {}
    try { usr = await invoke('list_user_sounds'); } catch {}
    allSounds = [...sys.map(s=>({...s,kind:'system'})), ...usr.map(s=>({...s,kind:'user'}))];
    refreshTrigger();
  }
  await refreshSounds();

  trigger.addEventListener('click', () => openSoundPicker());
  function openSoundPicker() {
    const list = el('div', { class:'sound-list' });
    const renderItems = () => {
      list.innerHTML = '';
      const sys = allSounds.filter(s=>s.kind==='system');
      const usr = allSounds.filter(s=>s.kind==='user');
      const addGroup = (label, items) => {
        if (!items.length) return;
        list.append(el('div', { class:'sl-group' }, label));
        items.forEach(s => {
          const row = el('div', { class:'sl-item'+(s.id===currentSound?' selected':'') },
            el('div', { class:'sl-name' }, s.name),
            el('button', { class:'sl-play', type:'button', html: SVG.play,
              onclick: e => { e.stopPropagation(); invoke('play_sound', { sound: s.id, respectMute: false }); }
            })
          );
          if (s.kind === 'user') {
            row.append(el('button', { class:'sl-del', type:'button', html: SVG.trash,
              onclick: async e => {
                e.stopPropagation();
                try { await invoke('delete_user_sound', { path: s.id }); } catch {}
                await refreshSounds();
                if (currentSound === s.id) { currentSound = 'alarm-clock-elapsed'; refreshTrigger(); }
                renderItems();
              }
            }));
          }
          row.addEventListener('click', () => {
            currentSound = s.id;
            refreshTrigger();
            closePicker();
          });
          list.append(row);
        });
      };
      addGroup('Sistema', sys);
      addGroup('Mis sonidos', usr);
    };
    renderItems();
    const sub = el('div', { class:'bk-overlay sound-overlay', onclick: e => { if (e.target === sub) closePicker(); } },
      el('div', { class:'bk-dialog sound-picker' },
        el('h3', {}, 'Elegir sonido'),
        list,
        el('div', { class:'btns' },
          el('button', { class:'btn btn-secondary', onclick: () => { invoke('stop_sound'); closePicker(); } }, 'Cerrar')
        )
      )
    );
    document.body.append(sub);
    function closePicker() { invoke('stop_sound'); sub.remove(); }
  }

  const dlg = el('div', { class:'bk-overlay', onclick: e => { if (e.target === dlg) { invoke('stop_sound'); close(); } } },
    el('div', { class:'bk-dialog bk-dialog-wide' },
      el('h3', {}, existing ? 'Editar alarma' : 'Nueva alarma'),
      el('div', { class:'field' },
        el('label', {}, 'Hora'),
        el('div', { class:'wheel-picker wheel-picker-inline' },
          el('div', { class:'wheel-col' }, hourWheel.node, el('div', { class:'wheel-label' }, 'h')),
          el('div', { class:'wheel-sep wheel-sep-sm' }, ':'),
          el('div', { class:'wheel-col' }, minWheel.node, el('div', { class:'wheel-label' }, 'min'))
        )
      ),
      el('div', { class:'field' }, el('label', {}, 'Etiqueta'), labelIn),
      el('div', { class:'field' }, el('label', {}, 'Repetir'), el('div', { class:'dow-row' }, ...dayChips)),
      el('div', { class:'field' },
        el('label', {}, 'Sonido'),
        el('div', { class:'sound-row' }, trigger, previewBtn, uploadBtn)
      ),
      el('div', { class:'btns' },
        el('button', { class:'btn btn-secondary', onclick: () => { invoke('stop_sound'); close(); } }, 'Cancelar'),
        el('button', { class:'btn btn-primary', onclick: save }, 'Guardar')
      )
    )
  );
  document.body.append(dlg);
  function close() { dlg.remove(); }
  function save() {
    invoke('stop_sound');
    const h = hourWheel.value();
    const m = minWheel.value();
    const days = dayChips.filter(c => c.classList.contains('active')).map(c => +c.dataset.d).sort();
    const item = { hour:h, minute:m, label:labelIn.value.trim(), days, enabled:true, lastFired: 0, sound: currentSound };
    if (existing) state.alarms[editIdx] = { ...existing, ...item, enabled: existing.enabled };
    else state.alarms.push(item);
    saveState();
    close();
    renderers.alarms();
    const until = timeUntilAlarm(item);
    if (until) showToast(`Alarma en ${until}`, 'alarm');
  }
}

function timeUntilAlarm(a) {
  if (!a.enabled) return null;
  const now = new Date();
  for (let d = 0; d < 8; d++) {
    const cand = new Date(now);
    cand.setDate(cand.getDate() + d);
    cand.setHours(a.hour, a.minute, 0, 0);
    if (cand <= now) continue;
    const dow = (cand.getDay() + 6) % 7;
    if (a.days && a.days.length && !a.days.includes(dow)) continue;
    const ms = cand - now;
    const totalMin = Math.round(ms / 60000);
    const days = Math.floor(totalMin / 1440);
    const hours = Math.floor((totalMin % 1440) / 60);
    const mins = totalMin % 60;
    const parts = [];
    if (days) parts.push(`${days} día${days>1?'s':''}`);
    if (hours) parts.push(`${hours} h`);
    if (mins && !days) parts.push(`${mins} min`);
    return parts.length ? parts.join(' ') : 'menos de un minuto';
  }
  return null;
}

let toastTimer = null;
function showToast(text, kind = 'info') {
  document.querySelectorAll('.bk-toast').forEach(n => n.remove());
  clearTimeout(toastTimer);
  const icons = {
    alarm: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" width="18" height="18"><path d="M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0"/></svg>',
    info: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" width="18" height="18"><path d="m11.25 11.25.041-.02a.75.75 0 0 1 1.063.852l-.708 2.836a.75.75 0 0 0 1.063.853l.041-.021M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9-3.75h.008v.008H12V8.25Z"/></svg>'
  };
  const t = el('div', { class:`bk-toast bk-toast-${kind}` },
    el('span', { class:'bk-toast-icon', html: icons[kind] || icons.info }),
    el('span', { class:'bk-toast-text' }, text)
  );
  document.body.append(t);
  toastTimer = setTimeout(() => {
    t.classList.add('bk-toast-out');
    setTimeout(() => t.remove(), 250);
  }, 3200);
}

// Alarm scheduler (run every 15s)
function checkAlarms() {
  const now = new Date();
  const hh = now.getHours(), mm = now.getMinutes();
  const dow = (now.getDay() + 6) % 7;
  const dayKey = now.toISOString().slice(0,16);
  let changed = false;
  state.alarms.forEach((a, idx) => {
    if (!a.enabled) return;
    if (a.hour !== hh || a.minute !== mm) return;
    if (a.lastFired === dayKey) return;
    if (a.days && a.days.length && !a.days.includes(dow)) return;
    a.lastFired = dayKey;
    changed = true;
    fireAlarm(a, idx, hh, mm);
    if (!a.days || !a.days.length) a.enabled = false;
  });
  if (changed) { saveState(); if (currentTab === 'alarms') renderers.alarms(); }
}

let alarmRingTimer = null;
function fireAlarm(a, idx, hh, mm) {
  const sound = a.sound || 'alarm-clock-elapsed';
  const label = a.label || 'Alarma';
  const timeStr = `${String(hh).padStart(2,'0')}:${String(mm).padStart(2,'0')}`;

  // Try to bring window to front
  try { tauriWin().setFocus(); } catch {}
  try { tauriWin().show(); } catch {}

  // Show in-app modal
  showAlarmRinging(label, timeStr, sound, idx);

  // System notification (visual only — no sound)
  invoke('notify_alarm', { title: label, body: timeStr });

  // Start sound once, then loop while modal is open
  clearInterval(alarmRingTimer);
  invoke('play_sound', { sound, respectMute: state.settings.respectMute });
  alarmRingTimer = setInterval(() => {
    if (!document.querySelector('.alarm-ringing')) {
      clearInterval(alarmRingTimer);
      invoke('stop_sound');
      return;
    }
    invoke('play_sound', { sound, respectMute: state.settings.respectMute });
  }, 4500);
  // Auto-stop after loopMaxMin
  setTimeout(() => {
    const node = document.querySelector('.alarm-ringing');
    if (node) { invoke('stop_sound'); clearInterval(alarmRingTimer); node.remove(); }
  }, (state.settings.loopMaxMin || 5) * 60 * 1000);
}

function showAlarmRinging(label, timeStr, sound, idx) {
  // If one is already open, dismiss it first
  document.querySelectorAll('.alarm-ringing').forEach(n => n.remove());

  const stopAll = () => {
    invoke('stop_sound');
    clearInterval(alarmRingTimer);
    overlay.remove();
  };
  const snooze = () => {
    stopAll();
    const a = state.alarms[idx];
    if (!a) return;
    // Add a one-shot 5 min snooze: clone alarm semantics by setting lastFired to '' and bumping time? Simpler: schedule a setTimeout.
    setTimeout(() => fireAlarm({ ...a, label: `${label} (pospuesta)` }, idx, new Date().getHours(), new Date().getMinutes()), (state.settings.snoozeMin || 5) * 60 * 1000);
  };

  const overlay = el('div', { class:'bk-overlay alarm-ringing', onclick: e => { /* don't close on backdrop */ } },
    el('div', { class:'alarm-ring-card' },
      el('div', { class:'alarm-ring-bell' },
        el('div', { class:'arb-icon', html: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="64" height="64"><path d="M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0M3.124 7.5A8.969 8.969 0 0 1 5.292 3m13.416 0a8.969 8.969 0 0 1 2.168 4.5"/></svg>` })
      ),
      el('div', { class:'alarm-ring-time' }, timeStr),
      el('div', { class:'alarm-ring-label' }, label),
      el('div', { class:'alarm-ring-btns' },
        el('button', { class:'btn btn-secondary btn-lg alarm-ring-btn', onclick: snooze }, 'Posponer 5 min'),
        el('button', { class:'btn btn-primary btn-lg alarm-ring-btn alarm-ring-stop', onclick: stopAll }, 'Detener')
      )
    )
  );
  document.body.append(overlay);
}

// ───────── ADD CITY DIALOG (by country) ─────────
function openAddCity() {
  const search = el('input', { type:'text', placeholder:'Buscar ciudad o país…' });
  const list = el('div', { class:'city-search-list' });
  let selected = null;

  function norm(s) { return s.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g,''); }
  function populate(q='') {
    list.innerHTML = '';
    const ql = norm(q);
    const matches = CITIES.filter(([c,p]) => !ql || norm(c).includes(ql) || norm(p).includes(ql)).slice(0, 80);
    if (!matches.length) {
      list.append(el('div', { class:'city-search-empty' }, 'Sin resultados'));
      return;
    }
    matches.forEach(([city, country, cc, tz]) => {
      const item = el('div', { class:'city-search-item', 'data-tz':tz, 'data-name':city,
        onclick: function() {
          $$('.city-search-item', list).forEach(n => n.classList.remove('selected'));
          this.classList.add('selected');
          selected = { tz, label: city, country };
        },
        ondblclick: () => { selected = { tz, label: city, country }; save(); }
      },
        el('span', { class:'flag' }, flag(cc)),
        el('div', { class:'csi-main' },
          el('div', { class:'csi-name' }, city),
          el('div', { class:'csi-country' }, country)
        ),
        el('div', { class:'csi-tz' }, tzShortLabel(tz))
      );
      list.append(item);
    });
  }
  populate();
  search.addEventListener('input', () => populate(search.value));

  const dlg = el('div', { class:'bk-overlay', onclick: e => { if (e.target === dlg) close(); } },
    el('div', { class:'bk-dialog bk-dialog-wide' },
      el('h3', {}, 'Añadir ciudad'),
      el('div', { class:'field' }, search),
      list,
      el('div', { class:'btns' },
        el('button', { class:'btn btn-secondary', onclick: close }, 'Cancelar'),
        el('button', { class:'btn btn-primary', onclick: save }, 'Añadir')
      )
    )
  );
  document.body.append(dlg);
  requestAnimationFrame(() => search.focus());
  function close() { dlg.remove(); }
  function save() {
    if (!selected) {
      // pick first visible
      const first = list.querySelector('.city-search-item');
      if (!first) return close();
      selected = { tz: first.dataset.tz, label: first.dataset.name };
    }
    state.cities.push({ tz: selected.tz, label: selected.label });
    saveState();
    close();
    renderers.world();
  }
}

function tzShortLabel(tz) {
  try {
    const now = new Date();
    const f = formateador(locale(), { timeZone: tz, hour:'2-digit', minute:'2-digit', hour12:false });
    return f.format(now);
  } catch { return ''; }
}

// ───────── STOPWATCH ─────────
let sw = { running:false, startedAt:0, accum:0, laps:[] };
let swInterval = null;
renderers.stopwatch = () => {
  const page = $('#page');
  page.innerHTML = '';
  if (!sw.laps.length) page.classList.add('page-center');
  else page.classList.remove('page-center');

  page.append(el('div', { class:'h-title page-h-title' }, i18n('page.stopwatch')));
  const disp = el('div', { class:'timer-display', id:'sw-disp' });
  page.append(disp);

  const startBtn = el('button', { class:'btn btn-primary btn-lg btn-wide', onclick: swToggle }, sw.running ? i18n('pause') : (sw.accum > 0 ? i18n('resume') : i18n('start')));
  const lapBtn = el('button', { class:'btn btn-secondary btn-lg', onclick: swLap }, i18n('lap'));
  const resetBtn = el('button', { class:'btn btn-secondary btn-lg', onclick: swReset }, i18n('reset'));
  const controls = (sw.running || sw.accum > 0)
    ? el('div', { class:'timer-controls' }, resetBtn, startBtn, lapBtn)
    : el('div', { class:'timer-controls' }, startBtn);
  page.append(controls);

  if (sw.laps.length) {
    page.append(el('div', { class:'section-header' }, i18n('sec.laps')));
    const list = el('div', { class:'card-list' });
    const lapList = el('div', { class:'lap-list' });
    const times = sw.laps.map(l => l.delta);
    const min = Math.min(...times), max = Math.max(...times);
    sw.laps.slice().reverse().forEach(l => {
      let cls = '';
      if (sw.laps.length > 2) {
        if (l.delta === min) cls = ' fast';
        else if (l.delta === max) cls = ' slow';
      }
      lapList.append(el('div', { class:'lap-row'+cls },
        el('span', {}, `${i18n('lap')} ${l.n}`),
        el('span', {}, fmtTime(l.delta, true))
      ));
    });
    list.append(lapList);
    page.append(list);
  }
  drawSw();
  if (sw.running && !swInterval) swInterval = setInterval(swTick, 31);
};
function swElapsed() { return sw.accum + (sw.running ? (performance.now() - sw.startedAt) : 0); }
function drawSw() {
  const d = $('#sw-disp');
  if (d) d.innerHTML = fmtTimeHTML(swElapsed());
}
function fmtTime(ms, withMs=true) {
  const totalCs = Math.floor(ms / 10);
  const cs = totalCs % 100;
  const totalS = Math.floor(totalCs / 100);
  const s = totalS % 60;
  const totalM = Math.floor(totalS / 60);
  const m = totalM % 60;
  const h = Math.floor(totalM / 60);
  const base = h > 0
    ? `${h}:${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`
    : `${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`;
  return withMs ? `${base}.${String(cs).padStart(2,'0')}` : base;
}
function fmtTimeHTML(ms) {
  const totalCs = Math.floor(ms / 10);
  const cs = totalCs % 100;
  const totalS = Math.floor(totalCs / 100);
  const s = totalS % 60;
  const totalM = Math.floor(totalS / 60);
  const m = totalM % 60;
  const h = Math.floor(totalM / 60);
  const main = h > 0 ? `${h}:${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}` : `${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`;
  return `${main}<span class="ms">.${String(cs).padStart(2,'0')}</span>`;
}
// Fuera de su pestaña el cronómetro no tiene dónde pintar y el tiempo sale de
// `startedAt`, no de contar tics: el intervalo se apaga y lo vuelve a encender
// `renderers.stopwatch`. Antes seguía despertando 32 veces por segundo.
function swTick() {
  if (currentTab !== 'stopwatch') { clearInterval(swInterval); swInterval = null; return; }
  drawSw();
}
function swToggle() {
  if (sw.running) { sw.accum = swElapsed(); sw.running = false; clearInterval(swInterval); swInterval = null; }
  else { sw.startedAt = performance.now(); sw.running = true; }
  renderers.stopwatch();
}
function swReset() { sw = { running:false, startedAt:0, accum:0, laps:[] }; clearInterval(swInterval); swInterval = null; renderers.stopwatch(); }
function swLap() {
  if (!sw.running && sw.accum === 0) return;
  const total = swElapsed();
  const prev = sw.laps.reduce((a,l)=>a+l.delta,0);
  sw.laps.push({ n: sw.laps.length+1, total, delta: total - prev });
  renderers.stopwatch();
}

// ───────── TIMER (countdown) ─────────
let tm = { running:false, expired:false, endsAt:0, remaining:0, total:0 };
let tmInterval = null;
let tmLastActivity = 0;
renderers.timer = () => {
  const page = $('#page');
  page.innerHTML = '';
  page.classList.add('page-center');

  page.append(el('div', { class:'h-title page-h-title' }, i18n('page.timer')));
  if (tm.running || tm.expired || tm.remaining > 0) {
    const disp = el('div', { class:'timer-display', id:'tm-disp' });
    page.append(disp);
    const playPause = el('button', { class:'btn btn-primary btn-lg', onclick: tmToggle }, tm.running ? i18n('pause') : i18n('resume'));
    const cancel = el('button', { class:'btn btn-secondary btn-lg', onclick: tmCancel }, i18n('cancel'));
    page.append(el('div', { class:'timer-controls' }, cancel, playPause));
    drawTm();
    return;
  }

  // wheel picker
  const hWheel = makeWheel(24, tm.lastH ?? 0);
  const mWheel = makeWheel(60, tm.lastM ?? 5);
  const sWheel = makeWheel(60, tm.lastS ?? 0);
  page.append(el('div', { class:'wheel-picker' },
    el('div', { class:'wheel-col' }, hWheel.node, el('div', { class:'wheel-label' }, i18n('hour'))),
    el('div', { class:'wheel-sep' }, ':'),
    el('div', { class:'wheel-col' }, mWheel.node, el('div', { class:'wheel-label' }, i18n('minute'))),
    el('div', { class:'wheel-sep' }, ':'),
    el('div', { class:'wheel-col' }, sWheel.node, el('div', { class:'wheel-label' }, i18n('second')))
  ));
  page.append(el('div', { class:'timer-controls' },
    el('button', { class:'btn btn-primary btn-lg btn-wide', onclick: () => {
      const h = hWheel.value(), m = mWheel.value(), s = sWheel.value();
      const total = ((h*60+m)*60 + s) * 1000;
      if (total <= 0) return;
      tm.lastH = h; tm.lastM = m; tm.lastS = s;
      tm.total = total; tm.remaining = total; tm.endsAt = Date.now() + total; tm.running = true; tm.expired = false;
      clearInterval(tmInterval);
      tmInterval = setInterval(tmTick, 200);
      renderers.timer();
    } }, i18n('start'))
  ));
};

// Vertical scroll wheel picker (with double-click to type)
const WHEEL_ITEM_H = 56;
function makeWheel(count, initial = 0, opts = {}) {
  const compact = opts.compact;
  const itemH = compact ? 44 : WHEEL_ITEM_H;
  const list = el('div', { class:'wheel-list', style:{padding: itemH+'px 0'} });
  for (let i = 0; i < count; i++) {
    const item = el('div', { class:'wheel-item', style:{height:itemH+'px'} }, String(i).padStart(2,'0'));
    list.append(item);
  }
  const editIn = el('input', { class:'wheel-edit', type:'text', inputmode:'numeric', maxlength: String(count-1).length });
  const node = el('div', { class:'wheel'+(compact?' wheel-sm':'') },
    el('div', { class:'wheel-mask wheel-mask-top', style:{height:itemH+'px'} }),
    el('div', { class:'wheel-mask wheel-mask-bot', style:{height:itemH+'px'} }),
    el('div', { class:'wheel-highlight', style:{top:itemH+'px',height:itemH+'px'} }),
    list,
    editIn
  );
  requestAnimationFrame(() => { list.scrollTop = initial * itemH; updateActive(); });

  function getIdx() { return Math.round(list.scrollTop / itemH) % count; }
  function setIdx(i, smooth=true) {
    const clamped = Math.max(0, Math.min(count-1, i));
    list.scrollTo({ top: clamped * itemH, behavior: smooth ? 'smooth' : 'auto' });
  }
  function updateActive() {
    const idx = getIdx();
    const kids = list.children;
    for (let i = 0; i < kids.length; i++) {
      const on = i === idx;
      if (on !== kids[i].classList.contains('active')) kids[i].classList.toggle('active', on);
    }
  }
  let rafId = 0;
  list.addEventListener('scroll', () => {
    if (rafId) return;
    rafId = requestAnimationFrame(() => { updateActive(); rafId = 0; });
  }, { passive: true });
  list.addEventListener('click', e => {
    const r = list.getBoundingClientRect();
    const y = e.clientY - r.top;
    const offset = Math.round((y - r.height/2) / itemH);
    setIdx(getIdx() + offset);
  });

  // Double-click to type a custom number
  function openEdit() {
    editIn.value = String(getIdx()).padStart(2,'0');
    editIn.classList.add('active');
    requestAnimationFrame(() => { editIn.focus(); editIn.select(); });
  }
  function commitEdit() {
    const v = parseInt(editIn.value, 10);
    if (!isNaN(v)) setIdx(Math.max(0, Math.min(count-1, v)), false);
    editIn.classList.remove('active');
  }
  node.addEventListener('dblclick', e => { e.stopPropagation(); openEdit(); });
  editIn.addEventListener('blur', commitEdit);
  editIn.addEventListener('keydown', e => {
    if (e.key === 'Enter') { e.preventDefault(); commitEdit(); editIn.blur(); }
    else if (e.key === 'Escape') { editIn.classList.remove('active'); editIn.blur(); }
  });
  editIn.addEventListener('input', () => {
    editIn.value = editIn.value.replace(/[^\d]/g,'').slice(0, String(count-1).length);
  });

  return {
    node,
    value: () => getIdx(),
    setValue: (v) => setIdx(v, false)
  };
}
function tmRemaining() {
  if (tm.expired) return tm.endsAt - Date.now();
  return tm.running ? Math.max(0, tm.endsAt - Date.now()) : tm.remaining;
}
function publishTimerActivity(force=false) {
  if (!tm.running && !tm.expired && tm.remaining <= 0) {
    invoke('bookos_activity_close', { appId:'com.bookos.clock' }).catch(() => {});
    return;
  }
  const now = Date.now();
  if (!force && now - tmLastActivity < 900) return;
  tmLastActivity = now;
  invoke('bookos_activity_publish', { appId:'com.bookos.clock', kind:'timer', state:{
    activo: tm.running || tm.expired, pausado: !tm.running && !tm.expired,
    titulo: tm.expired ? 'Tiempo cumplido' : 'Temporizador',
    subtitulo: tm.expired ? 'Cuenta atrás finalizada' : '',
    restante_ms: Math.round(tmRemaining()), duracion_ms: tm.total,
  }}).catch(() => {});
}
function drawTm() {
  const d = $('#tm-disp');
  if (d) d.innerHTML = fmtTimeHTML(tmRemaining());
}
function tmTick() {
  drawTm();
  publishTimerActivity();
  if (tm.running && Date.now() >= tm.endsAt) {
    tm.running = false; tm.expired = true; tm.remaining = 0;
    invoke('notify_alarm', { title: 'Cuenta atrás', body: '¡Tiempo!' });
    invoke('play_sound', { sound: state.settings.timerSound, respectMute: state.settings.respectMute });
    renderers.timer();
    publishTimerActivity(true);
  }
}
function tmToggle() {
  if (tm.expired) return;
  if (tm.running) { tm.remaining = tmRemaining(); tm.running = false; clearInterval(tmInterval); }
  else { tm.endsAt = Date.now() + tm.remaining; tm.running = true; tmInterval = setInterval(tmTick, 200); }
  renderers.timer();
  publishTimerActivity(true);
}
function tmSnooze() {
  invoke('stop_sound').catch(() => {});
  tm.expired = false; tm.running = true; tm.remaining = 5 * 60 * 1000;
  tm.total = tm.remaining; tm.endsAt = Date.now() + tm.remaining;
  clearInterval(tmInterval); tmInterval = setInterval(tmTick, 200);
  renderers.timer(); publishTimerActivity(true);
}
function tmCancel() {
  tm = { running:false, expired:false, endsAt:0, remaining:0, total:0 };
  clearInterval(tmInterval); invoke('stop_sound').catch(() => {});
  invoke('bookos_activity_close', { appId:'com.bookos.clock' }).catch(() => {});
  renderers.timer();
}

window.__TAURI__.event.listen('bookos://activity-action', ({payload}) => {
  if (payload?.action === 'pause' && tm.running) tmToggle();
  else if (payload?.action === 'resume' && !tm.running && !tm.expired) tmToggle();
  else if (payload?.action === 'snooze' && tm.expired) tmSnooze();
  else if (payload?.action === 'stop') tmCancel();
});

// ───────── FULLSCREEN ─────────
let fsHotzone = null;
async function toggleFullscreen() {
  isFullscreen = !isFullscreen;
  const mc = $('#mc');
  const page = $('#page');
  // Fade out current content first
  page.classList.add('fs-morph-out');
  await new Promise(r => setTimeout(r, 160));
  try { await tauriWin().setFullscreen(isFullscreen); } catch {}
  mc.classList.toggle('fullscreen-clock', isFullscreen);
  mc.classList.toggle('windowed', !isFullscreen);
  _swapping = false;
  page.classList.remove('fs-morph-out');
  if (isFullscreen) {
    // Fullscreen opens on the clock; swiping then pages through the other tabs
    currentTab = 'clock';
    $$('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.tab === 'clock'));
    renderFullscreen();
    setupFsChrome();
  } else {
    teardownFsChrome();
    renderers[currentTab]();
  }
}
function renderFullscreen() {
  const page = $('#page');
  page.classList.remove('page-center','page-top','slide-in-l','slide-in-r','slide-out-l','slide-out-r');
  page.classList.add('page-clock');
  page.innerHTML = '';
  page.append(el('div', { class:'hero-clock' },
    el('div', { class:'hero-time', id:'hero-time' }),
    el('div', { class:'hero-date', id:'hero-date' })
  ));
  tickWorld();
}
function setupFsChrome() {
  const mc = $('#mc');
  const titlebar = $('.titlebar');
  if (fsHotzone) fsHotzone.remove();
  fsHotzone = el('div', { class:'fs-hotzone' });
  document.body.append(fsHotzone);
  const show = () => mc.classList.add('show-chrome');
  const hide = () => mc.classList.remove('show-chrome');
  fsHotzone.addEventListener('mouseenter', show);
  // Por propiedad y no con addEventListener: la barra de título sobrevive a la
  // pantalla completa y cada entrada le dejaba otro par de oyentes para siempre.
  titlebar.onmouseenter = show;
  titlebar.onmouseleave = hide;
}
function teardownFsChrome() {
  const mc = $('#mc');
  mc.classList.remove('show-chrome');
  if (fsHotzone) { fsHotzone.remove(); fsHotzone = null; }
}

// ───────── SETTINGS ─────────
renderers.settings = () => {
  const page = $('#page');
  page.innerHTML = '';
  page.classList.remove('page-center','page-clock');
  page.classList.add('page-top');

  const s = state.settings;
  page.append(el('div', { class:'section-row', style:{margin:'14px 0 18px',width:'100%'} },
    el('div', { class:'h-title' }, i18n('settings'))
  ));

  // Helpers
  const groupHeader = (label) => el('div', { class:'section-header' }, label);
  const row = (title, sub, control) => el('div', { class:'row' },
    el('div', { class:'row-main' },
      el('div', { class:'row-title' }, title),
      sub ? el('div', { class:'row-sub' }, sub) : null
    ),
    control
  );
  const toggle = (key) => {
    const t = el('div', { class:'toggle'+(s[key]?' active':'') });
    t.addEventListener('click', () => {
      s[key] = !s[key];
      t.classList.toggle('active', s[key]);
      saveState();
      if (key === 'showNavIcons') applyNavIcons();
    });
    return t;
  };
  const numberStepper = (key, min, max, step=1, unit='') => {
    const val = el('span', { class:'stepper-val' }, `${s[key]}${unit?' '+unit:''}`);
    const minus = el('button', { class:'stepper-btn', onclick: () => { s[key] = Math.max(min, s[key]-step); val.textContent = `${s[key]}${unit?' '+unit:''}`; saveState(); } }, '−');
    const plus = el('button', { class:'stepper-btn', onclick: () => { s[key] = Math.min(max, s[key]+step); val.textContent = `${s[key]}${unit?' '+unit:''}`; saveState(); } }, '+');
    return el('div', { class:'stepper' }, minus, val, plus);
  };

  // Group: Sonido y alarmas
  page.append(groupHeader(i18n('sec.sound')));
  const soundTrigger = el('button', { class:'sound-trigger sound-trigger-row', type:'button' },
    el('span', { class:'st-icon', html: SVG.note }),
    el('span', { class:'st-name' }, 'Cargando…'),
    el('span', { class:'st-chev', html: SVG.chev })
  );
  (async () => {
    let sys = [], usr = [];
    try { sys = await invoke('list_system_sounds'); } catch {}
    try { usr = await invoke('list_user_sounds'); } catch {}
    const all = [...sys, ...usr];
    const cur = all.find(x => x.id === s.defaultSound);
    soundTrigger.querySelector('.st-name').textContent = cur ? cur.name : (s.defaultSound.startsWith('/') ? s.defaultSound.split('/').pop() : s.defaultSound);
  })();
  soundTrigger.addEventListener('click', () => openSettingsSoundPicker('defaultSound', soundTrigger));

  const timerSoundTrigger = el('button', { class:'sound-trigger sound-trigger-row', type:'button' },
    el('span', { class:'st-icon', html: SVG.note }),
    el('span', { class:'st-name' }, 'Cargando…'),
    el('span', { class:'st-chev', html: SVG.chev })
  );
  (async () => {
    let sys = [], usr = [];
    try { sys = await invoke('list_system_sounds'); } catch {}
    try { usr = await invoke('list_user_sounds'); } catch {}
    const all = [...sys, ...usr];
    const cur = all.find(x => x.id === s.timerSound);
    timerSoundTrigger.querySelector('.st-name').textContent = cur ? cur.name : (s.timerSound.startsWith('/') ? s.timerSound.split('/').pop() : s.timerSound);
  })();
  timerSoundTrigger.addEventListener('click', () => openSettingsSoundPicker('timerSound', timerSoundTrigger));

  page.append(el('div', { class:'card-list' },
    row('Sonido de alarma por defecto', 'Se usa en nuevas alarmas', soundTrigger),
    row('Sonido de cuenta atrás', 'Cuando acaba el temporizador', timerSoundTrigger),
    row('Respetar silencio del sistema', 'No sonar si el audio está silenciado', toggle('respectMute')),
    row('Posponer (snooze)', 'Minutos al pulsar "Posponer"', numberStepper('snoozeMin', 1, 30, 1, 'min')),
    row('Duración máxima del bucle', 'La alarma se detiene sola tras X minutos', numberStepper('loopMaxMin', 1, 30, 1, 'min'))
  ));

  // Group: Apariencia
  page.append(groupHeader(i18n('sec.appearance')));
  const themeSel = el('select', { class:'mini-select' },
    el('option', { value:'auto' }, i18n('theme.auto')),
    el('option', { value:'light' }, i18n('theme.light')),
    el('option', { value:'dark' }, i18n('theme.dark')),
  );
  themeSel.value = state.theme || 'auto';
  themeSel.addEventListener('change', () => {
    state.theme = themeSel.value;
    saveState();
    applyTheme();
  });
  page.append(el('div', { class:'card-list' },
    row(i18n('theme'), i18n('theme.ds'), themeSel),
    row('Formato 24 horas', '13:45 en lugar de 1:45 PM', toggle('format24')),
    row('Mostrar segundos en Reloj', 'Segundero junto a la hora', toggle('showSeconds')),
    row('Iconos en la navegación', 'Alterna entre iconos con nombre y solo texto', toggle('showNavIcons'))
  ));

};

function themeLabel() {
  return state.theme === 'light' ? 'Claro' : state.theme === 'dark' ? 'Oscuro' : 'Auto';
}

function openSettingsSoundPicker(key, triggerEl) {
  const list = el('div', { class:'sound-list' });
  let allSounds = [];
  const renderItems = () => {
    list.innerHTML = '';
    const sys = allSounds.filter(s=>s.kind==='system');
    const usr = allSounds.filter(s=>s.kind==='user');
    const addGroup = (label, items) => {
      if (!items.length) return;
      list.append(el('div', { class:'sl-group' }, label));
      items.forEach(s => {
        const row = el('div', { class:'sl-item'+(s.id===state.settings[key]?' selected':'') },
          el('div', { class:'sl-name' }, s.name),
          el('button', { class:'sl-play', type:'button', html: SVG.play,
            onclick: e => { e.stopPropagation(); invoke('play_sound', { sound: s.id, respectMute: false }); }
          })
        );
        if (s.kind === 'user') {
          row.append(el('button', { class:'sl-del', type:'button', html: SVG.trash,
            onclick: async e => {
              e.stopPropagation();
              try { await invoke('delete_user_sound', { path: s.id }); } catch {}
              await refresh();
              if (state.settings[key] === s.id) { state.settings[key] = 'alarm-clock-elapsed'; saveState(); }
              renderItems();
            }
          }));
        }
        row.addEventListener('click', () => {
          state.settings[key] = s.id;
          saveState();
          triggerEl.querySelector('.st-name').textContent = s.name;
          invoke('stop_sound');
          overlay.remove();
        });
        list.append(row);
      });
    };
    addGroup('Sistema', sys);
    addGroup('Mis sonidos', usr);
  };
  const refresh = async () => {
    let sys = [], usr = [];
    try { sys = await invoke('list_system_sounds'); } catch {}
    try { usr = await invoke('list_user_sounds'); } catch {}
    allSounds = [...sys.map(s=>({...s,kind:'system'})), ...usr.map(s=>({...s,kind:'user'}))];
    renderItems();
  };
  const uploadBtn = el('button', { class:'btn btn-secondary btn-sm', type:'button',
    onclick: async () => {
      try {
        const sel = await elegirRuta('open', {
          multiple:false,
          filters: [{ name:'Audio', extensions:['mp3','ogg','oga','wav','flac','m4a','opus'] }]
        });
        if (!sel) return;
        const path = Array.isArray(sel) ? sel[0] : sel;
        const name = path.split('/').pop().replace(/\.[^.]+$/,'');
        const stored = await invoke('upload_sound', { src: path, name });
        state.settings[key] = stored;
        saveState();
        await refresh();
      } catch(e) { console.error(e); }
    }
  }, 'Subir sonido…');
  const overlay = el('div', { class:'bk-overlay sound-overlay', onclick: e => { if (e.target === overlay) { invoke('stop_sound'); overlay.remove(); } } },
    el('div', { class:'bk-dialog sound-picker' },
      el('h3', {}, 'Elegir sonido'),
      list,
      el('div', { class:'btns' },
        uploadBtn,
        el('button', { class:'btn btn-secondary', onclick: () => { invoke('stop_sound'); overlay.remove(); } }, 'Cerrar')
      )
    )
  );
  document.body.append(overlay);
  refresh();
}

// ───────── GESTURES ─────────
function navAdj(d) {
  const i = TABS.indexOf(currentTab);
  const ni = i + d;
  if (ni < 0 || ni >= TABS.length) return;
  setTab(TABS[ni], d);
}
function setupGestures() {
  const wrap = $('#page-wrap');

  // Touchpad: horizontal wheel deltaX. Debounced — fire once per swipe.
  let wheelAccum = 0;
  let wheelLock = false;
  let wheelTimer = null;
  wrap.addEventListener('wheel', e => {
    // Only act on dominant horizontal scroll
    if (Math.abs(e.deltaX) < Math.abs(e.deltaY) * 1.3) return;
    e.preventDefault();
    if (wheelLock) return;
    wheelAccum += e.deltaX;
    clearTimeout(wheelTimer);
    wheelTimer = setTimeout(() => { wheelAccum = 0; }, 180);
    if (Math.abs(wheelAccum) > 60) {
      navAdj(wheelAccum > 0 ? 1 : -1);
      wheelLock = true;
      wheelAccum = 0;
      setTimeout(() => { wheelLock = false; }, 420);
    }
  }, { passive: false });

  // Touch swipe
  let tx = 0, ty = 0, tracking = false;
  wrap.addEventListener('touchstart', e => {
    if (e.touches.length !== 1) return;
    tx = e.touches[0].clientX; ty = e.touches[0].clientY; tracking = true;
  }, { passive: true });
  wrap.addEventListener('touchend', e => {
    if (!tracking) return;
    tracking = false;
    const t = e.changedTouches[0];
    const dx = t.clientX - tx, dy = t.clientY - ty;
    if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.4) {
      navAdj(dx < 0 ? 1 : -1);
    }
  }, { passive: true });

  // Keyboard arrows for accessibility
  document.addEventListener('keydown', e => {
    if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT') return;
    if (document.querySelector('.bk-overlay')) return;
    if (e.key === 'ArrowRight') navAdj(1);
    else if (e.key === 'ArrowLeft') navAdj(-1);
  });
}

// ───────── HARDEN ─────────
function harden() {
  // Disable context menu (right-click web menu)
  window.addEventListener('contextmenu', e => e.preventDefault());
  // Disable drag (images, links)
  window.addEventListener('dragstart', e => e.preventDefault());
  // Disable zoom: ctrl+wheel, ctrl/cmd +/-/0, pinch
  window.addEventListener('wheel', e => {
    if (e.ctrlKey || e.metaKey) { e.preventDefault(); }
  }, { passive: false });
  window.addEventListener('keydown', e => {
    if (!(e.ctrlKey || e.metaKey)) return;
    const k = e.key;
    // Block zoom keys (incl. numpad +/-)
    if (k === '+' || k === '-' || k === '=' || k === '0' || k === '_' ||
        e.code === 'NumpadAdd' || e.code === 'NumpadSubtract' || e.code === 'Equal' || e.code === 'Minus' || e.code === 'Digit0') {
      e.preventDefault();
    }
  }, true);
  // Block touch pinch-zoom
  let lastTouchEnd = 0;
  document.addEventListener('touchend', e => {
    const now = Date.now();
    if (now - lastTouchEnd <= 300) e.preventDefault();
    lastTouchEnd = now;
  }, { passive: false });
  document.addEventListener('gesturestart', e => e.preventDefault());
}

// ───────── BOOT ─────────
async function boot() {
  harden();
  await loadState();
  await applyTheme();

  // titlebar buttons
  $('#minimize').onclick = () => tauriWin().minimize();
  $('#maximize').onclick = () => tauriWin().toggleMaximize();
  $('#close').onclick = () => tauriWin().close();
  $('#fullscreen-btn').onclick = toggleFullscreen;
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && isFullscreen) toggleFullscreen();
    else if (e.key === 'F11') { e.preventDefault(); toggleFullscreen(); }
  });

  // nav
  $$('.nav-btn').forEach(b => b.addEventListener('click', () => setTab(b.dataset.tab)));

  // gestures: swipe horizontal on touchpad (wheel deltaX) + touch
  setupGestures();

  // ticks
  // Un reloj que se repinta cada segundo con la ventana oculta no lo ve nadie.
  // Al volver se refresca de golpe, así que no se nota ningún salto.
  setInterval(() => {
    if (document.hidden) return;
    if (currentTab === 'clock' || currentTab === 'world' || isFullscreen) tickWorld();
  }, 1000);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) tickWorld(); });
  setInterval(checkAlarms, 15000);
  setTimeout(checkAlarms, 1500);

  // react to system theme changes
  if (window.matchMedia) {
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
      if (state.theme === 'auto') applyTheme();
    });
  }

  setTabInitial('clock');
}
boot();
