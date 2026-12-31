'use strict';

const $ = selector => document.querySelector(selector);
const app = $('#app'), modal = $('#modal');
const embedded = $('#snapshot').textContent.trim();
const personal = embedded.startsWith('{') ? JSON.parse(embedded) : null;
const demo = demoData();
const native = window.__TAURI__?.core;
let source = native ? {root:'',repos:[],phase:'empty'} : personal || demo;
let scanCancelled=false;
let startingDesktop=!!native, scanning = false, scanError = '', smoke = false;
let windowChrome = '', maximized = false;
const waiting = () => source.phase==='names' || source.phase==='local';
let lang = 'de', view = 'all', query = '', sort = '', direction = 1, tab = 'overview';
let active = 0, selected = new Set(), favorites = new Set(), page = '';
const narrow = matchMedia('(max-width: 1080px)');
const small = matchMedia('(max-width: 735px)');
const mac = /Mac|iPhone|iPad/.test(navigator.platform);
const key = mac ? '⌘' : 'Ctrl + ';
const TR = (de, en) => lang === 'de' ? de : en;
const escape = text => String(text ?? '').replace(/[&<>"']/g,
  ch => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[ch]));
const paths = {
  back: 'M20 12H4m7-7-7 7 7 7',
  settings: 'M4 6h6m4 0h6M4 12h10m4 0h2M4 18h2m4 0h10M10 4v4m8 2v4M6 16v4',
  code: 'm8 7-5 5 5 5M16 7l5 5-5 5M14 4l-4 16',
  plus: 'M12 5v14M5 12h14', minus: 'M5 12h14',
  maximize: 'M5 5h14v14H5z', restore: 'M3 8h13v13H3zM8 5V3h13v13h-2',
  refresh: 'M20 6v5h-5M4 18v-5h5M5 8a8 8 0 0 1 15 3M4 13a8 8 0 0 0 15 3',
  repo: 'M6 3h13v14H6a3 3 0 0 0 0 6h13v-3 M3 20V6a3 3 0 0 1 3-3 M8 7h6 M8 10h3',
  folder: 'M3 19V5a1 1 0 0 1 1-1h5l2 3h9a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1ZM3 10h18',
  branch: 'M6 3v12 M6 21a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM18 9a3 3 0 1 0 0-6 3 3 0 1 0 0 6ZM18 9c0 6-9 2-11 6',
  git: 'M5 19c-3-3-4-7-2-11l-.2-4 4 1.5a15 15 0 0 1 10.4 0L21 4l-.2 4c2.4 5-.5 9.5-5.8 10 .8.6 1 1.6 1 3M8 21c0-1 .2-2.5 1-3a8 8 0 0 1-4-1M8 20c-4 1-4-3-6-3',
  search: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14Zm5-2 6 6',
  panel: 'M4 3h16q2 0 2 2v14q0 2-2 2H4q-2 0-2-2V5q0-2 2-2Zm11 0v18',
  sidebar: 'M4 3h16q2 0 2 2v14q0 2-2 2H4q-2 0-2-2V5q0-2 2-2Zm5 0v18',
  grid: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  star: 'm12 2 3 6.5 7 .9-5.1 5 .9 7-5.8-3.3-6.1 3.3 1-7-5-5 7-.9Z',
  file: 'M5 2h9l5 5v15H5zM14 2v6h5M9 12h6M9 16h4',
  edit: 'M13 4H5a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h13q2 0 2-2v-7M10 11l9-9 3 3-9 9-4 1z',
  alert: 'm10.5 4-9 15q-.5 1.5 1.5 1.5h18q2 0 1.5-1.5l-9-15q-1.5-2.5-3 0ZM12 10v4m0 3h.01',
  box: 'M3 4h18v5H3zM5 9v11h14V9M10 13h4',
  x: 'M6 6l12 12M6 18 18 6',
  help: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Zm-3-13a3 3 0 1 1 5 2l-2 2v1m0 3h.01',
  info: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Zm0-6v-5m0-4h.01',
  moon: 'M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10Z',
  sun: 'M12 17a5 5 0 1 0 0-10 5 5 0 1 0 0 10Zm0-15v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1',
  check: 'm5 12 4 4L19 6',
  circle: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Zm-4-10 3 3 5-6',
  up: 'M12 20V4m-6 6 6-6 6 6', down: 'M12 4v16m-6-6 6 6 6-6',
  chevron: 'm7 10 5 5 5-5', next: 'm9 6 6 6-6 6',
  cloud: 'M7 18h-1a4 4 0 1 1 1-8 6 6 0 0 1 12-1 4.5 4.5 0 1 1 0 9h-2M12 21V12m-3 3 3-3 3 3',
  compact: 'M4 4h16M4 9h16M4 14h16M4 19h16',
  normal: 'M4 5h16M4 12h16M4 19h16',
  command: 'M9 9H6a3 3 0 1 1 3-3v12a3 3 0 1 1-3-3h12a3 3 0 1 1-3 3V6a3 3 0 1 1 3 3z',
  clock: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM12 6v6l4 2',
  globe: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM2 12h20M12 2c-6 5-6 15 0 20 6-5 6-15 0-20Z',
  commit: 'M2 12h5m10 0h5M12 17a5 5 0 1 0 0-10 5 5 0 1 0 0 10Z',
  eye: 'M2 12Q12-4 22 12 12 28 2 12ZM12 15a3 3 0 1 0 0-6 3 3 0 1 0 0 6Z',
};
function icon(name, size = 17) {
  return `<svg class="icon ${name}" viewBox="0 0 24 24" width="${size}" height="${size}" aria-hidden="true"><path d="${paths[name]}"/></svg>`;
}
const logo = '<img width="34" height="34" alt="" src="icon.png">';
function button(id, image, name, compact = false, extra = '') {
  return `<button data-action="${id}" title="${name}" aria-label="${name}" class="${compact ? 'square' : ''} ${extra}">${icon(image)}${compact ? '' : name}</button>`;
}

const current = () => source.repos[active];
const count = r => r.modified + r.deleted + r.untracked + r.conflicts;
const edited = r => Boolean(count(r) || r.operation || r.modules);
const github = r => r.remotes.filter(m => m.public);
const when = () => source.demo ? TR('Demodaten', 'Sample data') :
  new Date(source.time).toLocaleString(lang, {dateStyle:'short', timeStyle:'short'});
