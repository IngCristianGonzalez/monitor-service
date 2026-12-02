const $=id=>document.getElementById(id);
const say=t=>{const m=$('msg');m.textContent=t;m.classList.add('show');clearTimeout(m._t);m._t=setTimeout(()=>{m.classList.remove('show')},2200);};
function paint(el){const p=(el.value-el.min)/(el.max-el.min)*100;el.style.setProperty('--p',p+'%');}
function updPreview(){
  const b=+$('bri').value, c=+$('con').value, v=+$('vol').value;
  $('bigVal').textContent=b;
  $('glow').style.opacity=(0.08+(b/100)*0.5).toFixed(2);
  $('briV').textContent=b;$('conV').textContent=c;$('volV').textContent=v;
  ['bri','con','vol'].forEach(id=>paint($(id)));
  const mb=$('mBri'),mc=$('mCon'),mv=$('mVol');
  if(mb)mb.style.setProperty('--f',(b/100).toFixed(2));
  if(mc)mc.style.setProperty('--f',(c/100).toFixed(2));
  if(mv)mv.style.setProperty('--f',(v/100).toFixed(2));
}
['bri','con','vol'].forEach(id=>$(id).addEventListener('input',updPreview));updPreview();
function step(id,d){const e=$(id);e.value=Math.max(+e.min,Math.min(+e.max,+e.value+d));e.dispatchEvent(new Event('input'));}
$('briM').onclick=()=>step('bri',-5);$('briP').onclick=()=>step('bri',5);
$('conM').onclick=()=>step('con',-5);$('conP').onclick=()=>step('con',5);
$('volM').onclick=()=>step('vol',-5);$('volP').onclick=()=>step('vol',5);
$('mute').onclick=()=>{$('vol').value=0;updPreview();send('vol');};
$('vol50').onclick=()=>{$('vol').value=50;updPreview();send('vol');};
$('shpSeg').querySelectorAll('button').forEach(b=>b.onclick=()=>{$('shpSeg').querySelectorAll('button').forEach(x=>x.classList.remove('sel'));b.classList.add('sel');$('shpV').textContent=b.dataset.v;sendShp(b.dataset.v);});
const MODOS={noche:{bri:30,con:40,vol:20,shp:1},dia:{bri:100,con:60,vol:100,shp:2},cine:{bri:70,con:65,vol:80,shp:2},oled:{bri:45,con:88,vol:80,shp:4,r:52,g:56,b:62,preset:2,bl:55}};
document.querySelectorAll('.keys button').forEach(b=>b.onclick=async()=>{
  document.querySelectorAll('.keys button').forEach(x=>x.classList.remove('active'));
  b.classList.add('active');
  const m=MODOS[b.dataset.m];if(!m)return;
  $('bri').value=m.bri;$('con').value=m.con;if(m.vol!=null)$('vol').value=m.vol;updPreview();
  document.querySelectorAll('#shpSeg button').forEach(x=>x.classList.toggle('sel',+x.dataset.v===m.shp));$('shpV').textContent=m.shp;
  say('Aplicando '+b.dataset.m);
  await api('10',m.bri);await api('12',m.con);if(m.vol!=null)await api('62',m.vol);await api('87',m.shp);
  if(m.r!=null){await api('16',m.r);await api('18',m.g);await api('1A',m.b);}
  if(m.preset!=null)await api('14',m.preset);
  if(m.bl!=null){await api('6C',m.bl);await api('6E',m.bl);await api('70',m.bl);}
  if(b.dataset.m==='oled'){oledOn=true;syncOledBtn();}
  say(b.dataset.m+' listo');leer(true);
});
async function api(code,value){const r=await fetch('/api/set',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({code,value})});return r.json();}
async function send(id){const map={bri:'10',con:'12',vol:'62'};await api(map[id],parseInt($(id).value));}
async function sendShp(v){await api('87',parseInt(v));say('Nitidez '+v);}
['bri','con','vol'].forEach(id=>$(id).addEventListener('change',()=>send(id)));
let visState=true;
function setVis(v){visState=v;const t=$('tally');t.classList.toggle('off',!v);$('visState').textContent=v?'Visible':'Oculta';const sw=$('visToggle');if(sw)sw.classList.toggle('on',v);const tt=$('visTitle');if(tt)tt.textContent=v?'Pantalla visible':'Pantalla oculta';const vs=$('visSub');if(vs)vs.textContent=v?'HDMI-A-1 activa en KDE':'HDMI-A-1 apagada en KDE';}
async function leer(silent){if(!silent)$('status').textContent='Leyendo el monitor';try{const r=await fetch('/api/status');const j=await r.json();$('status').textContent='Brillo '+j.brightness+' · Contraste '+j.contrast+' · Volumen '+j.volume+' · '+(j.power_on?'Encendida':'Apagada');if(j.brightness!=null)$('bri').value=j.brightness;if(j.contrast!=null)$('con').value=j.contrast;if(j.volume!=null)$('vol').value=j.volume;if(j.sharpness!=null){$('shpV').textContent=j.sharpness;document.querySelectorAll('#shpSeg button').forEach(x=>x.classList.toggle('sel',x.dataset.v==j.sharpness));}updPreview();}catch(e){$('status').textContent='Sin conexión con el monitor';}}
$('refresh').onclick=()=>{leer();loadModes();};
$('apply').onclick=async()=>{say('Guardando');await api('10',+$('bri').value);await api('12',+$('con').value);await api('62',+$('vol').value);say('Guardado');leer(true);};
$('on').onclick=async()=>{await fetch('/api/power',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({on:true})});say('Panel encendido');};
$('off').onclick=async()=>{await fetch('/api/power',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({on:false})});say('Panel apagado');};
$('resetAll').onclick=async()=>{
  const b=$('resetAll');b.disabled=true;const old=b.textContent;b.textContent='Restableciendo… (tarda ~15s)';say('Restableciendo valores de fábrica');
  try{
    const r=await fetch('/api/reset',{method:'POST'});
    const j=await r.json();
    if(j.ok){say('Fábrica restaurada');$('bri').value=100;$('con').value=50;$('vol').value=100;updPreview();$('shpV').textContent='2';document.querySelectorAll('#shpSeg button').forEach(x=>x.classList.toggle('sel',x.dataset.v==='2'));}
    else say('Falló: '+(j.error||'error'));
  }catch(e){say('Sin conexión');}
  b.disabled=false;b.textContent=old;leer(true);loadModes();
};
$('visToggle').onclick=async()=>{const next=!visState;say(next?'Mostrando':'Ocultando');await fetch('/api/output',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({enabled:next})});setVis(next);say(next?'Pantalla visible':'Pantalla oculta');};
$('ena').onclick=async()=>{await fetch('/api/output',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({enabled:true})});say('Visible en KDE');setVis(true);};
$('dis').onclick=async()=>{await fetch('/api/output',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({enabled:false})});say('Oculta en KDE');setVis(false);};
async function loadModes(){
  try{
    const r=await fetch('/api/modes');const j=await r.json();
    const h=j.hdmi;if(!h||!h.modes){$('modeSel').innerHTML='<option>Sin datos</option>';return;}
    setVis(h.enabled!==false);
    const cur=h.currentModeId;const seen=new Set();let opts='';
    [...h.modes].sort((a,b)=>(b.size.width*b.size.height)-(a.size.width*a.size.height)).forEach(m=>{
      const label=m.size.width+'×'+m.size.height+' '+Math.round(m.refreshRate)+'Hz';
      if(seen.has(label))return;seen.add(label);
      opts+='<option value="'+m.id+'"'+(m.id==cur?' selected':'')+'>'+label+(m.id==cur?' · actual':'')+'</option>';
    });
    $('modeSel').innerHTML=opts;
    const sel=$('modeSel').selectedOptions[0];
    if(sel)$('modeV').textContent=sel.text.replace(' · actual','');
  }catch(e){$('modeSel').innerHTML='<option>Error</option>';}
}
$('modeSel').onchange=()=>{$('modeV').textContent=$('modeSel').selectedOptions[0].text.replace(' · actual','');};
$('modeApply').onclick=async()=>{const id=$('modeSel').value;say('Activando '+$('modeV').textContent);const r=await fetch('/api/mode',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id})});const j=await r.json();say(j.ok?'Resolución activa':'No se pudo activar');loadModes();};
document.querySelectorAll('[data-res]').forEach(b=>b.onclick=async()=>{say('Activando resolución');await fetch('/api/mode',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({id:b.dataset.res})});say('Listo');loadModes();});
$('rotSeg').querySelectorAll('button').forEach(b=>b.onclick=async()=>{$('rotSeg').querySelectorAll('button').forEach(x=>x.classList.remove('sel'));b.classList.add('sel');say('Girando');await fetch('/api/rotation',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({value:b.dataset.v})});say('Giro aplicado');});
$('scaleSeg').querySelectorAll('button').forEach(b=>b.onclick=async()=>{$('scaleSeg').querySelectorAll('button').forEach(x=>x.classList.remove('sel'));b.classList.add('sel');say('Tamaño '+b.textContent);await fetch('/api/scale',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({value:b.dataset.v})});say('Tamaño aplicado');});
async function layout(p){say('Moviendo');await fetch('/api/layout',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({preset:p})});say('Listo');}
$('layLeft').onclick=()=>layout('left');$('layRight').onclick=()=>layout('right');
$('layClone').onclick=()=>layout('clone');$('layNoClone').onclick=()=>layout('noclone');
// Simulación OLED con guardar / restaurar
let oledOn=false;let saved=null;
function syncOledBtn(){const b=$('oledToggle');b.textContent=oledOn?'Desactivar':'Activar';b.classList.toggle('off',!oledOn);}
$('oledToggle').onclick=async()=>{
  if(!oledOn){
    saved={bri:+$('bri').value,con:+$('con').value,vol:+$('vol').value,shp:+$('shpV').textContent};
    const m=MODOS.oled;
    $('bri').value=m.bri;$('con').value=m.con;updPreview();
    document.querySelectorAll('#shpSeg button').forEach(x=>x.classList.toggle('sel',+x.dataset.v===m.shp));$('shpV').textContent=m.shp;
    say('Simulando OLED');
    await api('10',m.bri);await api('12',m.con);await api('87',m.shp);
    await api('16',m.r);await api('18',m.g);await api('1A',m.b);
    await api('14',m.preset);await api('6C',m.bl);await api('6E',m.bl);await api('70',m.bl);
    oledOn=true;syncOledBtn();say('OLED simulado');
  }else{
    say('Restaurando');
    if(saved){await api('10',saved.bri);await api('12',saved.con);await api('62',saved.vol);await api('87',saved.shp);
      await api('14',11);await api('6C',80);await api('6E',80);await api('70',80);
      $('bri').value=saved.bri;$('con').value=saved.con;$('vol').value=saved.vol;updPreview();}
    oledOn=false;syncOledBtn();say('Ajuste anterior listo');leer(true);
  }
};
syncOledBtn();
function setSim(oled){const f=$('simframe');f.classList.toggle('oled',oled);$('simLabel').textContent=oled?'OLED':'LCD';$('simOLED').classList.toggle('sel',oled);$('simLCD').classList.toggle('sel',!oled);}
$('simLCD').onclick=()=>setSim(false);$('simOLED').onclick=()=>setSim(true);
setSim(false);
async function info(){
  try{
    const r=await fetch('/api/info');const j=await r.json();
    if(!j.kscreen_available){
      $('kdeOnly').hidden=true;
      const n=$('backendNote');n.hidden=false;
      n.textContent=j.os+' · '+j.notes+' (backend: '+j.ddc_backend+')';
    }
  }catch(e){}
}
info();leer();loadModes();
