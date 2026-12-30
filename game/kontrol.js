let connected=[],slots=[null,null],padState=new Map(),nativePads=[],padProvider='';
function readNative(frames){
 nativePads=frames.map(([id,mask,x,y])=>({connected:true,index:id,axes:[x/32768,-y/32768],buttons:[4096,8192,16384,32768,256,512,0,0,32,16,64,128,1,2,4,8].map(flag=>({pressed:!!(mask&flag)}))}))
}
if(native)native.addEventListener('message',e=>{if(Array.isArray(e.data))readNative(e.data)});
function listButtons(){
 if(modal)return [...$('popup').querySelectorAll('button')].filter(b=>!b.disabled&&!b.hidden);
 return (stage==='home'?['solo','duel','guide','music','audio','settings','full']:['again','menu','report0','report1','filter']).map($).filter(b=>b&&!b.hidden&&!b.disabled)
}
function move(d,vertical=false,i=0){
 document.body.classList.add('navMode');
 if(!modal&&stage==='ask'){if(!players[i]?.lock&&players[i])stepCursor(players[i],d,vertical);return}
 if(!modal&&stage==='feedback')return;
 if(!modal&&stage==='done'&&vertical){$('reviews').scrollBy({top:d*Math.max(95,$('reviews').clientHeight*.57),behavior:'smooth'});return}
 if(modal==='refs'){ $('resources').scrollTop+=d*120;return}
 const list=listButtons(),a=list.indexOf(document.activeElement);let b;
 if(modal==='courses'&&vertical&&a>0){
  const width=Math.max(1,[...$('popup').querySelectorAll('.course')].filter(n=>n.offsetTop===list[1].offsetTop).length);
  b=a+d*width;if(b<=0)b=0;else if(b>=list.length)b=0
 }else b=(a+d+list.length)%list.length;
 list[b]?.focus({preventScroll:!modal})
}
function confirm(i){
 if(!modal&&['ask','feedback'].includes(stage)){if(players[i])choose(i,players[i].cursor);return}
 const list=listButtons(),b=document.activeElement;
 if(list.includes(b))b.click();else list[0]?.click()
}
function helpAction(i){
 if(stage==='done'&&!modal){
  const list=$('reviews'),top=list.getBoundingClientRect().top;
  const card=[...list.querySelectorAll('.review-card')].find(el=>el.getBoundingClientRect().bottom>top+list.clientHeight*.23);
  if(card){const detail=card.querySelector('details');detail.open=!detail.open;detail.scrollIntoView({block:'nearest'})}
 }else power(i,'hint')
}
function input(i,key){
 if(!document.hasFocus()||document.hidden)return;
 document.body.classList.add('navMode');
 if(key==='back'){cancel();return}
 if(key==='pause'){pause();return}
 if(key==='ok'){unlockMusic();confirm(i);return}
 if(key==='hint'){helpAction(i);return}
 if(key==='bag'){shopCount(i,1);return}
 if(key==='half'||key==='ice'){power(i,key);return}
 move(['up','left'].includes(key)?-1:1,['up','down'].includes(key),i)
}
function pollPad(){
 let web=[];
 try{web=Array.from(navigator.getGamepads?.()||[]).filter(x=>x?.connected)}catch{}
 const useNative=nativePads.length>=2||(nativePads.length&&web.length<2);
 const pads=(useNative?nativePads:web).slice(0,2);
 const kind=useNative?'x':'g',ids=pads.map((p,n)=>kind+(p.index??n));
 const changed=ids.join(',')!==connected.join(',');
 if(changed){
   const old=connected;
   if(padProvider&&padProvider!==kind){slots=[null,null];padState.clear()}
   padProvider=kind;
   for(let i=0;i<2;i++)if(!ids.includes(slots[i]))slots[i]=null;
   for(const id of ids)if(!slots.includes(id))slots[slots.indexOf(null)]=id;
   for(const id of old)if(!ids.includes(id))padState.delete(id);
   connected=ids;status();
   if(duel&&ids.length<old.length&&['ask','feedback'].includes(stage)&&!modal){
     lost='Stik terlepas. Sambungkan lagi atau pakai keyboard.';dialog('pause')
   }
 }
 const active=document.hasFocus()&&!document.hidden,now=performance.now();
 const was=stage+modal;
 pads.forEach((p,n)=>{
   const id=ids[n],i=duel?slots.indexOf(id):0;
   if(!duel&&n>0)return;
   const old=padState.get(id)||{held:{},axis:'',repeat:0};
   const down=b=>!!p.buttons[b]?.pressed;
   const held={pause:down(9),back:down(1),hint:down(2),bag:down(3),half:down(4),ice:down(5),ok:down(0)};
   const x=p.axes[0]||0,y=p.axes[1]||0;
   const axis=down(12)?'up':down(13)?'down':down(14)?'left':down(15)?'right':Math.max(Math.abs(x),Math.abs(y))<.58?'':Math.abs(x)>Math.abs(y)?x<0?'left':'right':y<0?'up':'down';
   let repeat=old.repeat;
   if(active&&was===stage+modal){
     if(axis&&(axis!==old.axis||now>=repeat)){input(i,axis);repeat=now+(axis===old.axis?215:420)}
     for(const k of Object.keys(held))if(held[k]&&!old.held[k]){
       if(!(changed&&k==='ok'))input(i,k);
       break
     }
   }
   padState.set(id,{axis,repeat,held})
 })
}
window.addEventListener('keydown',e=>{
 if(e.target?.tagName==='INPUT')return;
 if(e.altKey||e.metaKey||e.ctrlKey||e.defaultPrevented)return;
 const k=e.key.toLowerCase(),map={arrowleft:'left',arrowright:'right',arrowup:'up',arrowdown:'down',enter:'ok',' ':'ok',escape:'back',h:'hint',q:'half',r:'ice',i:'hint',o:'half',p:'ice',t:'bag',u:'bag'};
 if(!map[k]&&!['tab','f','m'].includes(k)&&!'abcde12345'.includes(k))return;
 e.preventDefault();if(e.repeat)return;
 if(k==='f')fullscreen();else if(k==='m')toggleSound();
 else if(k==='tab')move(e.shiftKey?-1:1);
 else if(map[k])input(duel&&'iopu'.includes(k)?1:0,map[k]);
 else if(!modal&&stage==='ask'){
   const code='abcde12345'.indexOf(k);choose(duel&&code>=5?1:0,code%5)
 }
});
document.addEventListener('pointerdown',()=>document.body.classList.remove('navMode'),true);