function categories() {
  return [
    ['all', 'grid', TR('Alle Repositories','All repositories'), () => true],
    ['local','edit', TR('Änderungen','Changes'), r=>edited(r) || (native && r.stashes)],
    ...(native?[['since','clock',TR('Seit Start','Since start'),r=>changedNames.has(r.name)]]:[]),
    ['conflict','alert', TR('Konflikte','Conflicts'), r => r.conflicts],
    ['stash','box', 'Stashes', r => r.stashes],
    ['errors','info', TR('Prüfprobleme','Inspection issues'), r => r.access],
    ['public','git', TR('Mit GitHub','On GitHub'), r => github(r).length],
    ['publish','cloud', TR('Ausstehend','Pending'), r => r.publish],
    ['same','circle', TR('Inhalt gleich','Same content'), r => github(r).length && github(r).every(m => m.equal)],
  ];
}
function match(r) {
  const norm = s => s.normalize('NFC').toLowerCase();
  const text = norm(r.name + ' ' + r.branch);
  return norm(query).trim().split(/\s+/).every(word => text.includes(word));
}
function visible() {
  const test = categories().find(c => c[0] === view)[3];
  const rows = source.repos.map((r,i) => i).filter(i => test(source.repos[i]) && match(source.repos[i]));
  const val = r => {
    if (sort==='local') return count(r);
    if (sort==='priority') return priority(r);
    if (sort==='date') return dateOf(r);
    if (sort==='outgoing') return outgoing(r);
    if (sort==='sync' || sort==='github') {
      const m = r.remotes.find(m => sort==='github'?m.public:m.sync);
      if (!m || m.error || m.missing || r.unknown) return -Infinity;
      return m.public && m.equal ? 0 : m.ahead-m.behind;
    }
    return r[sort];
  };
  if (sort) {
    const collator = new Intl.Collator(lang, {numeric:true, sensitivity:'base'});
    rows.sort((a,b) => {
      const left = val(source.repos[a]), right = val(source.repos[b]);
      return direction * (typeof left==='number' ? (left===right?0:left-right) : collator.compare(left,right));
    });
  }
  return rows;
}
function windowControls() {
  if (windowChrome==='windows') return '<div class="caption-space" data-tauri-drag-region></div>';
  if (windowChrome!=='linux') return '';
  const label=maximized?TR('Wiederherstellen','Restore'):TR('Maximieren','Maximize');
  return `<div class="window-controls" role="group" aria-label="${TR('Fenstersteuerung','Window controls')}">
    <button type="button" data-window="minimize" aria-label="${TR('Minimieren','Minimize')}" title="${TR('Minimieren','Minimize')}">${icon('minus',15)}</button>
    <button type="button" data-window="toggleMaximize" aria-label="${label}" title="${label}">${icon(maximized?'restore':'maximize',15)}</button>
    <button type="button" data-window="close" aria-label="${TR('Fenster schließen','Close window')}" title="${TR('Fenster schließen','Close window')}">${icon('x',15)}</button>
  </div>`;
}
async function updateMaximized() {
  maximized=await window.__TAURI__.window.getCurrentWindow().isMaximized();
  const control=$('[data-window="toggleMaximize"]');
  if (control) {
    const label=maximized?TR('Wiederherstellen','Restore'):TR('Maximieren','Maximize');
    control.title=label;
    control.setAttribute('aria-label',label);
    control.innerHTML=icon(maximized?'restore':'maximize',15);
  }
}
function updateCaptionTheme() {
  if (windowChrome==='windows') {
    const style=getComputedStyle(document.body);
    const colors=['--bg','--label','--hover'].map(token=>parseInt(style.getPropertyValue(token).trim().slice(1),16));
    native.invoke('set_caption_theme',{dark:document.body.classList.contains('dark'),colors,german:lang==='de'}).catch(console.error);
  }
}
function bindLinuxWindowDrag() {
  const chrome=window.__TAURI__.window.getCurrentWindow();
  let start;
  document.addEventListener('mousedown',e=>{
    if (e.button!==0 || !e.target.hasAttribute('data-tauri-drag-region')) return;
    // Ein sofortiger Systemdrag verschluckt unter WebKitGTK den ersten
    // Klick. Erst beim Ziehen an den Fenstermanager abgeben.
    e.preventDefault();
    e.stopPropagation();
    if (e.detail===2) {
      start=null;
      chrome.toggleMaximize().catch(console.error);
    } else start=[e.clientX,e.clientY];
  },true);
  document.addEventListener('mousemove',e=>{
    if (!start || !(e.buttons&1) || Math.hypot(e.clientX-start[0],e.clientY-start[1])<4) return;
    start=null;
    chrome.startDragging().catch(console.error);
  });
  window.addEventListener('mouseup',()=>{ start=null; });
  window.addEventListener('blur',()=>{ start=null; });
}
function header() {
  $('#top').innerHTML = `
    <div class="brand" data-tauri-drag-region>${logo}<strong>Gitmaster Flash</strong></div>
    ${windowChrome==='linux'||windowChrome==='windows'?'<div class="window-drag" data-tauri-drag-region></div>':''}
    <div class="tools" data-tauri-drag-region>
      ${button('sidebar','sidebar',TR('Navigation umschalten','Toggle navigation'),true)}
      ${native?folderBar():`<button data-action="source" class="location" title="${TR('Datenquelle','Data source')}">${icon('folder')}<span>${escape(source.root)}</span>${icon('chevron',14)}</button>`}
      <label class="search">${icon('search')}<input type="search" autocomplete="off" placeholder="${TR('Repo oder Branch suchen','Search repo or branch')}" aria-label="${TR('Suchen','Search')}" value="${escape(query)}"><kbd>${key}F</kbd></label>
      <button data-action="actions" class="palette" aria-label="${TR('Aktionen','Actions')}">${icon('command',15)}<span>${TR('Aktionen','Actions')}</span><kbd>${key}K</kbd></button>
      ${button('theme',document.body.classList.contains('dark')?'sun':'moon',TR('Farbschema wechseln','Toggle theme'),true)}
      ${button('inspector','panel',TR('Details umschalten','Toggle details'),true)}
    </div>${windowControls()}`;
  if (native) bindFolderTabs();
}
function sidebar() {
  const nav = categories().map(([id, image, name, test]) => {
    const n = source.repos.filter(test).length;
    return (id === 'public' ? '<h3>GitHub</h3>' : '') +
      `<button data-action="view" data-id="${id}" aria-pressed="${view===id}">
      ${icon(image)}<span>${name}</span><b>${n}</b></button>`;
  }).join('');
  $('#sidebar').innerHTML = `
    <nav><h3>${TR('Arbeitsbereich','Workspace')}</h3>${nav}
    <h3>${TR('Favoriten','Favorites')}</h3>
    ${[...favorites].map(i => `<button data-action="jump" data-id="${i}" title="${escape(source.repos[i].name)}">${icon('star',15)}<span>${escape(source.repos[i].name)}</span></button>`).join('')
      || `<p>${TR('Markiere Repos im Detailbereich mit dem Stern.','Star repositories in the details panel.')}</p>`}
    </nav>
    <div class="sidefoot">
      ${native?`<button data-action="inventory" ${scanning||source.phase!=='complete'?'disabled':''}>${icon('panel')}${TR('Rechnervergleich','Compare scans')}</button>`:''}
      ${native?`<button data-action="log">${icon('clock')}${TR('Protokoll','Activity')}<kbd>${key}J</kbd></button>`:''}
      ${native?`<button data-action="updates">${icon('cloud')}<span>${updateLabel()}</span></button>`:''}
      <button data-action="lang">${icon('globe')}${TR('Sprache','Language')}<b>${lang.toUpperCase()}</b></button>
      <button data-action="help">${icon('help')}${TR('Hilfe & Tastatur','Help & shortcuts')}<kbd>?</kbd></button>
    </div>`;
}

