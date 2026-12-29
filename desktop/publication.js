'use strict';

// Die Ansicht sendet nur Indizes und die zuletzt erhaltene Vorgangsnummer.
// Freigaben, Zieladressen und Git-Aufrufe bleiben im nativen Prozess.
let publicationBusy=false;
let publicationId=null;

function publicationReason(reason) {
  const messages={
    branch:TR('Kein prüfbarer lokaler Branch.','No verifiable local branch.'),
    target:TR('GitHub-Ziel fehlt, ist mehrdeutig oder nicht unterstützt.','Missing, ambiguous or unsupported GitHub target.'),
    duplicate:TR('Zielbranch mehrfach ausgewählt.','Target branch selected more than once.'),
    missing:TR('Kein gespeicherter Zielbranch. Zuerst abrufen.','No stored target branch. Fetch first.'),
    behind:TR('Eingehende Commits prüfen. Nur Fast-Forward ist erlaubt.','Review incoming commits. Only fast-forward is allowed.'),
    dirty:TR('Arbeitsbaum, Index oder Git-Vorgang noch offen.','Working tree, index or Git operation needs attention.'),
    unsupported:TR('Sonderkonfiguration oder verknüpfter Worktree. Im Terminal prüfen.','Custom configuration or linked worktree. Review in the terminal.'),
    submodule:TR('Das Repo enthält Submodule. Deren Stand im Terminal prüfen.','This repository contains submodules. Check them in the terminal.'),
    index:TR('Nicht alle Dateien lassen sich prüfen. Index-Markierungen kontrollieren.','Some files cannot be checked. Review the index flags.'),
    lfs:TR('Git-LFS-Verweis gefunden. Zum Hochladen Git LFS verwenden.','Git LFS pointer detected. Use Git LFS to upload these files.'),
    excluded:TR('Die Historie berührt einen ausgeschlossenen Pfad.','History touches an excluded path.'),
    history:TR('Ausgehende Historie nicht vollständig lesbar.','Cannot read the complete outgoing history.'),
    current:TR('Kein ausstehender Dateistand.','No pending content.'),
    config:TR('Konfiguration nicht lesbar.','Cannot read configuration.'),
    changed:TR('Stand oder Ziel geändert. Abrufen und erneut prüfen.','State or target changed. Fetch and review again.'),
    fetch:TR('Abruf fehlgeschlagen. Branch und Anmeldung prüfen.','Fetch failed. Check the branch and credentials.'),
    scratch:TR('Temporäre Prüfung nicht verfügbar.','Cannot create a temporary inspection repository.'),
    skipped:TR('Ausgelassen','Skipped'),
    cancelled:TR('Prüfung abgebrochen. Nichts gesendet.','Check cancelled. Nothing sent.'),
    selection:TR('Auswahl abgelaufen. Vorschau neu öffnen.','Selection expired. Reopen the preview.'),
    sent:TR('Veröffentlicht','Published'),
    sentStale:TR('Veröffentlicht. Lokalen Remote-Stand neu abrufen.','Published. Fetch the tracking branch again.'),
    uncertain:TR('Ausgang unklar. Vor einem weiteren Versuch GitHub prüfen.','Outcome uncertain. Check GitHub before retrying.'),
  };
  return messages[reason] || TR('Prüfung fehlgeschlagen.','Inspection failed.');
}

function publicationWait(title,description) {
  publicationBusy=true;
  dialog('publication',title,`<p role="status">${description}</p>`);
  modal.querySelector('[data-action="dismiss"]').disabled=true;
}

function publicationMessage(message) {
  dialog('publication','GitHub',`<p role="status">${message}</p>
    <div class="dialogfoot">${button('dismiss','check',TR('Zurück zur Liste','Back to list'))}</div>`);
}

async function publicationPreview(indices) {
  publicationWait(TR('GitHub-Vorschau','GitHub preview'),
    TR('Lese ausgehende Commits und Dateien lokal…','Reading outgoing commits and files locally…'));
  try {
    const [id,batch]=await native.invoke('preview_publication',{time:source.time,indices});
    showPublication(id,batch.entries,false);
  } catch (error) {
    publicationMessage(publicationReason(error));
  } finally { publicationBusy=false; }
}

