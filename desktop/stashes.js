'use strict';

// Dateiauswahl für die Vorschau und Auswahl ganzer Stashes für eine
// Aktion sind unabhängig. Beim Öffnen ist keine Aktion vorausgewählt.
async function openShelf(){
  if (!native || editor || scanning || !current()?.stashes) return;
  const s=editor={shelf:true,repo:active,picked:new Set(),busy:false,sequence:0,pos:-1,
    scroll:$('#listing').scrollTop,left:$('#listing').scrollLeft,files:[]};
  app.classList.add('editing');
  app.classList.remove('show-nav');
  $('#top .tools').innerHTML=`<button id="edit-back" data-edit="back" class="outlined" title="Esc">${icon('back')}${TR('Übersicht','Overview')}</button>
    <strong id="edit-repo" data-tauri-drag-region>${escape(current().name)}</strong>
    <code id="edit-branch" data-tauri-drag-region>${escape(current().branch)}</code>`;
  const scope=$('#editor');
  scope.hidden=false;
  scope.innerHTML=`<div id="edit-main">
    <section id="edit-preview">
      <div class="edit-bar"><div class="edit-file-title">${icon('file',16)}<strong id="edit-path"></strong></div></div>
      <div class="edit-bar"><code id="shelf-current"></code><small>↑ ↓ · ${TR('Datei wechseln','Switch file')}</small></div>
      <div id="edit-patch" tabindex="0" role="region" aria-label="Diff"></div>
    </section>
    <aside id="edit-index">
      <div class="edit-index-title"><h2>Stashes</h2><small id="edit-position"></small></div>
      <div id="edit-files"></div>
      <div id="edit-footer">
        <small id="shelf-count"></small>
        <button disabled class="primary" data-mode="apply">${TR('Anwenden & behalten…','Apply & keep…')}</button>
        <button disabled class="outlined" data-mode="pop">${TR('Anwenden & löschen…','Apply & delete…')}</button>
        <button disabled class="red" data-mode="drop">${TR('Nur löschen…','Delete only…')}</button>
      </div>
    </aside>
  </div><div id="edit-notice" role="status"></div>`;
  editMessage(TR('Stashes werden gelesen…','Reading stashes…'));
  try{
    const [id,data]=await native.invoke('open_stashes',{time:source.time,repo:s.repo});
    if (s!==editor) return;
    s.id=id;
    s.data=data;
    const list=$('#edit-files');
    list.innerHTML=data.entries.map((entry,i)=>`<label class="shelf-entry">
      <input type="checkbox" value="${i}"><span><code>${escape(entry.selector)}</code> · ${escape(entry.oid.slice(0,8))}
      <strong>${escape(entry.subject)}</strong></span></label>`+
      entry.files.map((file,j)=>{
        const pos=s.files.push([i,j])-1;
        return `<div class="change-row">${icon('file',14)}
          <button data-pos="${pos}" aria-pressed="false"><span dir="auto">${escape(file.path)}</span>
          <b>${escape(file.untracked?'U':file.working||file.staged)}</b></button></div>`;
      }).join('')).join('');
    list.onchange=e=>{
      if (!e.target.matches('input') || s.busy) return;
      if (e.target.checked) s.picked.add(+e.target.value); else s.picked.delete(+e.target.value);
      shelfControls(s);
    };
    list.onclick=e=>{
      const b=e.target.closest('button[data-pos]');
      if (b && !s.busy) shelfFile(s,+b.dataset.pos);
    };
    $('#edit-footer').onclick=e=>{
      const action=e.target.closest('button[data-mode]');
      if (action) shelfAction(s,action.dataset.mode);
    };
    shelfControls(s);
    editMessage(data.entries.length?TR('Häkchen wählen ganze Stashes aus. Ein Klick auf eine Datei zeigt nur den Vergleich.','Checkboxes select entire stashes. Click a file to preview it.'):TR('Keine Stashes mehr vorhanden.','No stashes left.'));
    if (s.files.length) await shelfFile(s,0);
    if (s===editor) $('#edit-patch').focus({preventScroll:true});
  }catch(error){if (s===editor) editMessage(editReason(error),true);}
}

function shelfControls(s){
  $('#shelf-count').textContent=TR(`${s.picked.size} von ${s.data.entries.length} ausgewählt`,`${s.picked.size} of ${s.data.entries.length} selected`);
  for (const b of document.querySelectorAll('#edit-footer button')) b.disabled=s.busy || !s.picked.size;
  for (const input of document.querySelectorAll('#edit-files input,#edit-back')) input.disabled=s.busy;
}

async function shelfFile(s,pos){
  if (!s.files[pos] || s.busy || s!==editor) return;
  const [entry,file]=s.files[pos],seq=++s.sequence;
  const item=s.data.entries[entry],patch=$('#edit-patch');
  s.pos=pos;
  $('#edit-path').textContent=item.files[file].path;
  $('#shelf-current').textContent=item.selector+' · '+item.oid.slice(0,8);
  $('#edit-position').textContent=(pos+1)+' / '+s.files.length;
  for (const b of document.querySelectorAll('[data-pos]')){
    const chosen=+b.dataset.pos===pos;
    b.setAttribute('aria-pressed',String(chosen));
    b.parentNode.classList.toggle('chosen',chosen);
    if (chosen) b.scrollIntoView({block:'nearest'});
  }
  patch.textContent='…';
  try {
    const lines=await native.invoke('stash_diff',{id:s.id,entry,file,de:lang==='de'});
    if (s!==editor || seq!==s.sequence) return;
    patch.innerHTML=renderPatch({text:lines.join('\n')},false);
    patch.scrollTop=patch.scrollLeft=0;
  }catch(error){if (s===editor && seq===s.sequence) patch.textContent=editReason(error);}
}

async function shelfAction(s,mode){
  if (s!==editor || s.busy || !s.picked.size) return;
  s.busy=true;
  shelfControls(s);
  try{
    const result=await native.invoke('run_stash',{id:s.id,mode,indices:[...s.picked],de:lang==='de'});
    if (!result) return;
    const [report,message]=result;
    const note=`${report.completed} / ${s.picked.size} · ${message}`;
    leaveEditor();
    activity(s.data.name+' · '+note);
    await readFolder(false);
    dialog('stash-result','Stashes',`<p>${escape(note)}</p>`);
  }catch(error){
    const why={
      dirty:TR('Zum Anwenden einen sauberen lokalen Branch wählen. Änderungen zuvor sichern.','Choose a clean local branch to apply. Save changes first.'),
      overlap:TR('Mehrere Stashes ändern denselben Pfad. Einzeln anwenden und dazwischen sichern.','Several stashes affect the same path. Apply individually and save between steps.'),
      collision:TR('Datei oder Verknüpfung im Weg. Auch ignorierte Dateien prüfen.','Path or link in the way. Check ignored files too.'),
      long:TR('Zu viele Pfade für die Systemabfrage. Kleinere Auswahl verwenden.','Too many paths for confirmation. Choose fewer stashes.')
    };
    if (error==='uncertain') s.dirty=true;
    editMessage(why[error] || editReason(error),true);
  }finally{if(s===editor){s.busy=false;shelfControls(s);}}
}

function shelfKey(e,k,mod){
  if (mod || editor.busy) return;
  if (k==='escape'){e.preventDefault();closeEditor();}
  else if (k==='arrowdown' || k==='arrowup'){
    e.preventDefault();
    shelfFile(editor,editor.pos+(k==='arrowdown'?1:-1));
  }
}