// Inhalt und Historie getrennt behandeln. Ein Repository mit anderer
// Veröffentlichungshistorie kann denselben Dateiinhalt haben.
function badge(r, list, verbose = false) {
  function tag(label, tone, shape, tip = label) {
    return `<span class="badge ${tone}" title="${escape(tip)}">${shape ? icon(shape,14) : ''}${label===''? `<span class="sr-only">${escape(tip)}</span>`:escape(label)}</span>`;
  }
  if (waiting()) return tag('…','dim','',TR('Wird geprüft','Checking'));
  if (!list.length && r.access && !r.remotes.length) return tag('?','red','info',TR('Prüfung fehlgeschlagen','Check failed'));
  if (!list.length) return tag('—','dim','',TR('Kein Ziel','No target'));
  if (r.unknown || list.some(m=>m.error)) return tag(TR('Prüfen','Review'),'red','alert');
  if (list.length !== 1) return tag(TR('Mehrere','Multiple'),'orange','alert');
  const m = list[0];
  if (r.namedBranch===false) return tag('—','dim','',TR('Kein vergleichbarer Branch','No comparable branch'));
  if (m.missing) return tag(TR('Fehlt','Missing'),'orange','info');
  if (m.public && m.equal) return tag(verbose ? TR('Inhalt gleich','Same content') : TR('Gleich','Same'), 'green','check',
    m.history ? TR('Gleiche Dateien, andere Historie','Same files, different history') : TR('Gleiche Dateien','Same files'));
  if (m.behind && m.ahead) return tag('↑'+m.ahead+' ↓'+m.behind,'orange','',TR('Historien verzweigt','Divergent histories'));
  if (m.ahead || m.behind) {
    const hint = m.ahead ? TR('voraus','ahead') : TR('zurück','behind');
    const title = (m.ahead || m.behind)+' '+hint;
    return tag(verbose ? title : m.ahead || m.behind, m.ahead?'accent':'orange', m.ahead?'up':'down',title);
  }
  if (m.public) return tag(m.different ? TR('Ungleich','Different') : '?','orange','info');
  return tag(verbose ? TR('Synchron','In sync') : '','green','circle',TR('Synchron','In sync'));
}
function state(r) {
  if (source.phase==='names') return ['dim',TR('Wird gelesen…','Reading…'),'clock'];
  if (r.unknown) return ['red',TR('Unbekannt','Unknown'),'info'];
  if (r.conflicts) return ['red',r.conflicts+' '+(r.conflicts===1?TR('Konflikt','conflict'):TR('Konflikte','conflicts')),'alert'];
  if (r.operation) return ['orange',r.operation,'clock'];
  if (count(r)) return ['orange',count(r)+' '+TR('geändert','changed'),''];
  if (r.modules) return ['orange',TR('Submodule','Submodules'),'info'];
  return ['green',TR('Sauber','Clean'),''];
}
function localStatus(r) {
  const [tone,label,image] = state(r);
  return `<span class="local ${tone}">${image?icon(image,14):'<i></i>'}${escape(label)}</span>`;
}
function heading(rows) {
  const title = categories().find(c => c[0]===view)[2];
  const pending = view === 'publish';
  $('#heading').innerHTML = `<div class="title"><h1>${view==='publish'?'GitHub · ':''}${title}</h1>
    <span class="counter">${rows.length}</span></div>
    <div class="actions">
      ${pending ? `<button class="primary" data-action="preview" ${selected.size && !scanning?'':'disabled'}>${icon('eye')}${TR('Vorschau','Preview')} (${selected.size})</button>` : ''}
      ${native && source.root ? button('refresh','refresh',TR('Lokal neu einlesen','Refresh local state'),true,'outlined') : ''}
      ${button('layout','settings',TR('Ansicht anpassen','Customize view'),true,'outlined')}
      ${button('density', app.classList.contains('dense')?'normal':'compact',TR('Zeilenhöhe ändern','Change row height'),true,'outlined')}
    </div>`;
}
function checkLabel() {
  return TR('Sichtbare Repos auswählen','Select visible repos');
}
function table(rows) {
  virtual=null;
  if (native && !source.repos.length) {
    if (startingDesktop || scanning) {
      $('#listing').innerHTML=`<div class="empty" role="status">${TR('Lese Ordner…','Reading folder…')}</div>`;
      $('#summary').innerHTML=nativeStatus();
      return;
    }
    const empty = source.phase==='empty';
    $('#listing').innerHTML = `<div class="empty welcome">${logo}
      <h2>${empty ? TR('Projektordner öffnen','Open a project folder') : TR('Keine Repositories gefunden','No repositories found')}</h2>
      <p>${TR('Wähle ein Git-Repository oder einen Ordner mit mehreren Projekten. Gitmaster Flash liest den lokalen Stand ohne Fetch oder Push.',
        'Choose a Git repository or a folder of projects. Gitmaster Flash reads local data without fetching or pushing.')}</p>
      ${button('source','folder',TR('Ordner öffnen…','Open folder…'),false,'primary')}</div>`;
    $('#summary').innerHTML = nativeStatus();
    return;
  }
  const pending = view === 'publish';
  const labels=columnLabels();
  const columns=layout.columns.map(id=>[id,labels[id]]);
  const all = pending && rows.length && rows.every(i => selected.has(i));
  const names = columns.map(([id,label]) => `<th class="${id}" aria-sort="${sort===id?(direction===1?'ascending':'descending'):'none'}">
    <button data-action="sort" data-id="${id}">${label}${sort===id?icon(direction===1?'up':'down',14):''}</button></th>`).join('');
  const head = `<thead><tr>${pending ? `<th class="select"><input type="checkbox" data-action="all" aria-label="${checkLabel()}" ${all?'checked':''}></th>`:''}${names}</tr></thead>`;
  const renderRow=i=>{
    const r = source.repos[i];
    const stashed = r.stashes ? `<span class="stash" title="${r.stashes} Stash">${icon('box',13)}${r.stashes}</span>` : '';
    const cells={name:()=>`<td class="name"><button data-action="repo" data-id="${i}" tabindex="${i===active?0:-1}" title="${escape(r.name)}">${icon('repo',16)}<span>${escape(r.name)}</span>${favorites.has(i)?icon('star',13):''}${r.access?icon('alert',14):''}</button></td>`,
      branch:()=>`<td class="branch"><div title="${escape(r.branch)}">${icon('branch',14)}<span>${escape(r.branch)}</span></div></td>`,
      local:()=>`<td class="local">${localStatus(r)}${stashed}</td>`,
      sync:()=>`<td class="sync">${badge(r,r.remotes.filter(m => m.sync))}</td>`,
      github:()=>`<td class="github">${badge(r,github(r))}</td>`,
      date:()=>`<td class="date">${escape(dateOf(r)||'—')}</td>`,
      outgoing:()=>`<td class="outgoing">${r.remotes.some(m=>m.checked)?outgoing(r):'—'}</td>`};
    return `<tr class="${i===active?'active':''}" data-row="${i}" aria-current="${i===active}">
      ${pending ? `<td class="select"><input type="checkbox" data-action="pick" data-id="${i}" aria-label="${escape(r.name)}" ${selected.has(i)?'checked':''}></td>` : ''}
      ${columns.map(([id])=>cells[id]()).join('')}</tr>`;
  };
  const lazy=rows.length>160;
  const body=lazy?'':rows.map(renderRow).join('');
  $('#listing').innerHTML = rows.length ? `<table aria-label="Repositories" aria-rowcount="${rows.length+1}">${head}<tbody>${body}</tbody></table>` :
    `<div class="empty">${icon('search',30)}<h2>${TR('Keine Treffer','No matches')}</h2>
      <p>${TR('Für diese Auswahl gibt es keine Einträge.','No repositories match this selection.')}</p>
      ${button('reset','grid',TR('Alle anzeigen','Show all'))}</div>`;
  if (rows.length) {
    $('#listing table').style.minWidth=Math.max(300,columns.reduce((v,[id])=>v+({name:190,branch:122,local:142,date:112,outgoing:96,sync:68,github:85})[id],pending?45:0))+'px';
    if (lazy) windowRows(rows,renderRow);
  }
  if (pending && rows.length) $('[data-action="all"]').indeterminate = !all && rows.some(i => selected.has(i));
  const n = rows.filter(i=>source.repos[i].review).length;
  const hidden=source.repos.filter(r=>r.review).length-n;
  $('#summary').innerHTML = `<span>${rows.length} ${TR('von','of')} ${source.repos.length} · ${n} ${TR('zu prüfen','to review')}${hidden?' · '+hidden+' '+TR('ausgeblendet','hidden'):''}</span>
    ${pending && selected.size ? `<button data-action="clear">${TR('Auswahl löschen','Clear selection')}</button>`:''}
    ${native ? nativeStatus() : `<button data-action="source">${icon('clock',14)} ${TR('Vorschau','Preview')} · ${when()}</button>`}`;
}
function fileList(r, limit) {
  const labels = {C:TR('Konflikt','Conflict'), D:TR('Gelöscht','Deleted'), U:TR('Neu','New'), M:TR('Geändert','Modified')};
  const items = r.files.slice(0,limit).map(([code,path],i) => {
    const diff = r.diffs?.[i] || (native && !waiting() && !scanning);
    return `<button class="fileitem" title="${escape(path)}" data-action="file" data-id="${i}">
      ${icon('file',16)}<span>${escape(path)}</span>
      <b class="${code==='U'?'green':code==='M'?'orange':'red'}" title="${labels[code]}">${code}</b>${diff?icon('next',13):''}</button>`;
  }).join('');
  const remaining = count(r)-Math.min(r.files.length,limit);
  return `<h3>${TR('Lokale Dateien','Local files')} <em>${count(r)}</em></h3>
    ${items || `<p>${r.unknown?TR('Unbekannt','Unknown'):TR('Keine geänderten Dateien','No changed files')}</p>`}
    ${remaining>0 ? (limit<r.files.length ?
      `<button class="more" data-action="tab" data-id="files">+ ${remaining} ${TR('weitere','more')}</button>` :
      `<p>${remaining} ${TR('weitere Dateien im Snapshot ausgelassen','more files omitted from snapshot')}</p>`) : ''}`;
}
function remoteList(r) {
  if (waiting()) return `<h3>Remotes</h3><p>${TR('Vergleich läuft…','Comparing…')}</p>`;
  return `<h3>Remotes</h3>${r.remotes.map((m,i)=>`<div class="detailrow">
    ${icon(m.public?'git':'cloud',17)}<span title="${escape(m.name)}">${escape(m.name)}</span>${badge(r,[m],true)}
    ${native?`<button data-action="fetch" data-id="${i}" aria-label="${TR('Abrufen','Fetch')} ${escape(m.name)}" title="${TR('Branch abrufen','Fetch branch')} · U" ${scanning?'disabled':''}>${icon('down',15)}</button>`:''}
    </div>${m.exclusions?`<p>${TR('Ausgeschlossene Pfade','Excluded paths')} · ${m.exclusions}</p>`:''}
    ${m.equal && m.history?`<p>${TR('Die Historie weicht ab.','History differs.')}</p>`:''}`).join('') || `<p>${r.access?TR('Unbekannt','Unknown'):TR('Keine Remotes','No remotes')}</p>`}`;
}
function detail() {
  const r = current(), aside = $('#inspector');
  if (!r) {
    aside.innerHTML = `<div class="empty">${icon('repo',27)}<p>${TR('Kein Repo ausgewählt','No repository selected')}</p></div>`;
    return;
  }
  if (source.phase==='names') {
    aside.innerHTML=`<div class="empty">${icon('repo',27)}<h2>${escape(r.name)}</h2><p>${TR('Lese Arbeitsstand…','Reading working tree…')}</p></div>`;
    return;
  }
  const tabs = [['overview',TR('Übersicht','Overview')],['files',TR('Dateien','Files')],['branches','Branches']];
  const branches = r.branches.map(([name, oid, date, coverage]) =>
    `<div class="branchline">${icon('branch',15)}<div><code>${escape(name)}</code>
      <small>${escape([oid,date].filter(Boolean).join(' · '))}${coverage==='uncovered'?' · '+(r.uncoveredCommits?.[name]??'?')+' '+TR('nicht abgedeckt','uncovered'):coverage==='unknown'?' · ?':coverage==='covered'?' · ✓':''}</small></div>
      ${name===r.branch?icon('check'):''}</div>`).join('');
  const history = r.commits ? `<h3>${TR('Letzte Commits','Recent commits')}</h3>
    <div class="timeline">${r.commits.map(([oid,title])=>`<div><span>${title}</span> <code>${oid}</code></div>`).join('')}</div>` :
    `<h3>HEAD</h3><div class="detailrow">${icon('commit')}<code>${escape(r.oid || '—')}</code><small>${escape(r.branches.find(b=>b[0]===r.branch)?.[2])}</small></div>`;
  const notes = [
    r.conflicts && TR('Konflikte vor dem Veröffentlichen lösen.','Resolve conflicts before publishing.'),
    r.namedBranch===false && TR('Kein Branch für den Remote-Vergleich.','No branch to compare with the remote.'),
    !waiting() && !r.access && !r.remotes.some(m=>m.sync) && TR('Kein Sync-Remote','No sync remote'),
    r.otherBranches && (r.otherBranches===1 ? TR('Einen weiteren Branch prüfen','One other branch to review') :
      r.otherBranches+' '+TR('weitere Branches prüfen','other branches to review')),
    r.access && TR('Mindestens eine Prüfung ist fehlgeschlagen.','At least one check failed.'),
    r.operation, r.stashes && (r.stashes+' Stash'+(r.stashes>1?'es':'')),
    r.modules && (r.modules+' '+TR('Submodule prüfen','submodules to review')),
  ].filter(Boolean);
  aside.innerHTML = `<div class="identity"><div class="detailhead">
      <div class="tile">${icon('repo',21)}</div>
      <div><h2 title="${escape(r.name)}">${escape(r.name)}</h2><code>${icon('branch',14)}${escape(r.branch)}</code></div>
      ${button('favorite','star',favorites.has(active)?TR('Aus Favoriten entfernen','Unstar'):TR('Favorit hinzufügen','Star'),true,favorites.has(active)?'marked':'')}
      ${button('close','x',TR('Schließen','Close'),true)}
    </div></div>
    <div class="tabs">${tabs.map(([id,label])=>`<button data-id="${id}" data-action="tab" aria-pressed="${id===tab}">${label}</button>`).join('')}</div>
    <div class="details">${tab==='overview' ?
      `${notes.length?`<p class="note">${escape(notes.join(' · '))}</p>`:''}
       ${remoteList(r)}<hr>${fileList(r,4)}${native?'<div id="extra-details"></div>':'<hr>'+history}` :
      tab==='files'?fileList(r,native?r.files.length:80):`<h3>${r.branches.length} Branches</h3>${branches || '<p>—</p>'}`}
    </div>
    <div class="inspectorfoot">
      ${native && count(r) && !waiting() && view!=='publish' ?
        button('edit','commit',TR('Änderungen & Commit','Changes & commit'),false,'primary') :
        r.publish ? button('single','git',view==='publish'?TR('Einzelvorschau','Preview repository'):TR('GitHub-Vorschau','GitHub preview'),false,'primary') :
        button('actions','command',TR('Aktionen anzeigen','Show actions'),false,'outlined')}
    </div>`;
  loadDetails(r);
}
function render(reset = false) {
  const rows = visible();
  if (!rows.includes(active)) active = rows[0] ?? -1;
  const previousPosition=$('#listing').scrollTop;
  sidebar();
  heading(rows);
  table(rows);
  detail();
  if (native) {
    for (const control of document.querySelectorAll('[data-action="refresh"],[data-action="source"],[data-folder],[data-action="single"],[data-action="edit"],.fileitem')) {
      control.disabled = scanning;
    }
  }
  $('#listing').scrollTop=reset?0:previousPosition;
  virtual?.draw();
  saveLayout();
}
function showInspector(open) {
  app.classList.toggle('no-details',!open);
  app.classList.toggle('overlay',open && narrow.matches);
  if (open) app.classList.remove('show-nav');
}
function showRepo(index, focus = false) {
  active = index;
  if (!focus || !narrow.matches && layout.details) showInspector(true);
  virtual?.show(index);
  for (const row of document.querySelectorAll('[data-row]')) {
    const yes = Number(row.dataset.row) === index;
    row.classList.toggle('active',yes);
    row.setAttribute('aria-current',String(yes));
    row.querySelector('button').tabIndex = yes ? 0 : -1;
  }
  detail();
  const el = $('tr.active button');
  if (focus) el?.focus({preventScroll:true});
  if (el) {
    const rect = el.getBoundingClientRect(), viewport = $('#listing').getBoundingClientRect();
    if (rect.top < viewport.top+38 || rect.bottom > viewport.bottom) $('#listing').scrollTop+=rect.top-viewport.top-viewport.height/2;
  }
}
function go(next,clearQuery = false) {
  if (clearQuery) {query='';$('.search input').value='';}
  if (view !== next) selected.clear();
  view = next;
  active = -1;
  tab = 'overview';
  app.classList.remove('show-nav');
  if (narrow.matches) showInspector(false);
  render(true);
}