function showPublication(id,entries,verified) {
  publicationId=id;
  const onScreen=new Set(visible());
  const hidden=entries.filter(item=>!onScreen.has(item.index)).length;
  const ready=entries.filter(item=>!item.reason && (!verified || item.checked));
  const articles=entries.map(item=>{
    const checked=item.checked && !item.reason;
    const label=item.reason?publicationReason(item.reason):checked?TR('Geprüft','Verified'):TR('Nur lokal geprüft','Local check only');
    const paths=item.files.map(path=>`<li><code>${escape(path)}</code></li>`).join('');
    const commits=item.commits.map(([oid,text])=>`<li><code>${escape(oid.slice(0,8))}</code> ${escape(text)}</li>`).join('');
    return `<article class="publication-item">
      <div class="detailrow">
        ${!verified && !item.reason ? `<input type="checkbox" checked value="${item.index}" aria-label="${escape(item.name)}">` : icon(checked?'circle':'info')}
        <strong>${escape(item.name)}</strong>
        ${onScreen.has(item.index)?'':`<small>${TR('Ausgefiltert','Filtered out')}</small>`}
      </div>
      <code class="destination">${escape(item.project?'github.com/'+item.project:item.remote)} · ${escape(item.branch)}
        ${item.base?` · ${escape(item.base.slice(0,8))} → ${escape(item.head.slice(0,8))}`:''}</code>
      <p class="${item.reason?'orange':checked?'green':'dim'}">${label}</p>
      ${commits?`<details ${entries.length===1?'open':''}>
        <summary>${item.commits.length} Commits · ${item.files.length} ${TR('Dateien','files')}</summary>
        <ol>${commits}</ol><ul>${paths}</ul></details>`:''}</article>`;
  }).join('');
  const title=verified?TR('GitHub-Prüfung','GitHub check'):TR('GitHub-Vorschau','GitHub preview');
  const explanation=verified?TR('Nur geprüfte Einträge werden zur Bestätigung vorgelegt. Vor jedem Push wird der Zielbranch erneut abgerufen.',
    'Only verified entries will be presented for confirmation. Each target branch is fetched again before pushing.'):
    TR('Lokaler Stand. Nur markierte Ziele werden bei GitHub abgefragt. Dabei wird nichts veröffentlicht.',
       'Local data. Only checked targets will be contacted on GitHub. This step publishes nothing.');
  const action=verified?'send-targets':'check-targets';
  const label=verified?TR('Veröffentlichung bestätigen…','Confirm publication…'):TR('Bei GitHub prüfen','Check on GitHub');
  dialog('publication',title+' · '+entries.length,`<p>${explanation}</p>
    ${hidden?`<p class="orange">${hidden} ${TR('in der Liste ausgeblendet','hidden in the list')}</p>`:''}
    <section class="publication-list">${articles}</section>
    <div class="dialogfoot">${button('dismiss','x',TR('Abbrechen','Cancel'))}
      ${ready.length?`<button data-action="${action}" class="primary">${icon(verified?'cloud':'git')}<span>${label} (<span data-count>${ready.length}</span>)</span></button>`:''}</div>`);
  if (!verified && ready.length) {
    const control=modal.querySelector('[data-action="check-targets"]');
    modal.querySelector('.publication-list').addEventListener('change',()=>{
      const count=publicationSelection().length;
      control.querySelector('[data-count]').textContent=count;
      control.disabled=!count;
    });
  }
}

function publicationSelection() {
  return [...modal.querySelectorAll('input:checked')].map(box=>Number(box.value));
}

function publicationProgress(checking) {
  const progress=new native.Channel();
  const status=modal.querySelector('[role="status"]');
  const step=checking?TR('Prüfe','Checking'):TR('Übertrage','Publishing');
  progress.onmessage=([position,total,name])=>{
    status.textContent=`${step} ${position} / ${total} · ${name}`;
  };
  if (checking) {
    status.insertAdjacentHTML('afterend',`<div class="dialogfoot">
      ${button('cancel-check','x',TR('Prüfung abbrechen','Cancel check'))}</div>`);
    const stop=modal.querySelector('[data-action="cancel-check"]');
    stop.addEventListener('click',async event=>{
      event.stopPropagation();
      stop.disabled=true;
      try {
        await native.invoke('cancel_scan');
      } catch {
        stop.disabled=false;
      }
    });
    stop.focus();
  }
  return progress;
}

