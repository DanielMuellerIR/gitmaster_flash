'use strict';

// Auswahl und Text bleiben beim Wechsel von Datei, Vergleich und Ansicht erhalten.
// Schreibbefehle verwenden ausschließlich die Vorgangsnummern des Rust-Kerns.
let editor=null;
let splitDiff=false;

function editReason(error) {
  const messages={
    changed:TR('Branch, Datei oder Vormerkungen haben sich geändert. Bitte neu einlesen.','Branch, file or staging changed. Reload to review.'),
    selection:TR('Die Auswahl ist nicht mehr aktuell. Bitte neu einlesen.','The selection is out of date. Reload to review.'),
    locked:TR('Git bearbeitet gerade den Index oder kann ihn nicht sperren.','Git is using the index or cannot lock it.'),
    branch:TR('Zum Schreiben einen lokalen Branch auschecken.','Check out a local branch to make changes.'),
    index:TR('Besondere Indexeinträge. Bitte im Terminal prüfen.','Special index entries. Check in the terminal.'),
    intent:TR('Git enthält Platzhalter von „add -N“. Zuerst im Terminal auflösen.','Resolve Git add -N placeholders in the terminal first.'),
    case:TR('Groß- und Kleinschreibung kollidieren. Beide Pfade der Umbenennung auswählen.','File names differ only by case. Select both sides of the rename.'),
    operation:TR('Zuerst Konflikte oder den laufenden Git-Vorgang abschließen.','Resolve conflicts or finish the current Git operation first.'),
    hooks:TR('Git-Hooks sind aktiv. Diese Aktion im Terminal ausführen.','Git hooks are active. Run this action in the terminal.'),
    signing:TR('Signierte Commits sind aktiviert. Bitte im Terminal committen.','Commit signing is enabled. Commit in the terminal.'),
    identity:TR('Commit nicht erstellt. Git-Name und E-Mail prüfen.','Cannot create commit. Check your Git name and email.'),
    unsupported:TR('Diese Arbeitskopie unterstützt nur die Vorschau.','Only the preview is available for this working copy.'),
    message:TR('Eine Commit-Nachricht mit höchstens 16 KiB eingeben.','Enter a commit message of up to 16 KiB.'),
    path:TR('Nur reguläre Dateien werden unterstützt.','Only regular files are supported.'),
    large:TR('Vorschau zu groß. Grenze je Vergleich sind 512 KiB und 4.000 Zeilen.','Preview too large. Each comparison is limited to 512 KiB and 4,000 lines.'),
    refresh:TR('Vormerkung geändert. Neu einlesen, um den Stand zu prüfen.','Staging changed. Reload to check the result.'),
    uncertain:TR('Ausgang unklar. Vor einem neuen Versuch den Git-Verlauf prüfen.','Outcome uncertain. Check Git history before retrying.'),
  };
  return messages[error] || TR('Git konnte die Aktion nicht abschließen. Bitte neu einlesen.','Git could not finish this action. Reload to review.');
}

// Zeilen nur innerhalb eines echten Diff-Abschnitts ausrichten. Dadurch bleiben
// Pfadköpfe, Leerzeichen, EOF-Hinweise und Text mit führenden + und - eindeutig.
function renderPatch(diff,split) {
  const rows=[];
  let old=0, next=0, hunk=false, deleted=[], added=[];
  const cell=(n,text,style)=>`<div class="patch-cell ${style}"><i>${n}</i><span>${escape(text)}</span></div>`;
  const flush=()=>{
    for (let i=0;i<Math.max(deleted.length,added.length);i++) {
      rows.push(`<div class="patch-pair">${deleted[i]||'<div></div>'}${added[i]||'<div></div>'}</div>`);
    }
    deleted=[]; added=[];
  };
  const lines=diff.text.split('\n');
  if (lines.at(-1)==='') lines.pop();
  for (const line of lines) {
    const header=line.match(/^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/);
    if (header) {
      flush(); hunk=true; old=+header[1]; next=+header[2];
      rows.push(`<div class="patch-hunk">${escape(line)}</div>`);
    } else if (hunk && /^[ +\-]/.test(line)) {
      const del=line[0]==='-', add=line[0]==='+';
      const left=add?'':old++, right=del?'':next++;
      if (!split) {
        rows.push(`<div class="patch-cell ${add?'add':del?'del':''}"><i>${left}</i><i>${right}</i><span>${escape(line)}</span></div>`);
      } else if (del) deleted.push(cell(left,line,'del'));
      else if (add) added.push(cell(right,line,'add'));
      else {
        flush();
        rows.push(`<div class="patch-pair">${cell(left,line,'')}${cell(right,line,'')}</div>`);
      }
    } else if (!line.startsWith('diff --git ') && !line.startsWith('index ') &&
               !line.startsWith('--- ') && !line.startsWith('+++ ')) {
      flush();
      rows.push(`<div class="patch-meta">${escape(line)}</div>`);
    }
  }
  flush();
  if (diff.binary) return `<p>${TR('Binärdatei · Kein Textvergleich möglich.','Binary file · No text comparison available.')}</p>`;
  return rows.join('') || `<p>${TR('Keine Unterschiede in dieser Ansicht.','No differences in this view.')}</p>`;
}