function dialog(id, title, content) {
  page=id;
  modal.innerHTML = `<div class="dialogtitle"><h2 id="modal-title">${escape(title)}</h2>
    ${button('dismiss','x',TR('Schließen','Close'),true)}</div>${content}`;
  modal.setAttribute('aria-labelledby','modal-title');
  modal.dataset.page=id;
  if (!modal.open) modal.showModal();
}
function preview(indices) {
  if (!indices.length) return;
  if (native) {
    if (!scanning) publicationPreview(indices);
    return;
  }
  const lines = indices.map(i => {
    const r = source.repos[i];
    const gh = github(r);
    const warnings = [
      r.access && TR('Prüfung fehlgeschlagen','Check failed'),
      (edited(r) || r.unknown) && TR('Arbeitsstand prüfen','Check working tree'),
      gh.length!==1 && TR('Ziel nicht eindeutig','Ambiguous target'),
      gh.some(m=>m.missing) && TR('Branch fehlt','Missing branch'),
      gh.some(m=>m.behind) && TR('Eingehende Commits prüfen','Check incoming commits'),
    ].filter(Boolean);
    return `<article><div class="detailrow">${icon('repo')}<strong>${escape(r.name)}</strong>${badge(r,gh,true)}</div>
      <code>${escape(r.branch)} → ${escape(gh.map(m=>m.name+'/'+r.branch).join(', '))}</code>
      <small class="${warnings.length?'orange':''}">${warnings.join(' · ') || TR('Aktueller Remote-Stand ungeprüft','Current remote state unverified')}</small>
      ${r.commits?.map(([hash,title])=>`<p><code>${hash}</code> ${title}</p>`).join('') || ''}</article>`;
  }).join('');
  dialog('preview', TR('GitHub-Vorschau','GitHub preview')+' · '+indices.length,
    `<p>${TR('Lokaler Stand der Auswahl. Keine Verbindung zu GitHub. Eine Veröffentlichung ist in diesem Entwurf ausgeschlossen.',
      'Local snapshot of the selection. No connection to GitHub. This preview cannot publish changes.')}</p>
      ${lines}<div class="dialogfoot">${button('dismiss','check',TR('Zurück zur Liste','Back to list'),false,'primary')}</div>`);
}
function sharedCommand(id) {
  const entry=sharedActions[id];
  const [name,hint]=lang==='de'?entry.de:entry.en;
  return [id,entry.icon,name,hint,entry.key,entry.terms];
}
// Im Offline-Entwurf dienen diese Einträge nur zum Nachschlagen.
function reference() {
  const r=current();
  return Object.keys(sharedActions).filter(id=>id!=='publish').map(id=>{
    const [,icon,name,hint,key,terms]=sharedCommand(id);
    let why='';
    if (r && id==='edit' && !count(r)) why=TR('Keine lokalen Änderungen.','No local changes.');
    if (r && ['pull','push'].includes(id) && (r.unknown || edited(r)))
      why=TR('Zuerst den lokalen Arbeitsstand prüfen.','Review local changes first.');
    return [key,icon,name,hint,why,terms];
  });
}
function palette() {
  const commands = [
    ...(native ? [
      ['updates','cloud',TR('App-Updates','App updates'),TR('Neue Version suchen und automatische Suche einstellen.','Check for updates and manage automatic checks.'),'','updates aktualisieren version'],
      ['source','folder',TR('Ordner öffnen','Open folder'),TR('Ein Repo oder mehrere Projekte lokal prüfen.','Inspect one repo or a folder of projects.'),key+'O','open ordner wechseln'],
      ...(current() && count(current()) && !scanning ? [sharedCommand('edit')] : []),
      ...(current()?.stashes && !scanning ? [sharedCommand('shelf')] : []),
      sharedCommand('refresh'),
    ] : []),
    ...(native && source.phase==='complete'?[['inventory','panel',TR('Rechnervergleich','Compare scans'),TR('Stand exportieren oder mit einer anderen Messung vergleichen.','Export or compare scans from another machine.'),'','snapshot json vergleich rechner ssh host']]:[]),
    ['layout','settings',TR('Ansicht anpassen','Customize view'),TR('Spalten, Sortierung und Aktualisierung ändern.','Choose columns, sorting and refresh options.'),'','spalten sortieren settings'],
    ['review','next',TR('Nächstes offenes Repo','Next pending repository'),TR('Zum nächsten sichtbaren Repo mit Prüfbedarf springen.','Select the next visible repository needing attention.'),']','next weiter'],
    ['search','search',TR('Repository suchen','Search repositories'),TR('Filtert Namen und Branches beim Tippen.','Filter names and branches as you type.'),key+'F','find'],
    ['files','edit',TR('Änderungen ansehen','View changes'),TR('Zeigt die lokalen Dateien des gewählten Repos.','Show local files for the selected repository.'),'A','dateien diff changes'],
    sharedCommand('publish'),
    ['branches','branch',TR('Branches anzeigen','Show branches'),TR('Öffnet die Branch-Liste mit Commit-IDs.','Open the list of branches and commit IDs.'),'','zweige'],
    ['stash','box',TR('Repos mit Stashes','Repositories with stashes'),TR('Filtert nach zwischengespeicherten Änderungen.','Find repositories with stashed changes.'),'S','stash zwischen'],
    ['errors','alert',TR('Prüfprobleme anzeigen','Show inspection issues'),TR('Zeigt Repos mit fehlenden oder fehlerhaften Messungen.','Show repositories with inspection issues.'),'','fehler error'],
    ['favorite','star',TR('Favorit umschalten','Toggle favorite'),TR('Markiert das Repo für schnellen Zugriff.','Star this repository for quick access.'),'','star'],
    ['reset','grid',TR('Alle Repositories','All repositories'),TR('Entfernt Suche und Filter.','Clear the search and filters.'),'','reset'],
    ['theme','moon',TR('Farbschema wechseln','Toggle theme'),TR('Wechselt zwischen hellem und dunklem Modus.','Switch between light and dark mode.'),'','hell dunkel light dark'],
    ['density','compact',TR('Zeilenhöhe ändern','Change row height'),TR('Kompakte oder normale Tabellenzeilen.','Compact or regular rows.'),'','kompakt'],
    ['help','help',TR('Hilfe & Tastatur','Help & shortcuts'),TR('Zeigt alle Tasten und Grenzen der Vorschau.','See keyboard shortcuts and preview limitations.'),'?',''],
  ].filter(([id])=>(id!=='refresh'||source.root) && (current() || !['branches','files','favorite'].includes(id)));
  if (native && source.phase==='complete' && !scanning) {
    for (const id of ['fetch','refresh-all','pull','push']) {
      if (!current() && id!=='refresh-all') continue;
      commands.push(sharedCommand(id));
    }
  }
  const glossary = reference().filter(()=>!native).map(([letter,img,name,hint,why,keywords])=>
    ['explain-'+letter,img,name,TR('Erklärung · ','Guide · ')+hint,letter,keywords]);
  dialog('actions',TR('Aktionen','Actions'),`<label class="search">${icon('search')}<input id="findaction" autocomplete="off" placeholder="${TR('Was möchtest du tun?','What would you like to do?')}" aria-label="${TR('Aktion suchen','Find an action')}"></label><div id="results"></div>`);
  const field = $('#findaction');
  function filter() {
    const terms = field.value.toLowerCase().trim().split(/\s+/);
    const list = [...commands,...glossary].filter(parts=>terms.every(t=>parts.join(' ').toLowerCase().includes(t)));
    const byName = entry=>Number(terms.every(t=>entry[2].toLowerCase().includes(t)));
    list.sort((a,b)=>byName(b)-byName(a));
    $('#results').innerHTML = list.map(([id,img,name,hint,k])=>`<button data-action="${id}">
        ${icon(img)}<span>${name}<small>${hint}</small></span>${k?`<kbd>${k}</kbd>`:''}</button>`).join('') || `<p>${TR('Keine passende Aktion','No matching action')}</p>`;
  }
  field.addEventListener('input',filter);
  filter();
  field.focus();
}
function help() {
  const shortcuts = [
    ...(native ? [[key+'O',TR('Ordner als Tab öffnen','Open folder in a tab')],
      ['← →',TR('Im Tabstreifen wechseln, mit Alt verschieben','Switch focused tabs, hold Alt to move')],
      ['⇧ F10',TR('Tab-Menü öffnen','Open tab menu')]] : []),
    [key+'K / '+TR('Leertaste','Space'),TR('Aktionen suchen','Find actions')],
    [key+'F / /',TR('Repos und Branches filtern','Filter repositories and branches')],
    ['↑ ↓',TR('Vorheriges / nächstes Repo oder Datei im Vergleich','Previous / next repo or file in comparison')],
    ...(native?[[key+'J',TR('Protokoll','Activity')]]:[]),
    [']',TR('Nächstes offenes Repo','Next pending repository')],
    ['1 · 2 · 3', TR('Gesamt, vorgemerkt, nicht vorgemerkt','Total, staged, unstaged')],
    ...(native ? [[TR('Leertaste','Space'),TR('Im Vergleich die Arbeitsdatei ansehen','Preview working file in comparison')]]:[]),
    ['↵',TR('Details öffnen','Open details')],
    ['A',TR('Lokale Dateien anzeigen','Show local files')],
    ...(native?Object.keys(sharedActions):['publish']).map(id=>{
      const [,,label,,letter]=sharedCommand(id);
      return [letter,label];
    }),
    ['S',TR('Repos mit Stashes','Repositories with stashes')],
    ['Esc',TR('Zurück / Suche löschen','Go back / clear search')],
  ];
  dialog('help',TR('Hilfe & Tastatur','Help & shortcuts'),`<p>${native ? TR(
    'Die Pfeile zählen Commits gegenüber den gespeicherten Remote-Branches. „Gleich“ vergleicht die Dateien. Unter GitHub → Ausstehend kannst du zuerst lokal prüfen, dann ausgewählte Ziele bei GitHub kontrollieren. Erst die Systemabfrage bestätigt das Senden.',
    'Arrows count commits against stored remote branches. “Same” compares files. Use GitHub → Pending to review locally, then check selected targets on GitHub. Sending requires a separate system confirmation.') : TR(
    'Interaktiver Entwurf. Alle Änderungen an der Ansicht gelten nur bis zum Neuladen. Die Remote-Werte beruhen auf lokal bekannten Daten. Pfeile zeigen Commits voraus oder zurück, „Gleich“ bezieht sich auf den GitHub-Dateistand.',
    'Interactive preview. View settings last until reload. Remote values use local data. Arrows indicate commits ahead or behind. “Same” means matching GitHub files.')}</p>
    ${shortcuts.map(([k,label])=>`<div class="shortcut">${label}<kbd>${k}</kbd></div>`).join('')}
    <p>${TR('M geändert, U neu, D gelöscht, C Konflikt.', 'M modified, U untracked, D deleted, C conflict.')}</p>`);
}
function sourceDialog() {
  dialog('source',TR('Datenquelle','Data source'),
    `<p>${TR('Offline-Vorschau. Die Daten werden beim Öffnen nicht aktualisiert.','Offline preview. Opening this file does not refresh its data.')}</p>
    ${[personal,demo].filter(Boolean).map(data=>`<button class="source" data-action="switch" data-id="${data.demo?'demo':'personal'}">
      ${icon('folder')}<span>${data.demo?TR('Beispielprojekte','Sample projects'):escape(data.root)}<small>${data.repos.length} Repos · ${data.demo?TR('mit Beispiel-Diffs','with sample diffs'):new Date(data.time).toLocaleString(lang)}</small></span>
      ${source===data?icon('check'):''}</button>`).join('')}`);
}
function run(action,id) {
  if (publicationBusy || editor?.busy) return;
  if (editor) return;
  if (action==='check-update') { checkUpdate(false); return; }
  if (action==='install-update') { installUpdate(); return; }
  if (action==='check-targets') { checkTargets(); return; }
  if (action==='send-targets') { sendTargets(); return; }
  if (modal.open) modal.close();
  if (action.startsWith('explain-')) {
    const [letter,,name,hint,why] = reference().find(([k])=>action==='explain-'+k);
    dialog('guide',name,`<p>${hint}</p>${why?`<p class="orange">${why}</p>`:''}
      <p><kbd>${letter}</kbd> ${TR('ist das Kürzel in der Terminalversion. Dieser Entwurf erklärt den Befehl und führt ihn nicht aus.',
        'is the shortcut in the terminal version. This preview explains the command without running it.')}</p>
      ${button('actions','command',TR('Zurück zu den Aktionen','Back to actions'))}`);
    return;
  }
  switch (action) {
    case 'dismiss': break;
    case 'updates': updateDialog(); break;
    case 'actions': palette(); break;
    case 'source': if (native) readFolder(true); else sourceDialog(); break;
    case 'refresh': if (native && source.root) readFolder(false); break;
    case 'pull': case 'push': case 'fetch': case 'refresh-all': transferDialog(action,id); break;
    case 'cancel': if (scanning) {scanCancelled=true;native.invoke('cancel_scan');} break;
    case 'switch':
      if ((source===demo)===(id==='demo')) break;
      source = id==='demo'?demo:personal;
      favorites = new Set(source.demo?[0,4,11]:[]);
      selected.clear(); sort=''; go('all',true); header(); break;
    case 'help': help(); break;
    case 'view': go(id); break;
    case 'publish': case 'errors': case 'stash': go(action,true); break;
    case 'reset': go('all',true); break;
    case 'theme': case 'lang':
      if (action==='theme') {
        document.body.classList.toggle('dark');
      }
      else { lang=lang==='de'?'en':'de'; document.documentElement.lang=lang; }
      updateCaptionTheme();
      if (native) {
        localStorage.setItem('theme',document.body.classList.contains('dark')?'dark':'light');
        localStorage.setItem('language',lang);
      }
      header(); render(); break;
    case 'search': $('.search input').focus(); $('.search input').select(); break;
    case 'density': layout.dense=app.classList.toggle('dense'); render(); break;
    case 'inventory': inventoryDialog(); break;
    case 'layout': layoutDialog(); break;
    case 'review': nextReview(); break;
    case 'log': $('#activity').hidden=!$('#activity').hidden;drawActivity();break;
    case 'defaults': Object.assign(layout,{columns:columnsDefault.slice(),left:0,right:0,dense:false,nav:true,details:true,follow:false,auto:false});
      sort='';direction=1;app.classList.remove('no-nav','dense');showInspector(!narrow.matches);resizePanes();render(true);break;
    case 'inspector': showInspector(app.classList.contains('no-details')); if (!narrow.matches) layout.details=!app.classList.contains('no-details');saveLayout();break;
    case 'close': showInspector(false); if(!narrow.matches) layout.details=false;saveLayout();$('tr.active button')?.focus(); break;
    case 'sidebar': app.classList.toggle(small.matches?'show-nav':'no-nav'); layout.nav=!app.classList.contains('no-nav'); saveLayout();break;
    case 'sort':
      direction = sort===id ? -direction : 1;
      sort=id; render(true); break;
    case 'pick': case 'all': case 'clear': {
      const rows = visible();
      if (action==='clear') selected.clear();
      else if (action==='pick') selected.has(+id)?selected.delete(+id):selected.add(+id);
      else {
        const remove=rows.every(i=>selected.has(i));
        for (const i of rows) remove?selected.delete(i):selected.add(i);
      }
      heading(rows); table(rows);
      if (action==='pick') $(`input[data-id="${+id}"]`)?.focus({preventScroll:true});
      if (action==='all') $('[data-action="all"]')?.focus();
      break;
    }
    case 'jump': go('all',true); showRepo(+id); break;
    case 'repo': showRepo(+id); break;
    case 'branches': case 'files': case 'tab':
      if (current()) {tab = id || action; showInspector(true); detail(); $('.tabs [aria-pressed=true]')?.focus();} break;
    case 'favorite':
      if (current()) {
        favorites.has(active)?favorites.delete(active):favorites.add(active);
        render(); $('#inspector [data-action="favorite"]')?.focus();
      }
      break;
    case 'preview': preview([...selected]); break;
    case 'single': preview([active]); break;
    case 'shelf': if (native && current()?.stashes) openShelf(); break;
    case 'edit': if (!scanning && current() && count(current())) openEditor(); break;
    case 'file': {
      if (!waiting() && !scanning) openEditor(current().files[+id][1]);
      break;
    }
  }
}

