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
