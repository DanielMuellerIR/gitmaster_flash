'use strict';

// Keine Freigaben, Dateiinhalte, Commit-Texte oder Remote-Adressen speichern.
const columnKeys=['name','branch','local','sync','github','date','outgoing'];
const columnsDefault=columnKeys.slice(0,5);
const layout={columns:columnsDefault.slice(),left:0,right:0,dense:false,nav:true,details:true,follow:false,auto:false};
const events=[];
let firstScan=null, changedNames=new Set(), virtual=null, refreshTimer;
let detailCache=new Map(), detailTimer;
let scopeKey='';
const outgoing=r=>Math.max(0,...r.remotes.filter(m=>m.checked && !m.error).map(m=>m.ahead));
const dateOf=r=>r.branches.find(b=>b[0]===r.branch)?.[2]||'';
const priority=r=>r.conflicts?0:r.operation?1:r.unknown||r.access?2:edited(r)?3:r.publish?4:r.review?5:6;
function columnLabels(){
  return {name:'Repository',branch:'Branch',local:TR('Lokal','Local'),sync:'Sync',github:'GitHub',
    date:TR('Letzter Commit','Last commit'),outgoing:TR('Ausgehend','Outgoing')};
}
function loadLayout() {
  if (native) {
    try {
      const prefs=JSON.parse(localStorage.getItem('layout')||'{}');
      for (const id of ['dense','nav','details','follow','auto']) if (typeof prefs[id]==='boolean') layout[id]=prefs[id];
      if (Array.isArray(prefs.columns)) layout.columns=[...new Set(['name',...prefs.columns.filter(id=>columnKeys.includes(id))])];
      for (const id of ['left','right']) if (Number.isFinite(prefs[id])) layout[id]=prefs[id];
      splitDiff=localStorage.getItem('split')==='true';
    } catch { /* Alte oder ungültige Einstellungen durch Vorgaben ersetzen. */ }
  }
  app.classList.toggle('dense',layout.dense);
  app.classList.toggle('no-nav',!layout.nav);
  showInspector(layout.details && !narrow.matches);
  resizePanes();
}
function saveLayout(){
  if (!native || smoke) return;
  localStorage.setItem('layout',JSON.stringify(layout));
  if (source.phase==='complete' && scopeKey && !scanning) {
    localStorage.setItem('workspace-'+scopeKey,JSON.stringify({
      view,sort,direction,favorites:[...favorites].map(i=>source.repos[i]?.name).filter(Boolean)
    }));
  }
}
function restoreWorkspace({favoritesOnly=false}={}) {
  if (!scopeKey || smoke) return;
  try {
    const saved=JSON.parse(localStorage.getItem('workspace-'+scopeKey)||'{}');
    if (!favoritesOnly) {
      if (categories().some(c=>c[0]===saved.view) && saved.view!=='since') view=saved.view;
      if ([...columnKeys,'priority'].includes(saved.sort)) sort=saved.sort;
      direction=saved.direction===-1?-1:1;
    }
    const names=new Set(saved.favorites||[]);
    favorites=new Set(source.repos.flatMap((r,i)=>names.has(r.name)?[i]:[]));
  } catch { favorites.clear(); }
}
function resizePanes() {
  for (const id of ['left','right']){
    const isLeft=id==='left';
    const width=Math.round(Math.max(isLeft?186:275,Math.min(innerWidth*(isLeft?.25:.38),layout[id])));
    app.style.setProperty('--saved-'+id,layout[id]?width+'px':'');
    const bar=$('#resize-'+id);
    bar.setAttribute('aria-valuenow',String(layout[id]?width:Math.round($(isLeft?'#sidebar':'#inspector').clientWidth)));
    bar.setAttribute('aria-label',isLeft?TR('Breite der Navigation','Navigation width'):TR('Breite der Details','Details width'));
  }
}
function setupPanes(){
  for (const bar of document.querySelectorAll('.divider')){
    const side=bar.dataset.side;
    const move=value=>{layout[side]=value;resizePanes();};
    bar.addEventListener('pointerdown',e=>{bar.setPointerCapture(e.pointerId);e.preventDefault();});
    bar.addEventListener('pointermove',e=>{
      if (bar.hasPointerCapture(e.pointerId)) move(side==='left'?e.clientX:innerWidth-e.clientX);
    });
    bar.addEventListener('lostpointercapture',saveLayout);
    bar.addEventListener('dblclick',()=>{move(0);saveLayout();});
    bar.addEventListener('keydown',e=>{
      if (!['ArrowLeft','ArrowRight'].includes(e.key)) return;
      e.preventDefault();e.stopPropagation();
      move(+bar.getAttribute('aria-valuenow')+(e.key==='ArrowRight'?16:-16)*(side==='right'?-1:1));saveLayout();
    });
  }
  window.addEventListener('resize',()=>{resizePanes();virtual?.draw();});
  $('#listing').addEventListener('scroll',()=>virtual?.draw(),{passive:true});
}