modal.addEventListener('cancel',e=>{
  if (publicationBusy) e.preventDefault();
});
modal.addEventListener('close',()=>{
  // WebKit belässt den Fokus gelegentlich im ausgeblendeten Suchfeld.
  if (!modal.open && modal.contains(document.activeElement))
    $('#top [data-action="actions"]')?.focus({preventScroll:true});
});
document.addEventListener('click',e=>{
  if (publicationBusy) return;
  if (e.target===modal) {
    const r=modal.getBoundingClientRect();
    if (!editor && (e.clientX<r.left || e.clientX>r.right || e.clientY<r.top || e.clientY>r.bottom)) modal.close();
    return;
  }
  if (!e.target.closest('#sidebar,[data-action="sidebar"]')) app.classList.remove('show-nav');
  const target=e.target.closest('[data-action]');
  if (target) run(target.dataset.action,target.dataset.id);
  else if (e.target.closest('tr[data-row]')) showRepo(+e.target.closest('tr').dataset.row);
});
$('#listing').addEventListener('contextmenu',e=>{
  const row=e.target.closest('tr[data-row]');
  if (!row || scanning) return;
  e.preventDefault();showRepo(+row.dataset.row,true);palette();
});
$('#top').addEventListener('input',e=>{
  query=e.target.value;
  if (narrow.matches) showInspector(false);
  render(true);
});
$('#top').addEventListener('click',e=>{
  const control=e.target.closest('[data-window]');
  if (!control) return;
  const method=control.dataset.window;
  window.__TAURI__.window.getCurrentWindow()[method]().catch(console.error);
});
document.addEventListener('keydown',e=>{
  if (e.isComposing || e.altKey) return;
  const k=e.key.toLowerCase(), mod=e.metaKey || e.ctrlKey;
  if (modal.open) {
    if (page==='actions' && ['arrowdown','arrowup','enter'].includes(k)) {
      const buttons=[...document.querySelectorAll('#results button')];
      const i=buttons.indexOf(document.activeElement);
      if (i===-1 && e.target!==$('#findaction')) return;
      e.preventDefault();
      if (k==='enter') buttons[Math.max(0,i)]?.click();
      else (k==='arrowdown'?buttons[i+1]:buttons[i-1])?.focus();
      if (k==='arrowup' && i===0) $('#findaction').focus();
    }
    return;
  }
  if (editor) { if (editor.shelf) shelfKey(e,k,mod); else editorKey(e,k,mod); return; }
  if (mod) {
    if (native && k==='j') {e.preventDefault();run('log');return;}
    if (native && k==='o') { e.preventDefault(); run('source'); return; }
    if (['f','k'].includes(k)) { e.preventDefault(); run(k==='k'?'actions':'search'); }
    return;
  }
  if (k==='escape') {
    e.preventDefault();
    if (!$('#activity').hidden) $('#activity').hidden=true;
    else if (app.classList.contains('show-nav')) app.classList.remove('show-nav');
    else if (app.classList.contains('overlay')) showInspector(false);
    else if (query) { $('.search input').value=''; query=''; render(true); }
    else if (e.target.matches('input')) e.target.blur();
    else if (view!=='all') go('all');
    return;
  }
  if (e.target.matches('input') && !modal.contains(e.target)) {
    if (e.target.type==='search' && (k==='enter'||k==='arrowdown')) $('tr.active button')?.focus();
    return;
  }
  if (['arrowdown','arrowup','home','end'].includes(k)) {
    const rows=visible(), i=rows.indexOf(active);
    if (!rows.length) return;
    e.preventDefault();
    const next=k==='home'?0:k==='end'?rows.length-1:i+(k==='arrowdown'?1:-1);
    showRepo(rows[Math.min(rows.length-1,Math.max(0,next))],true);
    return;
  }
  if (k===' ' && e.target.matches('button:not([data-action="repo"])')) return;
  const shared=Object.keys(sharedActions).find(id=>sharedActions[id].key.toLowerCase()===k);
  const action = {']':'review',' ':'actions','/':'search','?':'help','a':'files','s':'stash'}[k] ||
    ((native || shared==='publish' || shared==='edit') && shared);
  if (action) { e.preventDefault(); run(action); }
  else if (k==='enter' && !e.target.closest('button') && current()) showRepo(active);
});
narrow.addEventListener('change',()=>showInspector(layout.details && !narrow.matches));
if (native) {
  const theme = localStorage.getItem('theme');
  document.body.classList.toggle('dark',theme ? theme==='dark' : matchMedia('(prefers-color-scheme: dark)').matches);
  lang = localStorage.getItem('language') || (navigator.language.startsWith('de')?'de':'en');
  document.documentElement.lang = lang;
  document.body.classList.add('native');
  document.body.classList.toggle('mac', mac);
}
if (source.demo) favorites=new Set([0,4,11]);
if (personal) active=Math.max(0,source.repos.findIndex(r=>r.publish && !r.access));
loadLayout();
setupWorkspace();
header();
render();
if (active>0) $('tr.active')?.scrollIntoView({block:'center'});
if (native) startDesktop();