function editMessage(text,problem=false) {
  const notice=$('#edit-notice');
  notice.classList.toggle('orange',problem);
  notice.textContent=text;
}

function updateCommit() {
  const s=editor, n=s.picked.size;
  $('#commit-count').textContent=TR(`${n} für Commit ausgewählt`,`${n} selected for commit`);
  $('#commit-local').disabled=s.busy || !!s.stale || !!s.data?.blocked || !!s.data?.commitBlocked || !n || !$('#commit-text').value.trim();
}

function drawFiles() {
  const s=editor, files=s.data.files;
  const list=$('#edit-files'), prior=list.scrollTop;
  const group=(layer,label)=>{
    const staged=layer==='staged';
    const items=files.map((f,i)=>{
      if (!f[layer]) return '';
      const active=i===s.file && (s.layer===layer || (s.layer==='total' && (staged?!f.unstaged:true)));
      const mark=staged?`<input type="checkbox" data-pick="${i}" ${s.picked.has(f.name)?'checked':''}
        aria-label="${escape(TR('Für Commit auswählen','Select for commit')+' · '+f.name)}">`:icon('file',15);
      return `<div class="change-row ${active?'chosen':''}">${mark}
        <button data-edit="file" data-index="${i}" data-layer="${layer}" aria-pressed="${active}" title="${escape(f.name)}">
          <span dir="auto">${escape(f.name).replaceAll('/','/<wbr>')}</span><b class="${f.code==='D'?'red':['U','A'].includes(f.code)?'green':'orange'}">${escape(f.code)}</b>
        </button></div>`;
    }).filter(Boolean);
    return `<div class="change-group"><h3>${label} <em>${items.length}</em></h3>
      ${staged&&items.length?`<button data-edit="pick" class="pick-all">${items.length===s.picked.size?TR('Keine','None'):TR('Alle','All')}</button>`:''}</div>
      ${items.join('')||`<p>${staged?TR('Noch nichts vorgemerkt.','Nothing staged yet.'):TR('Keine weiteren Änderungen.','No further changes.')}</p>`}`;
  };
  list.innerHTML=group('unstaged',TR('Arbeitsverzeichnis','Working tree'))+
    group('staged',TR('Vorgemerkt','Staged'));
  list.scrollTop=prior;
  updateCommit();
}

function drawLayer() {
  const s=editor, f=s.data.files[s.file];
  $('#edit-path').textContent=f?.name || '—';
  $('#edit-path').title=f?.name || '';
  const tab=(layer,text)=>`<button data-edit="layer" data-layer="${layer}" aria-pressed="${s.layer===layer}">${text}</button>`;
  $('#edit-layers').innerHTML=f ? tab('total',TR('Gesamt','Total'))+
    (f.staged?tab('staged',TR('Vorgemerkt','Staged')):'')+
    (f.unstaged?tab('unstaged',TR('Nicht vorgemerkt','Unstaged')):''):'';
  const stage=s.layer!=='staged';
  const action=$('#toggle-stage');
  action.hidden=!f || !!s.data.blocked || (stage && !f.unstaged) || s.layer==='total';
  action.disabled=!s.request || s.busy || s.stale;
  action.innerHTML=stage ? icon('plus')+ (f?.staged?TR('Vormerkung ersetzen','Replace staged version'):TR('Vormerken','Stage file')):
    icon('minus')+TR('Vormerkung aufheben','Unstage file');
}