async function checkTargets() {
  const indices=publicationSelection();
  if (!indices.length) return;
  publicationWait(TR('GitHub prüfen','Check GitHub'),
    TR('Rufe die ausgewählten Zielbranches ab…','Fetching selected target branches…'));
  try {
    const progress=publicationProgress(true);
    const [id,batch]=await native.invoke('check_publication',{id:publicationId,indices,progress});
    showPublication(id,batch.entries,true);
  } catch (error) {
    publicationMessage(publicationReason(error));
  } finally { publicationBusy=false; }
}

async function sendTargets() {
  publicationWait('GitHub',TR('Warte auf Bestätigung und Übertragung…','Waiting for confirmation and transfer…'));
  try {
    const progress=publicationProgress(false);
    const results=await native.invoke('confirm_publication',{id:publicationId,de:lang==='de',progress});
    if (results===null) {
      publicationMessage(TR('Abgebrochen. Nichts gesendet.','Cancelled. Nothing sent.'));
      return;
    }
    const rows=results.map(({name,status})=>`<article><strong>${escape(name)}</strong>
      <p class="${status==='sent'?'green':status==='uncertain'?'red':'orange'}">${publicationReason(status)}</p></article>`).join('');
    dialog('publication',TR('Veröffentlichung','Publication'),`<section class="publication-list">${rows}</section>
        <div class="dialogfoot">${button('dismiss','check',TR('Fertig','Done'),false,'primary')}</div>`);
    selected.clear();
    await readFolder(false);
  } catch {
    publicationMessage(publicationReason('uncertain'));
  } finally {
    publicationId=null;
    publicationBusy=false;
  }
}

// Jeder lokale Plan bleibt im nativen Prozess. Die Auswahl für einen Abruf
// umfasst nur die explizit angekreuzten, tatsächlich prüfbaren Branches.
function transferText(status) {
  const values={
    private: TR('Für den privaten Sync den Server in sync_remote_hosts eintragen.','Add the server to sync_remote_hosts for private sync.'),
    collision: TR('Eine lokale Datei blockiert den Fast-Forward. Auch ignorierte Dateien prüfen.','A local file blocks this fast-forward. Check ignored files too.'),
    fetched: TR('Tracking-Branch aktualisiert','Tracking branch updated'),
    pulled: TR('Fast-Forward übernommen','Fast-forward complete'),
    current: TR('Bereits aktuell','Already up to date'),
    target: TR('Ziel oder Historie für diese Aktion ungeeignet.','Target or history unsuitable for this action.'),
    missing: TR('Kein lokaler Tracking-Branch. Zuerst mit Git einrichten.','No local tracking branch. Set it up in Git first.'),
    uncertain: TR('Ausgang unklar. Vor einem weiteren Versuch Git-Stand prüfen.','Outcome uncertain. Inspect Git state before retrying.'),
    sent: TR('Zum Sync-Ziel gesendet','Sent to sync target'),
    sentStale: TR('Gesendet. Tracking-Branch neu abrufen.','Sent. Fetch the tracking branch again.'),
    skipped:TR('Übersprungen','Skipped'),
    fetch:TR('Abruf fehlgeschlagen. Kein neuer Stand belegt.','Fetch failed. No new state verified.')
  };
  return values[status]||publicationReason(status);
}