// Nur das lokale Tauri-Fenster erhält diese Schnittstelle. Export und Demo
// bleiben eigenständige Dateien ohne Zugriff auf das Dateisystem.
function nativeStatus() {
  if (scanError) return `<span class="red">${scanError}</span>`;
  if (scanning) return `<span>${source.phase==='local' ?
    TR('Vergleiche Branches…','Comparing branches…') : TR('Lese lokale Daten…','Reading local data…')}</span>
    ${button('cancel','x',TR('Abbrechen','Cancel'))}`;
  if (tabsUnsaved) return `<span class="red">${TR('Ordner-Tabs konnten nicht gespeichert werden.','Could not save folder tabs.')}</span>`;
  if (!source.root) return `<span>${TR('Lokale Übersicht','Local overview')}</span>`;
  return `<button data-action="refresh" title="${TR('Lokal neu einlesen','Refresh local state')}">${icon('clock',14)}
    ${TR('Lokal','Local')} · ${when()} · ${source.elapsedMs} ms</button>`;
}

function applyScan(next, reset) {
  const name = current()?.name;
  const starred = new Set([...favorites].map(i=>source.repos[i].name));
  const focusRow = document.activeElement.matches('[data-action="repo"]');
  if (reset) {
    view='all'; query=''; sort=''; direction=1; tab='overview';
    $('.search input').value='';
  }
  selected.clear();
  source=next;
  favorites = new Set();
  if (!reset) source.repos.forEach((r,i)=>{ if (starred.has(r.name)) favorites.add(i); });
  active=reset ? 0 : source.repos.findIndex(r=>r.name===name);
  if ($('.location span')) $('.location span').textContent=source.root;
  render(reset);
  if (focusRow) {virtual?.show(active);$('tr.active button')?.focus({preventScroll:true});}
}

