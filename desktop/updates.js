// Vorschau, Fenstertests und portable Programme bleiben offline.
const updates = { current:'', supported:false, auto:true, next:'', status:'', timer:0 };
const updateDay = 24 * 60 * 60 * 1000;

async function startUpdates() {
  if (!native || smoke) return;
  try {
    [updates.current,updates.supported]=await native.invoke('update_info');
    if (!updates.supported) return;
    updates.auto=localStorage.getItem('automaticUpdates')!=='off';
    scheduleUpdate();
  } catch {
    updates.status='settings';
    updates.auto=false;
  }
}

function scheduleUpdate() {
  clearTimeout(updates.timer);
  if (!updates.auto || !updates.supported) return;
  const age=Date.now()-Number(localStorage.getItem('lastUpdateCheck'));
  const wait=age>=0 && age<updateDay ? updateDay-age : 0;
  updates.timer=setTimeout(()=>checkUpdate(true),wait);
}

function updateLabel() {
  return updates.next ? TR('Update verfügbar','Update available') : TR('App-Updates','App updates');
}

function updateDialog() {
  const { current, supported, status, next, auto }=updates;
  const checking=status==='checking';
  const messages={
    checking: TR('Suche auf GitHub …','Checking GitHub …'),
    current: TR('Du verwendest die aktuelle Version.','You’re up to date.'),
    network: TR('Updatequelle nicht erreichbar oder noch keine Freigabe vorhanden.','Cannot reach the update source or no release is available yet.'),
    source: TR('Das Paket passt nicht zu dieser Installation.','This package does not match your installation.'),
    settings: TR('Einstellungen konnten nicht gespeichert werden.','Unable to save settings.'),
    download: TR('Download oder Signaturprüfung fehlgeschlagen.','Download or signature verification failed.'),
    install: TR('Installation fehlgeschlagen. Bitte Zugriffsrechte prüfen.','Installation failed. Please check permissions.'),
    busy: TR('Bitte den laufenden Vorgang abwarten.','Please wait for the current operation to finish.'),
    expired: TR('Bitte erneut nach Updates suchen.','Please check for updates again.')
  };
  const hint=TR('Die Suche fragt GitHub nach der neuesten Version. Die Installation startet erst nach deiner Bestätigung.',
    'Checks GitHub for the latest version. Installation starts only after you confirm.');
  dialog('updates',TR('App-Updates','App updates'),`
    <p>Gitmaster Flash · ${escape(current)}</p>
    ${supported ? `<label class="update-auto"><input type="checkbox" ${auto?'checked':''}>
      ${TR('Täglich nach Updates suchen','Check for updates daily')}</label>
      <p class="muted">${hint}</p>
      <div role="status">${messages[status] || (next ? TR('Version '+escape(next)+' ist verfügbar.','Version '+escape(next)+' is available.') : '')}</div>
      <div class="dialogfoot">
        <button class="outlined" data-action="check-update" ${checking?'disabled':''}>${TR('Jetzt prüfen','Check now')}</button>
        ${next && !checking ? `<button class="primary" data-action="install-update">${TR('Update installieren','Install update')}</button>` : ''}
      </div>` : `<p>${TR('Für automatische Updates bitte die App auf dem Mac, den Windows-Installer oder unter Linux AppImage bzw. DEB verwenden.',
        'For automatic updates, use the Mac app, Windows installer, or a Linux AppImage or DEB.')}</p>`}`);
  modal.querySelector('.update-auto input')?.addEventListener('change',e=>{
    try {
      localStorage.setItem('automaticUpdates',e.target.checked?'on':'off');
      updates.auto=e.target.checked;
      scheduleUpdate();
    } catch {updates.status='settings';updateDialog();}
  });
}

function updateStatus() {
  const label=$('[data-action="updates"] span');
  if (label) label.textContent=updateLabel();
  if (modal.open && page==='updates') updateDialog();
}

async function checkUpdate(automatic) {
  if (!updates.supported || updates.status==='checking' || (automatic && !updates.auto)) return;
  updates.next='';
  updates.status='checking';
  updateStatus();
  try {
    try { localStorage.setItem('lastUpdateCheck',String(Date.now())); }
    catch {updates.auto=false;}
    updates.next=await native.invoke('check_update') || '';
    updates.status=updates.next?'':'current';
  } catch (error) {
    updates.next='';
    updates.status=error==='source'?'source':'network';
  } finally {
    updateStatus();
    scheduleUpdate();
  }
}

async function installUpdate() {
  if (!updates.next || updates.status==='checking') return;
  clearTimeout(updates.timer);
  publicationBusy=true;
  dialog('installing',TR('App-Update','App update'),`<p role="status">${TR(
    'Bitte bestätige die Installation. Anschließend wird das Update geladen und geprüft.',
    'Confirm the installation to download and verify the update.')}</p>`);
  try {
    await native.invoke('install_update',{version:updates.next,de:lang==='de'});
  } catch (error) {
    updates.status=error==='cancelled'?'':String(error);
    if (!['cancelled','busy'].includes(error)) updates.next='';
    updateDialog();
  } finally {
    publicationBusy=false;
    scheduleUpdate();
  }
}
