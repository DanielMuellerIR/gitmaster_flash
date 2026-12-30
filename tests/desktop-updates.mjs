// Direkt die mitgelieferte Oberfläche mit Uhr und lokaler IPC-Attrappe ausführen.
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { runInNewContext } from 'node:vm';
import { test } from 'node:test';

function desktop({stored={}, supported=true, smoke=false, fail=false}={}) {
  const calls=[], timers=new Map();
  const context={
    native:{async invoke(name,args) {
      calls.push([name,args]);
      if (name==='update_info') return ['0.1.0',supported];
      if (name==='check_update') {
        if (fail) throw 'network';
        return '0.2.0';
      }
      if (name==='install_update') throw 'cancelled';
      throw Error(name);
    }},
    smoke, modal:{open:false,querySelector:()=>null}, page:'', lang:'de',
    publicationBusy:false, TR:de=>de, dialog:()=>{}, escape:String, $:()=>null,
    Date:{now:()=>200000000},
    setTimeout(fn,ms){timers.set(fn,ms);return fn;},
    clearTimeout(id){timers.delete(id);},
    localStorage:{getItem:key=>stored[key]??null,setItem:(key,value)=>stored[key]=value}
  };
  const code=readFileSync(new URL('../desktop/updates.js',import.meta.url),'utf8');
  const app=runInNewContext(code+'\n;({startUpdates,checkUpdate,installUpdate,updates})',context);
  return {...app,timers,calls,context};
}

test('portable, deaktiviert und Fenstertest starten keine Suche',async()=>{
  for (const opts of [{supported:false},{stored:{automaticUpdates:'off'}},{smoke:true}]) {
    const app=desktop(opts);
    await app.startUpdates();
    assert.equal(app.timers.size,0);
    assert.equal(app.calls.length,opts.smoke?0:1);
  }
});
test('tägliche Suche wartet 24 Stunden, auch nach einem Netzwerkfehler',async()=>{
  for (const fail of [false,true]) {
    const stored={};
    const app=desktop({stored,fail});
    await app.startUpdates();
    const [run,ms]=[...app.timers][0];
    assert.equal(ms,0);
    await run();
    assert.equal(app.updates.status,fail?'network':'');
    assert.equal(app.timers.size,1);
    const reopened=desktop({stored});
    await reopened.startUpdates();
    assert.deepEqual([...reopened.timers.values()],[86400000]);
    assert.deepEqual(app.calls.map(([name])=>name),['update_info','check_update']);
  }
});
test('manuelle Suche trotz ausgeschalteter Automatik und Abbruch der Installation',async()=>{
  const app=desktop({stored:{automaticUpdates:'off'}});
  await app.startUpdates();
  await Promise.all([app.checkUpdate(false),app.checkUpdate(false)]);
  assert.equal(app.updates.next,'0.2.0');
  await app.installUpdate();
  assert.equal(app.timers.size,0);
  assert.equal(app.context.publicationBusy,false);
  assert.equal(app.updates.next,'0.2.0');
  assert.deepEqual(app.calls.map(([name])=>name),['update_info','check_update','install_update']);
  assert.equal(app.calls[2][1].version,'0.2.0');
});

test('während der Installation ruht der Tages-Timer und nach Abbruch läuft er weiter',async()=>{
  const app=desktop();
  await app.startUpdates();
  await app.checkUpdate(false);
  assert.equal(app.timers.size,1);
  const pending=app.installUpdate();
  assert.equal(app.timers.size,0);
  await pending;
  assert.equal(app.timers.size,1);
});

test('Quellfehler bei Folgeprüfung verwirft den früheren Kandidaten',async()=>{
  let mode='ok';
  const calls=[];
  const context={
    native:{async invoke(name,args) {
      calls.push([name,args]);
      if (name==='update_info') return ['0.1.0',true];
      if (name==='check_update') {
        if (mode==='source') throw 'source';
        return '0.2.0';
      }
      if (name==='install_update') throw 'unexpected-install';
      throw Error(name);
    }},
    smoke:false, modal:{open:false,querySelector:()=>null}, page:'', lang:'de',
    publicationBusy:false, TR:de=>de, dialog:()=>{}, escape:String, $:()=>null,
    Date:{now:()=>200000000},
    setTimeout(){return 1;}, clearTimeout(){},
    localStorage:{getItem:()=>null,setItem(){}}
  };
  const code=readFileSync(new URL('../desktop/updates.js',import.meta.url),'utf8');
  const app=runInNewContext(code+'\n;({startUpdates,checkUpdate,installUpdate,updates})',context);
  await app.startUpdates();
  await app.checkUpdate(false);
  assert.equal(app.updates.next,'0.2.0');
  mode='source';
  await app.checkUpdate(false);
  assert.equal(app.updates.status,'source');
  assert.equal(app.updates.next,'');
  await app.installUpdate();
  assert.deepEqual(calls.map(([name])=>name),['update_info','check_update','check_update']);
});
