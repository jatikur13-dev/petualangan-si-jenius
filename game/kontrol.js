let connected=[],slots=[null,null],padState=new Map(),nativePads=[],padProvider='';
// Menu seats are temporary. The duel only accepts explicit, ordered claims.
let paired=null,blocked=new Set(),joinFrame=false;
function unpair(){paired=null;blocked.clear()}
function beginPairing(){unpair();paired=[null,null]}
function missingSeat(){
 return paired?paired.findIndex(id=>id!==null&&!connected.includes(id)):-1
}
function lobbyStatus(){
 const next=paired.indexOf(null);
 for(let i=0;i<2;i++){
  const el=$('pad'+i),slot=connected.indexOf(paired[i]);
  el.className=slot>=0?'joined':next===i?'waiting':'';
  el.textContent=slot>=0?'✓ P'+(i+1)+' · Stik '+(slot+1):next===i?'P'+(i+1)+' · Tekan A / ✕':'P2 · Tunggu P1'
 }
 $('joinNote').textContent=connected.length+' stik terdeteksi. '+(next===0?'P1, tekan A atau ✕ di stikmu.':next===1?'P2, tekan A atau ✕ di stik lain.':'Keduanya siap! Tekan Start untuk bermain.');
 $('launch').disabled=next===1;
 $('launch').innerHTML=icon('play')+(next===0&&connected.length?'Main tanpa stik':next===1?'Menunggu P2':'Mulai Duel');
 $('newPads').hidden=next===0
}
function launchDuel(){
 if(paired[0]===null)paired=[]; // Keyboard or touch-only start.
 if(paired.includes(null)||missingSeat()>=0)return;
 blocked=new Set(connected.filter(id=>!paired.includes(id)));
 start('duel')
}
function claim(id,key){
 const next=paired.indexOf(null),seat=paired.indexOf(id);
 if(key==='ok'&&seat<0&&next>=0&&!joinFrame){
   paired[next]=id;joinFrame=true;tone('hint');status();
   if(next===1)focus('launch');
   return
 }
 if(key==='trigger'&&seat>=0)toggleLayout(seat);
 if(key==='back'&&(next===0||seat>=0)){
   if(next===1){beginPairing();status()}else cancel()
 }
}
function padAction(id,key){
 if(paired){
   const seat=paired.indexOf(id);
   if(modal==='ready'&&paired.includes(null)){claim(id,key);return}
   const missing=missingSeat();
   if(missing>=0&&modal==='pause'&&seat<0&&key==='ok'&&!blocked.has(id)&&!joinFrame){
     paired[missing]=id;joinFrame=true;updateLost();return
   }
   if(seat<0)return;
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
let hostActive=false,menuTarget='solo',syncOnReturn=false;
const canPlay=()=>!document.hidden&&(native?hostActive:document.hasFocus());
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
function readNative(frames){
 nativePads=frames.map(([id,mask,x,y])=>({connected:true,index:id,axes:[x/32768,-y/32768],buttons:[4096,8192,16384,32768,256,512,1024,2048,32,16,64,128,1,2,4,8].map(flag=>({pressed:!!(mask&flag)}))}))
}
if(native)native.addEventListener('message',e=>{
 const packet=e.data;
 if(!packet||typeof packet.hostActive!=='boolean'||!Array.isArray(packet.frames))return;
 const resumed=!hostActive;
 hostActive=packet.hostActive;
 if(!hostActive){gameVisible(false);syncOnReturn=true;return}
 if(resumed)gameVisible(true);
 if(packet.reset)syncOnReturn=true;
 readNative(packet.frames);
 // Handle each transition, even if press and release arrive in one timer tick.
 pollPad()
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
function move(d,vertical=false,i=0){
 document.body.classList.add('navMode');
 if(!modal&&stage==='ask'){if(!players[i]?.lock&&players[i])stepCursor(players[i],d,vertical);return}
 if(!modal&&stage==='feedback')return;
 if(!modal&&stage==='done'&&vertical){$('reviews').scrollBy({top:d*Math.max(95,$('reviews').clientHeight*.57),behavior:'smooth'});return}
 if(modal==='refs'){ $('resources').scrollTop+=d*120;return}
 if(vertical&&modal==='guide'){
  const box=$('popup'),before=box.scrollTop;
  box.scrollTop+=d*Math.max(90,box.clientHeight*.55);
  if(box.scrollTop!==before)return
 }
 const list=listButtons(),a=list.indexOf(selectedButton(list));let b;
 if(!modal&&stage==='home'&&vertical&&$('solo').offsetTop===$('duel').offsetTop){
  const id=list[a]?.id;
  const rows=[['solo','duel'],['guide','practice'],['pick0','pick1']];
  const row=rows.findIndex(r=>r.includes(id));
  if(row>=0){focus(rows[row+d]?.[rows[row].indexOf(id)]||'settings');return}
  if(['music','audio','settings','full'].includes(id)&&d>0){focus('solo');return}
 }
 if(modal==='courses'&&vertical&&a>0){
  const width=Math.max(1,[...$('popup').querySelectorAll('.course')].filter(n=>n.offsetTop===list[1].offsetTop).length);
  b=a+d*width;if(b<=0)b=0;else if(b>=list.length)b=0
 }else b=(a+d+list.length)%list.length;
 if(list[b]){markMenu(list[b]);list[b].focus({preventScroll:!modal})}
}
function confirm(i){
 if(!modal&&['ask','feedback'].includes(stage)){if(players[i])choose(i,players[i].cursor);return}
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
 if(!canPlay())return;
 showController();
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
    const answer=faceKeys.indexOf(key);
    if(answer>=0){choose(i,answer);return}
    if(['up','down','left','right'].includes(key))return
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
 if(key==='ok'){unlockMusic();confirm(i);return}
 if(key==='hint'){helpAction(i);return}
 if(key==='bag'){shopCount(i,1);return}
 if(key==='less'){shopCount(i,-1);return}
 if(key==='half'||key==='ice'){power(i,key);return}
 move(['up','left'].includes(key)?-1:1,['up','down'].includes(key),i)
}
function pollPad(){
 if(native&&!hostActive)return;
 let web=[];
 try{web=Array.from(navigator.getGamepads?.()||[]).filter(x=>x?.connected)}catch{}
 // Never combine duplicate WebView + SDL representations of a single stick.
 const useNative=nativePads.length>0||(paired?.some(id=>id?.startsWith('s'))&&stage!=='home');
 const pads=useNative?nativePads:web;
 const kind=useNative?'s':'g',ids=pads.map((p,n)=>kind+(p.index??n));
 joinFrame=false;
 if(ids.join(',')!==connected.join(',')){
   const old=connected;
   const reconnecting=!!lost&&modal==='pause';
   if(padProvider&&padProvider!==kind){slots=[null,null];padState.clear()}
   padProvider=kind;
   slots=slots.map(id=>ids.includes(id)?id:null);
   for(const id of old)if(!ids.includes(id))padState.delete(id);
   connected=ids;
   if(modal==='ready'&&missingSeat()>=0)beginPairing();
   status();
   if(ids.length&&canPlay()&&!paired)showController();
   if(['ask','feedback'].includes(stage)){
    if(paired?.length){
      for(const id of old)if(!paired.includes(id)&&!reconnecting)blocked.add(id);
      if(missingSeat()>=0||lost)updateLost()
    }else if(!paired&&!ids.length&&old.length&&!modal){
      lost='Stik terlepas. Sambungkan lagi, lalu tekan Start.';dialog('pause')
    }
   }
   if(reconnecting||lost&&modal==='pause')syncOnReturn=true
 }
 const active=canPlay(),now=performance.now();
 const sync=syncOnReturn;
 if(active)syncOnReturn=false;
 const was=stage+modal;
 pads.forEach((p,n)=>{
   const id=ids[n];
   const old=padState.get(id)||{held:{},axis:'',repeat:0};
   const down=b=>!!p.buttons[b]?.pressed;
   const held={pause:down(9),trigger:down(7)||(p.buttons[7]?.value||0)>.55,more:down(11),back:down(1),hint:down(2),bag:down(3),half:down(4),ice:down(5),less:down(6),screen:down(8),ok:down(0)};
   const x=p.axes[0]||0,y=p.axes[1]||0;
   const axis=down(12)?'up':down(13)?'down':down(14)?'left':down(15)?'right':Math.max(Math.abs(x),Math.abs(y))<.58?'':Math.abs(x)>Math.abs(y)?x<0?'left':'right':y<0?'up':'down';
   let repeat=old.repeat;
   if(!axis)repeat=0;
   if(!active||sync){repeat=axis?Infinity:0}
   else if(was===stage+modal){
     if(axis&&(axis!==old.axis||now>=repeat)){padAction(id,axis);repeat=now+(axis===old.axis?215:420)}
     for(const k of Object.keys(held))if(held[k]&&!old.held[k]){
       if(was===stage+modal)padAction(id,k);
       break
     }
   }
   if(axis&&was!==stage+modal)repeat=Infinity;
   padState.set(id,{axis,repeat,held})
 })
}
window.addEventListener('keydown',e=>{
 if(e.target?.tagName==='INPUT')return;
 if(e.altKey||e.metaKey||e.ctrlKey||e.defaultPrevented)return;
 const k=e.key.toLowerCase(),map={arrowleft:'left',arrowright:'right',arrowup:'up',arrowdown:'down',enter:'ok',' ':'ok',escape:'back',h:'hint',q:'half',r:'ice',i:'hint',o:'half',p:'ice',t:'bag',u:'bag'};
 if(!map[k]&&!['tab','f','m'].includes(k)&&!'abcd1234'.includes(k))return;
 e.preventDefault();if(e.repeat)return;
 if(k==='f')fullscreen();else if(k==='m')toggleSound();
 else if(k==='tab')move(e.shiftKey?-1:1);
 else if(map[k])input(duel&&'iopu'.includes(k)?1:0,map[k]);
 else if(!modal&&stage==='ask'){
   const code='abcd1234'.indexOf(k);choose(duel&&code>=4?1:0,code%4)
 }
});
document.addEventListener('pointerdown',()=>document.body.classList.remove('navMode'),true);
