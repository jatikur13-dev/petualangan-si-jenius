// Home and report use Terbang Pagi. During a round the four arrangements
// are sequenced in the same context. Effects have a separate switch and bus.
const phoneUI=matchMedia('(pointer: coarse)').matches||navigator.maxTouchPoints>0;
const apkUI=location.hostname==='jelajah.invalid'&&/Android/i.test(navigator.userAgent);
document.body.classList.toggle('touch',phoneUI);
let musicLevel=1,lastLevel=1,appVisible=true,adaptive=true;
let player=null,track=null,mix=null,titleBus=null,quizBus=null,conductor=null;
let journey=-1;
function currentJourney(){
 if(challenge())return players[0].speedLevel-1;
 // Share one musical clock on the couch without touching either player's timer.
 const correct=players.reduce((sum,p)=>sum+p.hits,0);
 return Math.min(3,Math.floor(correct/(5*players.length)))
}
function calmScore(){return !adaptive||mode==='belajar'}
function syncJourney(){
 if(stage==='feedback'){applyMix();return}
 const index=stage==='ask'?currentJourney():-1;
 if(index!==journey){
   const first=journey<0;journey=index;
   if(index<0)delete document.body.dataset.sky;
   else document.body.dataset.sky=String(index);
   if(player){
     if(index>=0)conductor.set(index,calmScore(),first);
     if(first||index<0)routeScore()
   }
 }
 applyMix()
}
function targetLevel(){
 if(!appVisible||document.hidden||modal==='pause'||modal==='quit')return 0;
 const factor=stage==='feedback'?.46:stage==='ask'?.84:1;
 return [0,.19,.4][musicLevel]*factor
}
function glide(param,value,time){
 const now=player.currentTime;
 if(param.cancelAndHoldAtTime)param.cancelAndHoldAtTime(now);
 else{const old=param.value;param.cancelScheduledValues(now);param.setValueAtTime(old,now)}
 param.linearRampToValueAtTime(value,now+time)
}
function routeScore(){
 glide(titleBus.gain,journey<0?1:0,.38);
 glide(quizBus.gain,journey<0?0:1.45,.38)
}
function applyMix(){
 if(!player)return;
 const amp=targetLevel();
 conductor.run(amp>0&&journey>=0);
 if(!amp){
   mix.gain.cancelScheduledValues(player.currentTime);
   mix.gain.setValueAtTime(0,player.currentTime);
   if(player.state==='running')player.suspend().then(()=>{
     if(player&&targetLevel())player.resume().catch(()=>{})
   }).catch(()=>{});
   return
 }
 if(player.state==='suspended')player.resume().catch(()=>{});
 glide(mix.gain,amp,.16)
}
async function unlockMusic(){
 if(!targetLevel()||!window.AudioContext)return;
 if(player){if(player.state==='suspended')player.resume().catch(()=>{});return}
 try{
   const ctx=new AudioContext({latencyHint:'playback'});player=ctx;
   mix=ctx.createGain();mix.gain.value=0;mix.connect(ctx.destination);
   titleBus=ctx.createGain();titleBus.gain.value=0;titleBus.connect(mix);
   quizBus=ctx.createGain();quizBus.gain.value=0;quizBus.connect(mix);
   conductor=makeConductor(ctx,quizBus);
   if(journey>=0)conductor.set(journey,calmScore(),true);
   routeScore();applyMix();
   const bytes=Uint8Array.from(atob(songData),c=>c.charCodeAt(0));
   const buf=await ctx.decodeAudioData(bytes.buffer);
   track=ctx.createBufferSource();track.loop=true;track.buffer=buf;
   track.connect(titleBus);track.start()
 }catch(e){
   if(!conductor&&player){player.close().catch(()=>{});player=null}
   $('live').textContent='Musik belum dapat diputar.'
 }
}
function setMusic(v){
 musicLevel=v;
 if(v)lastLevel=v;
 if(v&&!player)unlockMusic();
 applyMix();tools();
 if(modal==='settings'||modal==='pause'){dialog(modal);focus('music'+v)}
 else if(stage==='home')focus('music')
}
function toggleTempo(){
 adaptive=!adaptive;
 if(conductor&&journey>=0)conductor.set(journey,calmScore(),false);
 dialog(modal);focus('tempoMode')
}
function scoreSettings(){
 const now=journey<0?'Terbang Pagi':journeys[journey].name+' · '+(calmScore()?100:journeys[journey].bpm)+' BPM';
 const fixed=journey>=0&&mode==='belajar';
 return '<div class="setting scoreSettings"><div><b>Musik</b><small>'+now+'</small></div><div class="choices">'+
 ['Mati','Pelan','Sedang'].map((v,i)=>'<button id="music'+i+'" class="pill '+(i===musicLevel?'selected':'')+'" aria-pressed="'+(musicLevel===i)+'">'+v+'</button>').join('')+'</div></div>'+
 '<div class="setting soundSettings"><div><b>Tempo musik</b>'+(fixed?'<small>Belajar selalu tenang</small>':'<button type="button" id="tempoMode" class="pill selected" aria-pressed="'+adaptive+'">'+icon('note')+(adaptive?'Dinamis':'Tetap')+'</button>')+'</div>'+
 '<div><b>Efek suara</b><button id="sound2" class="pill selected">'+icon(sound?'audio':'muted')+(sound?'Aktif':'Mati')+'</button></div></div>'
}
function gameVisible(value){
 appVisible=value;
 if(!value){loseFocus();if(ac?.state==='running')ac.suspend().catch(()=>{})}
 applyMix()
}
function backInGame(){if(stage==='home'&&!modal)return false;cancel();return true}
window.addEventListener('pointerup',unlockMusic,{capture:true});
window.addEventListener('keydown',unlockMusic,{capture:true});
window.addEventListener('blur',()=>gameVisible(false));
window.addEventListener('focus',()=>gameVisible(true));
document.addEventListener('visibilitychange',()=>gameVisible(!document.hidden));