function layoutDialog(){
  const columns=columnLabels();
  const row=(id,i)=>{
    const index=layout.columns.indexOf(id);
    return `<div class="column-setting"><label><input type="checkbox" data-col="${id}" ${index<0?'':'checked'} ${id==='name'?'disabled':''}>${columns[id]}</label>
    ${index>0?['up','down'].map((dir,k)=>`<button data-order="${k?1:-1}" data-col="${id}" aria-label="${columns[id]} ${k?'↓':'↑'}" ${k?index===layout.columns.length-1?'disabled':'':i===1?'disabled':''}>${icon(dir,15)}</button>`).join(''):''}</div>`;
  };
  const names={...columns,priority:TR('Dringlichkeit','Priority')};
  const toggle=(id,de,en)=>`<label class="pref"><input type="checkbox" data-pref="${id}" ${layout[id]?'checked':''}>${TR(de,en)}</label>`;
  dialog('layout',TR('Ansicht anpassen','Customize view'),`
    <label class="pref">${TR('Sortieren nach','Sort by')}
    <select id="sortby"><option value="">${TR('Scan-Reihenfolge','Scan order')}</option>
      ${Object.entries(names).map(([k,v])=>`<option value="${k}" ${sort===k?'selected':''}>${v}</option>`).join('')}
    </select></label>
    <h3>${TR('Spalten','Columns')}</h3>
    ${[...layout.columns,...columnKeys.filter(id=>!layout.columns.includes(id))].map(row).join('')}
    ${toggle('follow','Nach dem Commit zum nächsten offenen Repo','Select next pending repo after commit')}
    ${native?toggle('auto','Beim Zurückkehren lokal neu einlesen','Rescan locally on returning to the app'):''}
    <div class="dialogfoot">${button('defaults','refresh',TR('Zurücksetzen','Reset'))}${button('dismiss','check',TR('Fertig','Done'),false,'primary')}</div>`);
  const changed=target=>{
    const {col,order,pref}=target.dataset;
    if (order) {
      const i=layout.columns.indexOf(col),j=i+Number(order);
      if (j>0&&j<layout.columns.length) [layout.columns[i],layout.columns[j]]=[layout.columns[j],layout.columns[i]];
    } else if (col && col!=='name') {
      layout.columns=target.checked?[...layout.columns,col]:layout.columns.filter(c=>c!==col);
    } else if (pref) layout[pref]=target.checked;
    else if (target.id==='sortby'){sort=target.value;direction=['date','outgoing'].includes(sort)?-1:1;}
    saveLayout();render(true);
    if (col) {layoutDialog();modal.querySelector(`input[data-col="${col}"]`)?.focus();}
  };
  for (const field of modal.querySelectorAll('input,select,button[data-order]')){
    field.addEventListener(field.matches('button')?'click':'change',()=>changed(field));
  }
}

function windowRows(rows,renderRow){
  const listing=$('#listing'),body=listing.querySelector('tbody');
  const step=parseFloat(getComputedStyle(app).getPropertyValue('--row'));
  let start=-1,end=-1;
  const draw=()=>{
    const first=Math.max(0,Math.floor(listing.scrollTop/step)-12);
    const stop=Math.min(rows.length,first+Math.ceil(listing.clientHeight/step)+26);
    if (first===start && end===stop) return;
    start=first;end=stop;
    const selectedRow=document.activeElement.closest('tr[data-row]')?.dataset.row;
    body.innerHTML=rows.slice(first,stop).map(renderRow).join('');
    for (const [pos,n] of [['prepend',first],['append',rows.length-stop]]){
      if (!n) continue;
      const space=document.createElement('tr');
      space.setAttribute('aria-hidden','true');
      space.style.height=n*step+'px';
      body[pos](space);
    }
    Array.from(body.querySelectorAll('tr[data-row]')).forEach((row,i)=>row.setAttribute('aria-rowindex',first+i+2));
    if (selectedRow) body.querySelector(`tr[data-row="${selectedRow}"] button`)?.focus({preventScroll:true});
  };
  virtual={draw,show(index){
    const i=rows.indexOf(index);
    if (i<0) return;
    if (i*step<listing.scrollTop || (i+1)*step>listing.scrollTop+listing.clientHeight-38)
      listing.scrollTop=Math.max(0,i*step-listing.clientHeight/2);
    draw();
  }};
  draw();
}

