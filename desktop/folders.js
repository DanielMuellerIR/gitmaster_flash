'use strict';

// In der WebView werden nur Kennungen ausgewählt. Die zugehörigen Pfade
// stammen aus den erfolgreichen lokalen Scans und dienen hier nur der Anzeige.
let folders=[], savingTabs=false, tabsUnsaved=false, tabObserver, tabMenu;
const tabVisits=new Map();

function updateFolders(info) {
  folders=info.items;
  for (const id of tabVisits.keys()) if (!folders.some(f=>f.id===id)) tabVisits.delete(id);
  tabsUnsaved=info.unsaved;
}

function folderBar() {
  if (!folders.length) return `<button data-action="source" class="location">
    ${icon('folder')}<span>${TR('Ordner öffnen…','Open folder…')}</span>${icon('chevron',14)}</button>`;
  const hasSelected=folders.some(f=>f.id===scopeKey);
  const tabs=folders.map((f,i)=>{
    const selected=f.id===scopeKey;
    const duplicate=folders.some(other=>other.id!==f.id && other.name===f.name);
    const parent=f.path.split(/[\\/]/).at(-2);
    const text=duplicate && parent?parent+'/'+f.name:f.name;
    return `<button type="button" role="tab" data-folder="${f.id}" title="${escape(f.path)}"
      aria-label="${escape(duplicate?f.path:f.name)}" aria-selected="${selected}" aria-controls="listing"
      aria-haspopup="menu" tabindex="${selected||(!hasSelected && i===0)?0:-1}">
      ${icon('folder',15)}<span>${escape(text)}</span></button>`;
  });
  const add=TR('Ordner öffnen','Open folder')+' · '+key+'O';
  return `<div class="folder-bar">
    <button class="tab-scroll prev" aria-label="${TR('Nach links scrollen','Scroll left')}" hidden>${icon('back',15)}</button>
    <div id="folder-tabs" role="tablist" aria-label="${TR('Projektordner','Project folders')}">${tabs.join('')}</div>
    <button class="tab-scroll next" aria-label="${TR('Nach rechts scrollen','Scroll right')}" hidden>${icon('next',15)}</button>
    <button data-action="source" class="square add-folder" title="${add}" aria-label="${add}">${icon('plus',17)}</button>
  </div>`;
}

function revealFolder(el,focus=false) {
  if (!el) return;
  const strip=el.parentElement;
  const list=strip.getBoundingClientRect(),tab=el.getBoundingClientRect();
  if (tab.left<list.left) strip.scrollLeft+=tab.left-list.left;
  else if (tab.right>list.right) strip.scrollLeft+=tab.right-list.right;
  if (focus) el.focus({preventScroll:true});
}

function closeFolderMenu(focus=false) {
  if (!tabMenu) return;
  const {menu,origin,controller}=tabMenu;
  controller.abort();
  menu.remove();
  tabMenu=null;
  if (focus) revealFolder(origin,true);
}

function showFolderMenu(el,x,y) {
  closeFolderMenu();
  if (scanning || savingTabs || editor) return;
  const id=el.dataset.folder,index=folders.findIndex(f=>f.id===id);
  if (index<0) return;
  const menu=document.createElement('div');
  menu.id='folder-menu';
  menu.setAttribute('role','menu');
  menu.setAttribute('aria-label',folders[index].name);
  const title=document.createElement('small');
  title.textContent=folders[index].path;
  menu.append(title);
  const controller=new AbortController(), options={signal:controller.signal};
  tabMenu={menu,origin:el,controller};
  function item(label,image,position) {
    const b=document.createElement('button');
    b.setAttribute('role','menuitem');
    b.innerHTML=icon(image,15);
    b.append(label);
    b.onclick=()=>{closeFolderMenu();changeFolderTab(id,position);};
    menu.append(b);
  }
  if (index>0) item(TR('An den Anfang verschieben','Move to start'),'back',0);
  if (index<folders.length-1) item(TR('Ans Ende verschieben','Move to end'),'next',folders.length-1);
  item(TR('Tab entfernen','Remove tab'),'x',null);
  document.body.append(menu);
  menu.style.left=Math.max(6,Math.min(x,innerWidth-menu.offsetWidth-6))+'px';
  menu.style.top=Math.max(6,Math.min(y,innerHeight-menu.offsetHeight-6))+'px';
  menu.querySelector('button').focus({preventScroll:true});
  document.addEventListener('pointerdown',e=>{if(!menu.contains(e.target))closeFolderMenu();},{...options,capture:true});
  window.addEventListener('blur',()=>closeFolderMenu(),options);
  window.addEventListener('resize',()=>closeFolderMenu(),options);
  menu.onkeydown=e=>{
    e.stopPropagation();
    const items=[...menu.querySelectorAll('button')],i=items.indexOf(e.target);
    if (['Escape','Tab'].includes(e.key)) {e.preventDefault();closeFolderMenu(true);}
    if (['ArrowDown','ArrowUp'].includes(e.key)) {
      e.preventDefault();
      items[(i+(e.key==='ArrowDown'?1:-1)+items.length)%items.length].focus();
    }
  };
}

