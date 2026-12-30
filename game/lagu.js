// Terbang Pagi. Musik dan efek punya kontrol terpisah.
const phoneUI = matchMedia('(pointer: coarse)').matches || navigator.maxTouchPoints>0;
const apkUI = location.hostname==='jelajah.invalid' && /Android/i.test(navigator.userAgent);
document.body.classList.toggle('touch',phoneUI);
let musicLevel=1, lastLevel=1, appVisible=true,unlocked=false,player=null,track=null,mix=null;
function targetLevel(){
 if(!appVisible||document.hidden||modal==='pause'||modal==='quit')return 0;
 const factor=stage==='feedback' ? .36:stage==='ask' ? .76:1;
 return [0,.19,.4][musicLevel]*factor
}
function applyMix(){
 if(!player||!track)return;
 const amp=targetLevel();
 if(!amp){
  mix.gain.cancelScheduledValues(player.currentTime);mix.gain.value=0;
  if(player.state==='running')player.suspend().catch(()=>{});
  return
 }
 if(player.state==='suspended')player.resume().catch(()=>{});
 mix.gain.setTargetAtTime(amp,player.currentTime,.075)
}
async function unlockMusic(){
 unlocked=true;
 if(!musicLevel||!appVisible||document.hidden||!window.AudioContext)return;
 if(player){if(player.state==='suspended'&&targetLevel())player.resume().catch(()=>{});return}
 try{
  player=new AudioContext({latencyHint:'playback'});
  if(player.state==='suspended')player.resume().catch(()=>{});
  const bytes=Uint8Array.from(atob(songData),c=>c.charCodeAt(0));
  const buf=await player.decodeAudioData(bytes.buffer);
  mix=player.createGain();mix.gain.value=0;mix.connect(player.destination);
  track=player.createBufferSource();track.loop=true;track.buffer=buf;track.connect(mix);
  track.start();applyMix()
 }catch(e){
  if(player)player.close().catch(()=>{});player=null;track=null;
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