function activity(text) {
  events.unshift([new Date().toLocaleTimeString(lang),text]);
  if (events.length>80) events.pop();
  if (!$('#activity').hidden) drawActivity();
}
function drawActivity(){
  $('#activity').innerHTML=`<div>${button('log','x',TR('Schließen','Close'),true)}<h3>${TR('Protokoll','Activity')}</h3></div>`+
    events.map(([time,text])=>`<p><code>${time}</code> ${escape(text)}</p>`).join('');
}
function fingerprint(r){
  return JSON.stringify([r.branch,r.oid,r.files,r.stashes,r.operation,r.modules,r.access,r.branches,r.remotes]);
}
function trackChanges(next,reset){
  if (next.phase!=='complete') return;
  detailCache.clear();
  const now=new Map(next.repos.map(r=>[r.name,fingerprint(r)]));
  if (reset || !firstScan) firstScan=now;
  changedNames=new Set([...now].filter(([name,value])=>firstScan.get(name)!==value).map(([name])=>name));
}
function loadDetails(r) {
  clearTimeout(detailTimer);
  const node=$('#extra-details');
  if (!node || !native || scanning || source.phase!=='complete' || r.unknown) return;
  const repo=active,time=source.time;
  async function show(){
    try {
      const key=time+'-'+repo+'-'+lang;
      if (!detailCache.has(key)) detailCache.set(key,native.invoke('repo_details',{repo,time,de:lang==='de'}));
      const d=await detailCache.get(key);
      if (!node.isConnected || source.time!==time || repo!==active || !d) return;
      const group=(title,rows)=>rows.length ? `<hr><h3>${title}</h3><div class="timeline">${rows.map(([id,text])=>`<div><span>${escape(text)}</span><code>${escape(id)}</code></div>`).join('')}</div>`:'';
      node.innerHTML=(r.stashes?`<hr><button class="outlined" data-action="shelf">${icon('box',16)}${TR('Stashes verwalten','Manage stashes')} <kbd>Z</kbd></button>`:'')+
        group('Stashes',d.stashes)+group(TR('Letzte Commits','Recent commits'),d.commits)+
        (d.worktrees.length>1||d.topology?.worktreesError?group('Worktrees',d.worktrees):'')+group(TR('Submodule','Submodules'),d.modules);
    } catch { if (node.isConnected) node.textContent=TR('Zusatzinformationen nicht verfügbar.','Details unavailable.'); }
  }
  if (detailCache.has(time+'-'+repo+'-'+lang)) show(); else detailTimer=setTimeout(show,110);
}

function nextReview(){
  const rows=visible(),i=rows.indexOf(active);
  const next=rows.slice(i+1).concat(rows.slice(0,i)).find(n=>source.repos[n].review);
  if (next!==undefined) showRepo(next,true);
}

function setupWorkspace(){
  setupPanes();
  if (!native) return;
  window.__TAURI__.event?.listen('project-drop',({payload})=>{
    if (editor || scanning || modal.open) return;
    if (payload) readFolder(true,payload);
    else dialog('drop',TR('Projektordner öffnen','Open folder'),`<p>${TR('Bitte einen einzelnen Ordner ablegen.','Drop a single folder.')}</p>`);
  });
  window.addEventListener('focus',()=>{
    clearTimeout(refreshTimer);
    refreshTimer=setTimeout(()=>{
      if (layout.auto && !smoke && !scanning && !editor && !modal.open && !selected.size && source.phase==='complete') readFolder(false);
    },350);
  });
}

