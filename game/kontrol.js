let connected=[],slots=[null,null],waitingForPlayers=false,waitingSince=0;
const padState=new Map();
let paired=null,blocked=new Set(),joinFrame=false;
let reader='',devices=[],lastKey=new Map();
const padNames={ok:'A / ✕',back:'B / ○',hint:'X / □',bag:'Y / △',pause:'Start',screen:'View',trigger:'RT / R2',half:'LB / L1',ice:'RB / R1',less:'LT / L2',more:'R3',up:'↑',down:'↓',left:'←',right:'→'};
function unpair(){paired=null;blocked.clear();waitingForPlayers=false}
function beginPairing(){unpair();paired=[null,null]}
function missingSeat(){
 return paired?paired.findIndex(id=>id!==null&&!connected.includes(id)):-1
}
function waitForPair(){
 waitingForPlayers=true;waitingSince=performance.now();
 showSeats()
}
function beginClock(){
 if(!waitingForPlayers)return;
 const elapsed=performance.now()-waitingSince;
 for(const p of players)if(!p.finished){
  p.expires+=elapsed;p.q.opened+=elapsed;
  if(p.iceUntil>waitingSince)p.iceUntil+=elapsed;
  if(p.lock)p.due+=elapsed
 }
 waitingForPlayers=false;showSeats()
}
function showSeats(){
 if(!duel||stage!=='ask'||!paired)return;
 for(const p of players){
   const label=$('seat'+p.i);
   if(!label)continue;
   const index=connected.indexOf(paired[p.i]);
   label.textContent='P'+(p.i+1)+' · '+(index>=0?'Stik '+(index+1):connected.length?'A / ✕ masuk':'Soal '+p.number);
   const mode=$('layout'+p.i);
   if(mode)mode.textContent=p.direct?(p.steering?'A / ✕ pilih':'ABXY'):'Normal'
 }
 const note=$('pairNote');
 if(note){
  note.hidden=!waitingForPlayers;
  if(waitingForPlayers)note.textContent='Waktu belum berjalan. P'+(paired.indexOf(null)+1)+', tekan A / ✕ di stikmu.'
 }
}
function lobbyStatus(){
 const next=paired.indexOf(null);
 for(let i=0;i<2;i++){
  const el=$('pad'+i),slot=connected.indexOf(paired[i]);
  el.className=slot>=0?'joined':next===i?'waiting':'';
  el.textContent=slot>=0?'✓ P'+(i+1)+' · Stik '+(slot+1):next===i?'P'+(i+1)+' · Tekan A / ✕':'P2 · Tunggu P1'
 }
 $('joinNote').textContent=connected.length+' stik terdeteksi. '+(next===0?'P1, tekan A atau ✕ di stikmu.':next===1?'P2, tekan A atau ✕ di stik lain.':'Keduanya siap! Tekan Start untuk bermain.');
 $('newPads').hidden=next===0
}
function launchDuel(){
 if(!paired||missingSeat()>=0)return;
 blocked=new Set(connected.filter(id=>!paired.includes(id)));
 start('duel')
}
function registerPad(id){
 const next=paired.indexOf(null);
 if(next<0||paired.includes(id))return false;
 paired[next]=id;tone('hint');status();
 if(next===1){
  document.body.classList.add('navMode');
  blocked=new Set(connected.filter(id=>!paired.includes(id)));
  if(modal==='ready')focus('launch');
  else if(stage==='ask')beginClock()
 }
 showSeats();return true
}
function pairAgain(){
 if(modal==='pause')closeDialog();
 beginClock();
 beginPairing();
 lost='';
 if(stage==='ask'){if(connected.length)waitForPair();else showSeats()}
 else status()
}
function padAction(id,key){
 if(paired){
   const seat=paired.indexOf(id),open=paired.includes(null);
   if(modal==='ready'&&seat>=0&&(key==='left'||key==='right')){
     setBattleGrade(seat,battleGrades[seat]+(key==='left'?-1:1));
     if(!open)focus('launch');
     return
   }
   if(modal==='ready'&&open){
     if(key==='ok')registerPad(id);
     if(key==='trigger'&&seat>=0)toggleLayout(seat);
     if(key==='back'&&(paired[0]===null||seat>=0)){
       if(paired[0]!==null)pairAgain();else cancel()
     }
     return
   }
   if(!modal&&stage==='ask'&&open&&seat<0&&(key==='ok'||key==='pause')){
     registerPad(id);return
   }
   if(!modal&&waitingForPlayers&&seat>=0&&key!=='pause')return;
   if(!modal&&stage==='ask'&&seat>=0){
     const signal=$('input'+seat);
     if(signal){
       signal.textContent=padNames[key];
       signal.classList.add('active');
       clearTimeout(players[seat].light);
       players[seat].light=setTimeout(()=>signal.classList.remove('active'),530)
     }
   }
   const missing=missingSeat();
   if(missing>=0&&modal==='pause'&&seat<0&&key==='ok'&&!blocked.has(id)&&!joinFrame){
     paired[missing]=id;joinFrame=true;updateLost();showSeats();return
   }
   if(seat<0)return;
   if(modal==='ready'&&key==='ok'&&menuTarget.startsWith('student')){focus('launch');return}
   if(modal==='ready'&&key==='ok'&&['ready0','ready1'].includes(menuTarget)){toggleLayout(seat);return}
   input(seat,key,seat);return
 }
 if(!slots.includes(id)){
   const free=slots.indexOf(null);
   if(free>=0)slots[free]=id;
   else if(stage==='home')slots[1]=id;
   else return
 }
 const seat=slots.indexOf(id);
 input(duel?seat:0,key,seat)
}
function updateLost(){
 const n=missingSeat();
 if(n>=0){
  lost='Stik P'+(n+1)+' terlepas. Sambungkan lagi, lalu tekan A atau ✕.';
  dialog('pause')
 }else if(lost&&modal==='pause'){
   lost='';dialog('pause')
 }
}
let hostActive=false,menuTarget='solo';
const canPlay=()=>native?hostActive:!document.hidden&&document.hasFocus();
function markMenu(b){
 if(!b)return;
 const before=document.querySelector('.padFocus');
 if(before&&before!==b)before.classList.remove('padFocus');
 b.classList.add('padFocus');menuTarget=b.id
}
document.addEventListener('focusin',e=>{
 if(e.target.tagName==='BUTTON'&&e.target.id)markMenu(e.target)
});
if(native)document.body.classList.add('navMode','pcGame');
function monitor(){
 const box=$('padMeter');
 if(!box)return;
 box.replaceChildren();
 for(const [id,name,key] of devices){
  const cell=document.createElement('span'),label=document.createElement('b'),press=document.createElement('em');
  label.textContent=(connected.indexOf(id)+1)+' · '+name;label.title=name;
  press.textContent=padNames[key]||padNames[lastKey.get(id)]||'Coba tombol';
  if(key)cell.classList.add('pressed');
  if(lastKey.has(id))cell.classList.add('responded');
  cell.append(label,press);box.append(cell)
 }
 if(!devices.length)box.textContent='Belum ada stik. Sambungkan lalu tekan satu tombol.';
 if($('readerLabel'))$('readerLabel').textContent=reader||'Otomatis'
}
function meter(){
 return '<div class="meter"><div id="padMeter"></div>'+(native?'<button id="switchReader">Ganti pembaca · <b id="readerLabel"></b></button> <button id="checkDevice">Cek stik · F2</button>':'')+'</div>'
}
function wireMeter(){
 bind('switchReader',()=>{if(modal==='ready')beginPairing();native.postMessage('reader')});
 bind('checkDevice',()=>native.postMessage('diagnostics'));
 monitor()
}
function receivePads(list,actions){
 const ids=list.map(d=>d[0]),old=connected;
 const changed=ids.join(',')!==old.join(',');
 const returning=!!lost&&modal==='pause';
 const was=stage+modal;
 const displayChange=changed||list.some((d,n)=>d[2]!==devices[n]?.[2]);
 joinFrame=false;devices=list;
 if(changed){
  slots=slots.map(id=>ids.includes(id)?id:null);
  for(const id of old)if(!ids.includes(id)){padState.delete(id);lastKey.delete(id)}
  connected=ids;
  if(modal==='ready'&&missingSeat()>=0)beginPairing();
  status();showSeats();
  if(['ask','feedback'].includes(stage)){
   if(paired){
     if(!returning)for(const id of old)if(!paired.includes(id))blocked.add(id);
     if(missingSeat()>=0||lost)updateLost()
   }else if(!ids.length&&old.length&&!modal){
     lost='Stik terlepas. Sambungkan lagi, lalu tekan Start.';dialog('pause')
   }
  }
 }
 for(const [id,key] of actions){
   if(!ids.includes(id)||!Object.hasOwn(padNames,key))continue;
   lastKey.set(id,key);
   if(canPlay()&&was===stage+modal&&!(changed&&(returning||lost)))padAction(id,key)
 }
 if(displayChange||actions.length)monitor()
}
if(native)native.addEventListener('message',e=>{
 const packet=e.data;
 if(!packet||typeof packet.hostActive!=='boolean')return;
 const resumed=!hostActive;
 hostActive=packet.hostActive;
 if(!hostActive){gameVisible(false);return}
 if(resumed)gameVisible(true);
 if(!Array.isArray(packet.devices)||!Array.isArray(packet.actions))return;
 const changed=reader!==packet.driver;reader=packet.driver;
 receivePads(packet.devices,packet.actions)
 if(changed)monitor()
});
function selectedButton(list){
 const b=document.activeElement;
 if(list.includes(b))return b;
 return list.find(el=>el.id===menuTarget)||list.find(el=>el.id!=='close')||list[0]
}
function showController(){
 document.body.classList.add('navMode');
 if(!modal&&['ask','feedback'].includes(stage))return;
 const b=selectedButton(listButtons());
 if(b&&b!==document.activeElement)b.focus({preventScroll:true});
 markMenu(b)
}
function listButtons(){
 if(modal)return [...$('popup').querySelectorAll('button')].filter(b=>!b.disabled&&!b.hidden);
 return (stage==='home'?['solo','duel','guide','practice','pick0','pick1','music','audio','settings','full']:['again','menu','report0','report1','filter']).map($).filter(b=>b&&!b.hidden&&!b.disabled)
}
// Match the visible rows and columns. No modulo and no jumps to Close.
function neighbor(list,current,d,vertical){
 if(!current)return;
 const rect=current.getBoundingClientRect();
 const center=(r,y)=>y?r.top+r.height/2:r.left+r.width/2;
 const start=center(rect,vertical),cross=center(rect,!vertical);
 const options=[];
 for(const b of list){
  if(b===current||b.id==='close'||!b.getClientRects().length)continue;
  const r=b.getBoundingClientRect(),forward=d*(center(r,vertical)-start);
  if(forward<Math.min(vertical?rect.height:rect.width,vertical?r.height:r.width)*.6)continue;
  const side=Math.abs(center(r,!vertical)-cross);
  const overlap=vertical?Math.min(rect.right,r.right)-Math.max(rect.left,r.left):
                             Math.min(rect.bottom,r.bottom)-Math.max(rect.top,r.top);
  if(overlap<=0&&!vertical)continue;
  if(overlap<=0&&side>forward)continue;
  options.push({b,cost:forward+side*1.6})
 }
 options.sort((a,b)=>a.cost-b.cost);
 return options[0]?.b
}
function move(d,vertical=false,i=0,tab=false){
 document.body.classList.add('navMode');
 if(!modal&&stage==='ask'){if(players[i]&&!players[i].lock)stepCursor(players[i],d,vertical);return}
 if(!modal&&stage==='feedback')return;
 if(!modal&&stage==='done'&&vertical){$('reviews').scrollBy({top:d*Math.max(95,$('reviews').clientHeight*.57),behavior:'smooth'});return}
 if(modal==='refs'&&vertical){$('resources').scrollTop+=d*120;return}
 if(vertical&&modal==='guide'){
  const box=$('popup'),before=box.scrollTop;
  box.scrollTop+=d*Math.max(90,box.clientHeight*.55);
  if(box.scrollTop!==before)return
 }
 const list=listButtons(),current=selectedButton(list);
 if(!current)return;
 if(!modal&&stage==='home'&&vertical&&$('solo').offsetTop===$('duel').offsetTop){
  const rows=[['solo','duel'],['guide','practice'],['pick0','pick1']];
  const row=rows.findIndex(r=>r.includes(current.id));
  if(row>=0){
   const next=rows[row+d]?.[rows[row].indexOf(current.id)];
   if(next)focus(next);
   else if(row===0&&d<0)focus('settings');
   return
  }
  if(d>0){focus('duel');return}
 }
 let target;
 if(tab)target=list[(list.indexOf(current)+d+list.length)%list.length];
 else if(modal==='courses'&&current.classList.contains('course'))
   target=neighbor(list.filter(b=>b.classList.contains('course')),current,d,vertical);
 else if(!modal&&stage==='done'&&!vertical){
   const row=list.filter(b=>!b.hidden).sort((a,b)=>a.getBoundingClientRect().top-b.getBoundingClientRect().top||a.offsetLeft-b.offsetLeft);
   target=row[row.indexOf(current)+d]
 }else target=neighbor(list,current,d,vertical);
 if(target){markMenu(target);target.focus({preventScroll:!modal})}
}
function confirm(i,fromPad=false){
 if(!modal&&['ask','feedback'].includes(stage)){if(players[i])selectAnswer(i,players[i].cursor,fromPad);return}
 selectedButton(listButtons())?.click()
}
function helpAction(i){
 if(stage==='done'&&!modal){
  const list=$('reviews'),top=list.getBoundingClientRect().top;
  const card=[...list.querySelectorAll('.review-card')].find(el=>el.getBoundingClientRect().bottom>top+list.clientHeight*.23);
  if(card){const detail=card.querySelector('details');detail.open=!detail.open;detail.scrollIntoView({block:'nearest'})}
 }else power(i,'hint')
}
function input(i,key,seat=null){
 if(seat!==null&&!canPlay())return;
 if(modal==='ready'&&seat===null&&key==='ok'&&menuTarget==='launch'){launchDuel();return}
 showController();
 if(key==='half'&&native&&(modal==='ready'||modal==='practice')&&$('switchReader')){$('switchReader').click();return}
 if(key==='screen'){fullscreen();return}
 if(key==='trigger'){
   if(stage==='home'&&(!modal||modal==='ready'||modal==='practice'))toggleLayout(seat??i);
   else if(!modal&&stage==='ask')helpAction(i);
   return
 }
 if(modal==='practice'){
   if(seat===null&&key==='back'){cancel();return}
   practiceInput(seat??trainingSeat,key);return
 }
 if(seat!==null){
  if(stage==='home'&&(key==='ok'||key==='pause')){
    trainingSeat=seat;
    if(!modal&&menuTarget==='solo')soloSeat=seat
  }
  if(!modal&&stage==='ask'&&players[i]?.direct){
    const p=players[i],answer=faceKeys.indexOf(key);
    if(answer>=0){choose(i,p.steering&&key==='ok'?p.cursor:answer);return}
  }
 }
 if(key==='more'){shopCount(i,1);return}
 if(key==='back'){
   const tip=!modal&&stage==='ask'&&$('lane'+i)?.querySelector('.hinttext');
   if(tip){tip.remove();return}
   if(native&&stage==='home'&&!modal){dialog('exitGame');return}
   cancel();return
 }
 if(key==='pause'){
  if(modal==='ready'){unlockMusic();$('launch').click()}
  else if(!modal&&['home','done'].includes(stage)){unlockMusic();confirm(i)}
  else if(!modal||modal==='pause')pause();
  return
 }
 if(key==='ok'){unlockMusic();confirm(i,seat!==null);return}
 if(key==='hint'){helpAction(i);return}
 if(key==='bag'){shopCount(i,1);return}
 if(key==='less'){shopCount(i,-1);return}
 if(key==='half'||key==='ice'){power(i,key);return}
 move(['up','left'].includes(key)?-1:1,['up','down'].includes(key),i)
}
// Standalone HTML is the sole user of navigator.getGamepads.
function pollWebPads(){
 let pads=[];
 try{pads=Array.from(navigator.getGamepads?.()||[]).filter(x=>x?.connected)}catch{}
 const active=canPlay(),now=performance.now(),actions=[],list=[];
 pads.forEach(p=>{
   const id='g'+p.index;
   const old=padState.get(id)||{held:{}};
   const down=b=>!!p.buttons[b]?.pressed;
   const held={pause:down(9),trigger:down(7)||(p.buttons[7]?.value||0)>.55,more:down(11),back:down(1),hint:down(2),bag:down(3),half:down(4),ice:down(5),less:down(6),screen:down(8),ok:down(0)};
   const x=p.axes[0]||0,y=p.axes[1]||0;
   const dx=Number(down(15))-Number(down(14)),dy=Number(down(13))-Number(down(12));
   const radius=Math.max(Math.abs(x),Math.abs(y));
   let latched=old.latched||false,ready=old.ready||0,axis='';
   const digital=down(12)||down(13)||down(14)||down(15);
   if(digital){
    latched=true;
    if(active&&!old.digital&&Math.abs(dx)+Math.abs(dy)===1)
      axis=dx?(dx<0?'left':'right'):(dy<0?'up':'down')
   }else if(radius<=.34)latched=false;
   else if(!active)latched=true;
   else if(!latched&&radius>=.68&&now>=ready&&Math.abs(Math.abs(x)-Math.abs(y))>=.10){
    axis=Math.abs(x)>Math.abs(y)?(x<0?'left':'right'):(y<0?'up':'down');
    ready=now+175;latched=true
   }
   const key=Object.keys(held).find(k=>held[k]&&!old.held[k]);
   list.push([id,p.id||'Gamepad',Object.keys(held).find(k=>held[k])||axis]);
   if(active&&(key||axis))actions.push([id,key||axis]);
   padState.set(id,{latched,ready,digital,held})
 });
 receivePads(list,actions)
}
function selectAnswer(i,j,fromPad=false){
 const p=players[i];
 if(!p||p.lock||stage!=='ask'||modal||p.hidden.includes(j))return;
 if(!fromPad&&duel&&paired?.some(Boolean)){
   // A teacher can point at an option without submitting a child's answer.
   document.querySelectorAll('#lane'+i+' .teacherChoice').forEach(b=>b.classList.remove('teacherChoice'));
   opt(i,j).classList.add('teacherChoice');
   $('live').textContent='Ditunjuk guru. Jawab dengan stik P'+(i+1)+'.';
   return
 }
 beginClock();choose(i,j)
}
window.addEventListener('keydown',e=>{
 if(e.target?.tagName==='INPUT')return;
 if(e.altKey||e.metaKey||e.ctrlKey||e.defaultPrevented)return;
 if(e.key==='F2'&&native){e.preventDefault();if(!e.repeat)native.postMessage('diagnostics');return}
 const k=e.key.toLowerCase(),map={arrowleft:'left',arrowright:'right',arrowup:'up',arrowdown:'down',enter:'ok',' ':'ok',escape:'back',h:'hint',q:'half',r:'ice',i:'hint',o:'half',p:'ice',t:'bag',u:'bag'};
 if(!map[k]&&!['tab','f','m'].includes(k)&&!'abcd1234'.includes(k))return;
 e.preventDefault();if(e.repeat)return;
 if(k==='f')fullscreen();else if(k==='m')toggleSound();
 else if(k==='tab')move(e.shiftKey?-1:1,false,0,true);
 else if(map[k])input(duel&&'iopu'.includes(k)?1:0,map[k]);
 else if(!modal&&stage==='ask'){
   const code='abcd1234'.indexOf(k);selectAnswer(duel&&code>=4?1:0,code%4)
 }
});
document.addEventListener('pointerdown',()=>{
 if(!modal&&stage==='ask'&&paired?.some(Boolean))return;
 document.body.classList.remove('navMode')
},true);

let idleMouse;
function mouseAwake(e){
 if(e&&e.pointerType&&e.pointerType!=='mouse')return;
 clearTimeout(idleMouse);
 document.documentElement.classList.remove('idleMouse');
 if(!document.hidden)idleMouse=setTimeout(()=>document.documentElement.classList.add('idleMouse'),3000)
}
for(const k of ['pointermove','pointerdown','pointerup','wheel','visibilitychange'])
 window.addEventListener(k,mouseAwake,{capture:true,passive:true});
mouseAwake();