async function editDiff(file,layer,focus='') {
  const s=editor, seq=++s.sequence;
  s.request=null; s.file=file; s.layer=layer; s.diff=null;
  drawFiles(); drawLayer();
  if (focus==='file') {
    const target=$('#edit-files .chosen button');
    target?.focus({preventScroll:true}); target?.scrollIntoView({block:'nearest'});
  } else if (focus==='layer') $('#edit-layers [aria-pressed=true]')?.focus();
  const panel=$('#edit-patch');
  panel.scrollTop=0; panel.scrollLeft=0;
  panel.innerHTML=`<p>${TR('Lese Vergleich…','Reading changes…')}</p>`;
  if (!s.data.files.length) {
    panel.innerHTML=`<p>${TR('Keine lokalen Änderungen.','No local changes.')}</p>`;
    return;
  }
  try {
    const [request,diff]=await native.invoke('change_diff',{id:s.id,file,layer});
    if (s!==editor || seq!==s.sequence) return;
    s.request=request; s.diff=diff;
    panel.innerHTML=renderPatch(diff,splitDiff);
    drawLayer();
  } catch (error) {
    if (s!==editor || seq!==s.sequence) return;
    panel.innerHTML=`<p class="orange">${editReason(error)}</p>`;
    if (['changed','selection'].includes(error)) {s.stale=true; updateCommit();}
  }
}

function updateView([id,data],name,preferred) {
  const s=editor;
  s.id=id; s.data=data;
  s.picked=new Set(data.files.filter(f=>f.staged && s.picked.has(f.name)).map(f=>f.name));
  const file=Math.max(0,data.files.findIndex(f=>f.name===name));
  const f=data.files[file];
  $('#edit-branch').textContent=data.branch;
  $('#modal-title').textContent=data.name;
  if (data.blocked || data.commitBlocked) editMessage(editReason(data.blocked || data.commitBlocked),true);
  return editDiff(file,f?.[preferred]?preferred:f?.unstaged?'unstaged':'staged');
}

function editBusy(value) {
  editor.busy=value;
  $('#edit-main').inert=value;
  $('#edit-footer').inert=value;
  modal.querySelector('[data-action="dismiss"]').disabled=value;
  $('#edit-reload').disabled=value;
  updateCommit();
}

async function reloadChanges(name) {
  const s=editor;
  editBusy(true);
  editMessage(TR('Lese Arbeitsverzeichnis…','Reading working tree…'));
  try {
    const result=await native.invoke('open_changes',{time:source.time,repo:s.repo});
    s.picked.clear();
    s.stale=false;
    editMessage(TR('Vorgemerkte Dateien für den Commit ankreuzen.','Check staged files to include in the commit.'));
    await updateView(result,name);
  } catch (error) {
    s.stale=true;
    editMessage(editReason(error),true);
  } finally {
    editBusy(false);
    if (s.data) drawLayer();
  }
}

async function changeStage() {
  const s=editor;
  if (!s.request || s.stale || s.busy) return;
  const stage=s.layer!=='staged', file=s.data.files[s.file];
  editBusy(true);
  editMessage(stage?TR('Merke Datei vor…','Staging file…'):TR('Hebe Vormerkung auf…','Unstaging file…'));
  try {
    const next=await native.invoke('stage_change',{id:s.id,request:s.request,stage,de:lang==='de'});
    if (next===null) {
      editMessage(TR('Abgebrochen. Keine Änderung.','Cancelled. Nothing changed.'));
      await editDiff(s.file,s.layer);
    } else {
      s.dirty=true;
      if (stage) s.picked.add(file.name); else s.picked.delete(file.name);
      editMessage(stage?TR('Vorgemerkt und für den Commit ausgewählt.','Staged and selected for commit.'):
        TR('Vormerkung aufgehoben. Arbeitsdatei unverändert.','Unstaged. Working file unchanged.'));
      await updateView(next,file.name,stage?'staged':'unstaged');
    }
  } catch (error) {
    s.stale=true; s.dirty=true;
    editMessage(editReason(error),true);
  } finally {
    editBusy(false); drawLayer();
    $('#edit-files .chosen button')?.focus();
  }
}