async function changeFolderTab(id,position) {
  if (scanning || savingTabs || editor) return;
  const index=folders.findIndex(f=>f.id===id);
  if (index<0) return;
  const remove=position===null;
  let closing=false;
  savingTabs=true;
  try {
    const info=await native.invoke('change_folder_tab',{id,remove,position});
    updateFolders(info);
    if (scopeKey && !folders.some(f=>f.id===scopeKey)) {
      closing=true;
    }
    if (closing) {
      scopeKey='';source={root:'',repos:[],phase:'empty'};
      query='';view='all';sort='';direction=1;tab='overview';active=0;
      selected.clear();favorites.clear();firstScan=null;changedNames.clear();detailCache.clear();
      scanError='';
    }
    if (info.changed===false) {
      scanError=TR('Tab-Liste wurde zwischenzeitlich geändert.','The tab list changed in another window.');
      if (closing) activity(scanError);
    }
  } catch {
    scanError=TR('Tabs konnten nicht geändert werden.','Could not update tabs.');
  } finally {
    savingTabs=false;
    header();
    render(closing);
  }
  if (closing && !scopeKey && folders.length) {
    const next=Math.min(index,folders.length-1);
    await openAvailable([...folders.slice(next),...folders.slice(0,next)]);
  }
  if (document.activeElement===document.body) revealFolder($('#folder-tabs [aria-selected="true"]'),true);
}

async function openAvailable(choices) {
  for (const f of choices) {
    if (await readFolder(false,null,f.id)!=='folder') break;
  }
}

function showFolderTab(tabId,visit) {
  // Vor dem ersten Zeichnen den Ziel-Tab samt Arbeitsbereich auswählen.
  scopeKey=tabId;
  source=visit?.source || {root:'',repos:[],phase:'empty'};
  query=visit?.query || ''; tab=visit?.tab || 'overview'; active=visit?.active ?? 0;
  firstScan=visit?.firstScan || null;
  changedNames=visit?.changedNames || new Set();
  view='all'; sort=''; direction=1; favorites=new Set(); selected.clear();
  restoreWorkspace();
  if (visit) view=visit.view;
  header();
  render(true);
  $('#listing').scrollTop=visit?.scroll || 0;
  virtual?.draw();
}

async function activateFolder(id) {
  if (id===scopeKey || editor || scanning || savingTabs || modal.open) return;
  await readFolder(false,null,id);
  if (document.activeElement===document.body) revealFolder($('#folder-tabs [aria-selected="true"]'),true);
}