function failedScan(error) {
  scanError = error==='cancelled' ? TR('Abgebrochen.','Cancelled.') :
    error==='config' ? TR('Konfiguration nicht lesbar oder ungültig.','Cannot read the configuration.') :
    error==='folder' ? TR('Ordner nicht vollständig lesbar.','Cannot read the directory tree.') :
    TR('Einlesen fehlgeschlagen.','Scan failed.');
  if (source.phase==='complete') scanError+=' '+TR('Letzter Stand bleibt sichtbar.','Showing the previous scan.');
}

async function readFolder(choose,dropId=null,tabId=null) {
  if (scanning || savingTabs || editor) return;
  closeFolderMenu();
  const switching=choose || tabId!==null;
  const previous=source;
  const saved={scopeKey,view,query,sort,direction,tab,active,scroll:$('#listing').scrollTop,
    favorites:new Set(favorites),selected:new Set(selected),firstScan,changedNames};
  if (switching && scopeKey && source.phase==='complete') {
    saveLayout();
    tabVisits.set(scopeKey,{source,query,tab,active,scroll:saved.scroll,firstScan,changedNames,view});
  }
  scanning=true;
  scanCancelled=false;
  scanError='';
  const visit=tabVisits.get(tabId);
  let switched=false, finished=false, ok=false, failure, scroll;
  try {
    if (tabId!==null) {
      switched=true;
      showFolderTab(tabId,visit);
      if (visit) {
        tabVisits.delete(tabId);
        const fresh=await native.invoke('resume_folder',{id:tabId,time:source.time});
        // Ab jetzt gehören auch die nativen Aktionen zum Ziel. Ein Scanfehler
        // lässt dessen letzte vollständige Anzeige stehen.
        switched=false;
        if (fresh) return;
      }
    } else render();
    if (scanCancelled) throw 'cancelled';
    const progress=new native.Channel();
    progress.onmessage=partial=>{
      // Vollständige Daten bleiben während der Aktualisierung bedienbar.
      if (finished || visit || (!switching && previous.phase==='complete')) return;
      applyScan(partial,!switched);
      switched=true;
    };
    const result=await native.invoke('scan',{choose,progress,dropId,tabId});
    const [next,scope,info]=Array.isArray(result)?result:[result,''];
    finished=true;
    if (next) {
      if (info) updateFolders(info);
      const newScope=scope!==scopeKey || (tabId===null && (switched || !firstScan));
      scopeKey=scope;
      const prior=newScope && tabVisits.get(scope);
      if (newScope) firstScan=prior?.firstScan || null;
      trackChanges(next,!firstScan);
      applyScan(next,!switched && newScope);
      if (newScope) {
        restoreWorkspace();
        if (prior) {
          query=prior.query; tab=prior.tab; view=prior.view;
          active=next.repos.findIndex(r=>r.name===prior.source.repos[prior.active]?.name);
          scroll=prior.scroll;
        }
      } else if (tabId!==null && !visit) {
        restoreWorkspace({favoritesOnly:true});
      }
      tabVisits.delete(scope);
      if (newScope || choose || info) header();
      activity(next.repos.length+TR(' Repos lokal geprüft',' repositories scanned locally')+' · '+next.elapsedMs+' ms');
      ok=true;
    }
  } catch (error) {
    if (switched) {
      source=previous;
      ({scopeKey,view,query,sort,direction,tab,active,favorites,selected,scroll,firstScan,changedNames}=saved);
      header();
    }
    failure=error;
    failedScan(error);
    activity(scanError);
  } finally {
    finished=true;
    scanning=false;
    render();
    if (scroll!==undefined) {$('#listing').scrollTop=scroll;virtual?.draw();}
  }
  if (!smoke) return failure;
  if (smoke) {
    // WebView2 kann beim ersten Start die Tabelle vor dem Icon zeichnen.
    // Bei einem Ladefehler muss der Test mit Diagnose regulär enden.
    const icon=$('.brand img');
    const loaded=await icon?.decode().then(()=>true,()=>false);
    await document.fonts.ready;
    const rows=document.querySelectorAll('tr[data-row]');
    let success=ok && source.phase==='complete' && +$('#listing table')?.getAttribute('aria-rowcount')===source.repos.length+1 &&
      rows.length>0 && !source.repos.some(r=>r.unknown) && loaded===true && icon.naturalWidth>0 &&
      document.fonts.check('14px Geist') && $('tr.active').textContent.includes(current().name);
    const checks={table:success,icon:!!loaded,width:innerWidth,height:innerHeight,total:document.scrollingElement.scrollHeight};
    window.scrollTo(0,document.documentElement.scrollHeight);
    success=success && scrollY===0 && $('#top').getBoundingClientRect().top===0 &&
      document.scrollingElement.scrollHeight===innerHeight;
    checks.viewport=success;
    const first=$('#folder-tabs [aria-selected="true"]');
    success=success && folders.length===1 && first?.dataset.folder===scopeKey &&
      first.getBoundingClientRect().width>0 && !!$('.add-folder');
    checks.folders=success;
    // Ein einzelnes Test-Repo mit Änderungen prüft auch den Dateivergleich.
    // Die nativen Schreibaktionen sind während dieses Tests gesperrt.
    if (success && rows.length===1 && current().files.length) {
      await openEditor();
      success=!!editor?.diff && !!$('#edit-files .chosen') && $('#commit-local').disabled &&
        !$('#edit-files input:checked') && !modal.open && $('#edit-files').getBoundingClientRect().left>$('#edit-patch').getBoundingClientRect().left;
      checks.editor=success;
      if (success && current().files[0][1]==='example.txt') {
        await fileAction('look');
        success=!!$('#edit-patch .look pre');
        await fileAction('look');
        checks.look=success;
      }
      if (success && editor.data.files[editor.file].staged && editor.data.files[editor.file].unstaged) {
        await editDiff(editor.file,'staged');
        success=!!editor.diff && !!$('#edit-patch .patch-cell');
      }
      if (success && editor.data.files.length>1) {
        const before=editor.file;
        const buttons=[...document.querySelectorAll('#edit-files [data-edit="file"]')];
        const target=buttons.find(b=>+b.dataset.index!==before);
        await editDiff(+target.dataset.index,target.dataset.layer,'file');
        success=!!editor.diff && editor.file!==before && !modal.open && scrollY===0;
      }
      checks.layers=success;
      closeEditor();
      checks.topAfter=$('#top').getBoundingClientRect().top;
      checks.frameScroll=app.scrollTop;
      success=success && $('#editor').hidden && checks.topAfter===0 && app.scrollTop===0;
    }
    if (success && rows.length===1 && current().stashes) {
      await openShelf();
      success=!!editor?.shelf && !!$('#edit-files .chosen') && !!$('#edit-patch .patch-cell') &&
        $('#edit-footer button').disabled && !$('#edit-files input:checked') && !modal.open;
      checks.stashes=success;
      closeEditor();
    }
    // Auch den nativen Vorschauvertrag prüfen. Der Test darf niemals einen Abruf starten.
    const pending=source.repos.findIndex(repo=>repo.publish);
    if (success && pending!==-1) {
      await publicationPreview([pending]);
      success=!!modal.querySelector('.publication-item') &&
        !modal.querySelector('[data-action="send-targets"]');
    }
    if (success && rows.length===1) {
      // Der Test verwendet nur die Liste im Speicher. Erneut über die
      // gespeicherte Kennung öffnen und ausschließlich den Tab entfernen.
      checks.resume=await native.invoke('resume_folder',{id:scopeKey,time:source.time});
      const [,id,saved]=await native.invoke('scan',{choose:false,tabId:scopeKey,progress:new native.Channel()});
      const closed=await native.invoke('change_folder_tab',{id,remove:true,position:null});
      success=checks.resume && id===scopeKey && saved.items.length===1 && closed.items.length===0;
      checks.reopen=success;
    }
    await native.invoke('finish_smoke',{success,checks});
  }
}

async function startDesktop() {
  try {
    const [hasRoot,testing,chrome,info]=await native.invoke('startup');
    windowChrome=chrome;
    if (chrome) document.body.classList.add(chrome);
    if (chrome==='linux') {
      const update=()=>updateMaximized().catch(console.error);
      window.addEventListener('resize',update);
      bindLinuxWindowDrag();
      update();
    }
    updateCaptionTheme();
    smoke=testing;
    startUpdates();
    startingDesktop=false;
    if (info) {updateFolders(info);header();}
    native.invoke('editors').then(names=>{ if (names) { editorNames=names; if (editor) drawTools(); } }).catch(()=>{});
    if (hasRoot) await readFolder(false);
    else if (folders.length) await openAvailable(folders);
    else render();
  } catch (error) {
    startingDesktop=false;
    failedScan(error);
    render();
  }
}