async function commitLocal() {
  if ($('#commit-local').disabled) return;
  const s=editor, message=$('#commit-text').value;
  const files=s.data.files.flatMap((f,i)=>f.staged && s.picked.has(f.name)?[i]:[]);
  editBusy(true);
  editMessage(TR('Warte auf Bestätigung…','Waiting for confirmation…'));
  try {
    const oid=await native.invoke('commit_changes',{id:s.id,files,message,de:lang==='de'});
    if (oid===null) {
      editMessage(TR('Abgebrochen. Die Auswahl bleibt erhalten.','Cancelled. The selection is unchanged.'));
      editBusy(false);
      return;
    }
    editor=null;
    dialog('committed',TR('Commit erstellt','Commit created'),
      `<div class="commit-ok">${icon('circle',26)}<div><strong>${escape(s.data.name)} · ${escape(s.data.branch)}</strong>
        <p>${escape(message.trim().split('\n')[0])}</p><code>${escape(oid)}</code></div></div>
        <p>${TR('Lokal gespeichert. Es wurde nichts hochgeladen.','Saved locally. Nothing was pushed.')}</p>
        <div class="dialogfoot">${button('dismiss','check',TR('Fertig','Done'),false,'primary')}</div>`);
    await readFolder(false);
  } catch (error) {
    if (editor!==s) return;
    s.stale=true;s.dirty=true;
    editMessage(editReason(error),true);
    editBusy(false); drawLayer();
  }
}

function closeEditor() {
  if (!editor || editor.busy) return;
  const refresh=editor.dirty;
  editor=null;
  modal.close();
  if (refresh) readFolder(false);
}

async function openEditor(name='') {
  editor={repo:active,picked:new Set(),sequence:0,busy:false,dirty:false};
  dialog('changes',current().name,`<div id="edit-head">
      ${icon('branch')}<code id="edit-branch"></code>
      <button id="edit-reload" data-edit="reload" title="${TR('Neu einlesen','Reload')}" aria-label="${TR('Neu einlesen','Reload')}">${icon('refresh',15)}</button></div>
    <div id="edit-main"><section id="edit-files" aria-label="${TR('Dateien','Files')}"></section>
      <section id="edit-preview">
        <div class="edit-bar"><strong id="edit-path"></strong>
          <button data-edit="split" aria-pressed="${splitDiff}">${icon('panel',15)}${TR('Nebeneinander','Side by side')}</button></div>
        <div class="edit-bar"><div id="edit-layers"></div>
          <button data-edit="stage" class="outlined" id="toggle-stage" hidden></button></div>
        <div id="edit-patch" tabindex="0" aria-label="${TR('Dateivergleich','File comparison')}"></div>
      </section>
    </div>
    <div id="edit-footer">
      <div><label for="commit-text">${TR('Commit-Nachricht','Commit message')}</label>
        <span id="commit-count"></span></div>
      <textarea id="commit-text" rows="2" placeholder="${TR('Was hat sich geändert?','What changed?')}"></textarea>
      <button class="primary" data-edit="commit" id="commit-local" disabled>${icon('commit')}${TR('Commit erstellen…','Create commit…')}</button>
    </div>
    <div id="edit-notice" role="status"></div>`);
  const scope=$('#edit-main').parentElement;
  $('#commit-text').addEventListener('input',updateCommit);
  $('#commit-text').addEventListener('keydown',event=>{
    if (event.key==='Enter' && (event.metaKey || event.ctrlKey) && !event.isComposing) {
      event.preventDefault(); commitLocal();
    }
  });
  $('#edit-files').addEventListener('change',e=>{
    if (!e.target.matches('[data-pick]')) return;
    const s=editor, file=s.data.files[+e.target.dataset.pick];
    if (e.target.checked) s.picked.add(file.name); else s.picked.delete(file.name);
    drawFiles(); $('#edit-files [data-pick="'+e.target.dataset.pick+'"]')?.focus();
  });
  const click=e=>{
    const target=e.target.closest('[data-edit]');
    if (!target || !editor || editor.busy) return;
    const s=editor, {edit,index,layer}=target.dataset;
    switch(edit) {
      case 'file': editDiff(+index,layer,'file'); break;
      case 'layer': editDiff(s.file,layer,'layer'); break;
      case 'stage': changeStage(); break;
      case 'commit': commitLocal(); break;
      case 'reload': reloadChanges(s.data?.files[s.file]?.name); break;
      case 'pick': {
        const paths=s.data.files.filter(f=>f.staged).map(f=>f.name);
        s.picked=new Set(paths.length===s.picked.size?[]:paths);
        drawFiles();$('.pick-all')?.focus();break;
      }
      case 'split':
        splitDiff=!splitDiff;
        target.setAttribute('aria-pressed',String(splitDiff));
        if (s.diff) $('#edit-patch').innerHTML=renderPatch(s.diff,splitDiff);
        break;
    }
  };
  for (const container of ['#edit-main','#edit-footer','#edit-head']) scope.querySelector(container).addEventListener('click',click);
  await reloadChanges(name);
}