function bindFolderTabs() {
  closeFolderMenu();
  tabObserver?.disconnect();
  const strip=$('#folder-tabs');
  if (!strip) return;
  const bar=strip.parentElement, prev=bar.querySelector('.prev'), next=bar.querySelector('.next');
  const selected=()=>strip.querySelector('[aria-selected="true"]');
  const edges=()=>{
    prev.disabled=strip.scrollLeft<1;
    next.disabled=strip.scrollLeft+strip.clientWidth>=strip.scrollWidth-1;
    strip.classList.toggle('beyond-left',!prev.disabled);
    strip.classList.toggle('beyond-right',!next.disabled);
  };
  const measure=()=>{
    const available=strip.clientWidth+(prev.hidden?0:prev.offsetWidth+next.offsetWidth);
    const needed=Array.from(strip.children).reduce((n,b)=>n+b.getBoundingClientRect().width,0);
    prev.hidden=next.hidden=needed<=available+1;
    revealFolder(selected());
    edges();
  };
  tabObserver=new ResizeObserver(measure);
  tabObserver.observe(bar);
  measure();
  strip.onscroll=edges;
  prev.onclick=()=>{strip.scrollLeft-=Math.max(72,strip.clientWidth*.7);};
  next.onclick=()=>{strip.scrollLeft+=Math.max(72,strip.clientWidth*.7);};
  strip.addEventListener('wheel',e=>{
    if (e.ctrlKey || strip.scrollWidth<=strip.clientWidth || Math.abs(e.deltaX)>=Math.abs(e.deltaY)) return;
    e.preventDefault();
    strip.scrollLeft+=e.deltaY*(e.deltaMode===1?18:1);
  },{passive:false});
  strip.oncontextmenu=e=>{
    const el=e.target.closest('[data-folder]');
    e.preventDefault();
    if (el) showFolderMenu(el,e.clientX,e.clientY);
  };
  strip.onkeydown=e=>{
    const el=e.target.closest('[data-folder]');
    if (!el) return;
    const id=el.dataset.folder,i=folders.findIndex(f=>f.id===id);
    if (e.key==='ContextMenu' || (e.shiftKey && e.key==='F10')) {
      e.preventDefault();e.stopPropagation();
      const bounds=el.getBoundingClientRect();
      showFolderMenu(el,bounds.left,bounds.bottom);
      return;
    }
    const position={ArrowLeft:i-1,ArrowRight:i+1,Home:0,End:folders.length-1}[e.key];
    if (position===undefined) return;
    e.preventDefault();e.stopPropagation();
    if (position===i || !folders[position]) return;
    if (e.altKey) changeFolderTab(id,position);
    else activateFolder(folders[position].id);
  };
  bindTabDrag(strip);
}


// Pointer-Ereignisse statt HTML-Dateidrag verwenden. Tauri kann so weiterhin
// abgelegte Verzeichnisse über den nativen Drop-Handler entgegennehmen.
function bindTabDrag(strip) {
  let drag,frame=0,suppressClick=false;
  strip.onclick=e=>{
    const button=e.target.closest('[data-folder]');
    if (button && (!suppressClick || !e.detail)) activateFolder(button.dataset.folder);
  };
  strip.onpointerdown=e=>{
    suppressClick=false;
    const el=e.target.closest('[data-folder]');
    if (!el || e.button!==0 || !e.isPrimary || (mac && e.ctrlKey) || scanning || savingTabs) return;
    drag={el,pointer:e.pointerId,x:e.clientX,origin:e.clientX,
      offset:e.clientX-el.getBoundingClientRect().left,index:Array.from(strip.children).indexOf(el)};
    strip.setPointerCapture(e.pointerId);
  };
  function position() {
    const {el,x,offset}=drag;
    const bounds=strip.getBoundingClientRect();
    const left=x-offset,center=left+el.offsetWidth/2;
    const siblings=[...strip.children].filter(b=>b!==el);
    const before=siblings.find(b=>{
      const r=b.getBoundingClientRect();
      return center<r.left+r.width/2;
    });
    if ((before||null)!==el.nextElementSibling) strip.insertBefore(el,before||null);
    el.style.transform='';
    const delta=left-el.getBoundingClientRect().left;
    el.style.transform=`translateX(${delta}px)`;
    const step=x<bounds.left+20?-8:x>bounds.right-20?8:0;
    if (step && !frame) {
      frame=requestAnimationFrame(()=>{
        frame=0;
        if (!drag || !strip.isConnected) return;
        const old=strip.scrollLeft;
        strip.scrollLeft+=step;
        if (strip.scrollLeft!==old) position();
      });
    }
  }
  strip.onpointermove=e=>{
    if (drag?.pointer!==e.pointerId) return;
    if (!suppressClick && Math.abs(e.clientX-drag.origin)<5) return;
    suppressClick=true;
    drag.el.classList.add('tab-drag');
    drag.x=e.clientX;
    position();
  };
  function finish(e,cancel) {
    if (drag?.pointer!==e.pointerId) return;
    const {el,index}=drag;
    drag=null;
    cancelAnimationFrame(frame);
    frame=0;
    if (!suppressClick) {
      // Pointer-Capture auf der Leiste leitet auch den Klick an sie um.
      suppressClick=true;
      if (!cancel) activateFolder(el.dataset.folder);
      return;
    }
    const position=Array.from(strip.children).indexOf(el);
    el.style.transform='';
    el.classList.remove('tab-drag');
    if (cancel || position===index) header();
    else changeFolderTab(el.dataset.folder,position);
  }
  strip.onpointerup=e=>finish(e,false);
  strip.onpointercancel=strip.onlostpointercapture=e=>finish(e,true);
}