async function transferDialog(mode,remote) {
  if (!native||scanning||source.phase!=='complete') return;
  const action=mode==='refresh-all'?'fetch':mode;
  const all=mode==='refresh-all';
  const pairs=source.repos.flatMap((r,i)=>!all&&i!==active?[]:r.remotes.flatMap((m,j)=>
    (remote!==undefined?j===+remote:action==='fetch'||(m.sync&&!m.public))?[[i,j]]:[]));
  const title=action==='fetch'?TR('Remote-Stände abrufen','Fetch remote branches'):
    action==='pull'?TR('Fast-Forward übernehmen','Pull fast-forward'):TR('Zum Sync-Remote pushen','Push to sync remote');
  if (!pairs.length){
    dialog('transfer',title,`<p>${TR('Kein geeignetes Ziel im aktuellen Stand.','No matching target in this scan.')}</p>`);
    return;
  }
  publicationWait(title,TR('Prüfe die Ziele lokal…','Reviewing targets locally…'));
  try{
    const [id,steps]=await native.invoke('plan_transfers',{time:source.time,pairs,action});
    const names=steps.map(s=>source.repos[s.repo].name+' · '+source.repos[s.repo].remotes[s.remote].name);
    const articles=steps.map(({plan,reason},i)=>`<article class="publication-item">
      <label><input type="checkbox" data-plan="${i}" ${reason?'disabled':!all&&steps.length===1?'checked':''}><strong>${escape(names[i])}</strong></label>
      ${reason?`<p class="orange">${transferText(reason)}</p>`:`<p>${escape(plan.project)} · ${escape(plan.branch)}</p>
      <code>${escape(plan.base.slice(0,12))}${action!=='fetch'?` ${action==='pull'?'←':'→'} ${escape(plan.head.slice(0,12))}`:''}</code>
      ${plan.commits.length?`<details><summary>${plan.commits.length} Commits · ${plan.files.length} ${TR('Dateien','Files')}</summary>
      <ul>${[...plan.commits,...plan.files].map(t=>`<li>${escape(t)}</li>`).join('')}</ul></details>`:''}`}
      </article>`).join('');
    const why=all?TR('Alle Repos im Ordner, auch außerhalb des Filters. Wähle die Branches, die du abrufen möchtest.','All repositories, including hidden ones. Choose which branches to fetch.'):
      action==='fetch'?TR('Nur den aktuellen Branch abrufen. Arbeitsdateien bleiben erhalten.','Fetch the current branch only. Working files stay unchanged.'):
      TR('Vor der Übernahme wird der Serverstand erneut geprüft. Bei Abweichung zuerst abrufen.','The server tip will be checked again. Fetch first if it changed.');
    dialog('transfer',title,`<p>${why}</p><section class="publication-list">${articles}</section>
      <div class="dialogfoot">${steps.length>1?`<button id="all-targets">${TR('Alle geeigneten','All eligible')}</button>`:''}
      ${button('dismiss','x',TR('Abbrechen','Cancel'))}<button id="run-sync" class="primary"></button></div>`);
    const run=$('#run-sync');
    const chosen=()=>[...modal.querySelectorAll('input[data-plan]:checked')].map(n=>+n.dataset.plan);
    const update=()=>{run.disabled=!chosen().length;run.textContent=TR('Bestätigen…','Confirm…')+' ('+chosen().length+')';};
    for (const b of modal.querySelectorAll('input[data-plan]')) b.addEventListener('change',update);
    $('#all-targets')?.addEventListener('click',()=>{
      const inputs=[...modal.querySelectorAll('input[data-plan]:enabled')];
      const check=inputs.some(b=>!b.checked);
      for (const b of inputs) b.checked=check;
      update();
    });
    update();
    run.addEventListener('click',async()=>{
      const indices=chosen();
      publicationWait(title,TR('Warte auf Bestätigung…','Waiting for confirmation…'));
      const progress=new native.Channel();
      progress.onmessage=([n,total])=>{
        if (!publicationBusy || !modal.querySelector('[role="status"]')) return;
        modal.querySelector('[role="status"]').textContent=title+' · '+n+' / '+total;
        if (total>1 && !$('#cancel-sync')) {
          const b=document.createElement('button');b.id='cancel-sync';
          b.textContent=TR('Weitere Abrufe überspringen','Skip remaining fetches');
          b.onclick=()=>{b.disabled=true;native.invoke('cancel_scan');};modal.appendChild(b);
        }
      };
      try {
        const outcomes=await native.invoke('run_transfers',{id,indices,de:lang==='de',progress});
        if (!outcomes) {modal.close();return;}
        const lines=outcomes.map(([i,status])=>names[i]+' · '+transferText(status));
        for (const line of lines) activity(line);
        dialog('transfer',title,lines.map(t=>`<p>${escape(t)}</p>`).join(''));
        await readFolder(false);
      } catch {
        dialog('transfer',title,`<p>${transferText('uncertain')}</p>`);
        await readFolder(false);
      } finally {publicationBusy=false;}
    });
  }catch(error){dialog('transfer',title,`<p>${transferText(error)}</p>`);}
  finally{publicationBusy=false;}
}