function inventoryDialog(){
  if (!native||scanning||source.phase!=='complete') return;
  const title=TR('Rechnervergleich','Compare scans');
  dialog('inventory',title,`<p>${TR('Speichere alle Repos des Ordners als JSON oder vergleiche sie mit einer vollständigen Rust-Messung. Die Datei enthält relative Namen, Branches und Git-Stände. Vertraulich aufbewahren.','Save all repositories as JSON or compare them with a complete Rust scan. The file contains relative names, branches and Git states. Keep it private.')}</p>
    <p>${TR('Verglichen werden Git-Stände, Arbeitskopien und Submodule. Dateiinhalte bleiben lokal.','Checks Git state, worktrees and submodules. File contents stay local.')}</p>
    <div class="ssh-peer">
      <label for="ssh-peer">${TR('Anderer Rechner über SSH','Other computer over SSH')}</label>
      <input id="ssh-peer" placeholder="host:~/projects" autocomplete="off" spellcheck="false">
      <button id="read-ssh" class="outlined" disabled>${TR('Vergleichen…','Compare…')}</button>
      <small>${TR('Nur Host für denselben Ordner unter deinem Benutzerverzeichnis. Auf dem Ziel muss gmf-rs im Suchpfad liegen.','Enter just a host for the same home-relative folder. The peer must have gmf-rs on its PATH.')}</small>
    </div>
    <div class="dialogfoot"><button id="save-inventory" class="outlined">${TR('Stand speichern…','Save scan…')}</button>
      <button id="read-inventory" class="primary">${TR('Mit Datei vergleichen…','Compare with file…')}</button></div>`);
  const peer=$('#ssh-peer'),start=$('#read-ssh');
  peer.oninput=()=>{start.disabled=!peer.value.trim();};
  peer.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();start.click();}};
  for (const mode of ['save-inventory','read-inventory','read-ssh']){
    $('#'+mode).onclick=async()=>{
      const save=mode==='save-inventory',ssh=mode==='read-ssh',target=peer.value.trim();
      publicationWait(title,ssh?TR('SSH-Vergleich wird vorbereitet…','Preparing SSH comparison…'):TR('Datei auswählen…','Choose a file…'));
      try{
        const data=ssh?await native.invoke('compare_ssh',{time:source.time,target,de:lang==='de'}):await native.invoke('inventory_file',{time:source.time,save});
        if (data===null) {modal.close();return;}
        const labels={unknown:TR('Prüfung unvollständig','Incomplete inspection'),work:TR('Arbeitsstand prüfen','Review working tree'),
          endpoint_incomparable:TR('Zielkennungen nicht vergleichbar','Endpoint identifiers not comparable'),
          head:'HEAD',worktrees:'Worktrees',remotes:'Remotes',branches:'Branches',stashes:'Stashes',modules:TR('Submodule','Submodules'),
          sync:TR('Gemeinsamer Sync-Bedarf','Shared sync difference'),here:TR('Nur hier','Only here'),there:TR('Nur dort','Only there')};
        const note=save?TR('Stand gespeichert.','Scan saved.'):data.length?data.length+TR(' Repos zu prüfen',' repositories to review'):TR('Keine Auffälligkeiten in den verglichenen Merkmalen.','No issues in the compared fields.');
        const rows=save?'':data.map(row=>`<div class="branchline"><div><strong>${escape(row.name)}</strong><small>${row.reasons.map(k=>labels[k]).join(' · ')}</small></div></div>`).join('');
        dialog('inventory',title,`<p>${note}</p>${rows}`);activity(note);
      }catch(error){
        if (error==='cancelled') {modal.close();return;}
        if (ssh) {
          const message=error==='target'?TR('Ziel als [Benutzer@]Host[:Ordner] angeben.','Specify [user@]host[:folder].'):TR('Vergleich fehlgeschlagen. Hostschlüssel, SSH-Anmeldung, Ordner und gmf-rs am Ziel prüfen.','Comparison failed. Check host key, SSH login, directory and gmf-rs on the peer.');
          dialog('inventory',title,`<p>${message}</p>`);return;
        }
        dialog('inventory',title,`<p>${save?error==='large'?TR('Stand größer als 32 MiB.','Scan exceeds 32 MiB.'):TR('Speichern fehlgeschlagen. Einen neuen, beschreibbaren Dateinamen wählen.','Save failed. Choose an unused writable filename.'):TR('Vollständige gmf.local.v1-Datei bis 32 MiB erforderlich.','Expected a complete gmf.local.v1 file up to 32 MiB.')}</p>`);
      }finally{publicationBusy=false;}
    };
  }
}
