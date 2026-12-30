const $=id=>document.getElementById(id);
const icons={
 globe:'<circle cx="12" cy="12" r="10"/><ellipse cx="12" cy="12" rx="4" ry="10"/><path d="M2 12H22M5 5Q12 9 19 5M5 19Q12 15 19 19"/>',
 calc:'<rect x="4" y="2" width="16" height="20" rx="3"/><path d="M8 6H16M8 11h1M12 11h.2M16 11h.2M8 15h1M12 15h.2M16 15v3M8 18h1M12 18h.2"/>',
 note:'<path d="M9 18V6L20 3V15M9 10L20 7"/><ellipse cx="5.8" cy="18" rx="3.2" ry="2.6" fill="currentColor"/><ellipse cx="16.8" cy="15" rx="3.2" ry="2.6" fill="currentColor"/>',
 quiet:'<path d="M3 3L21 21M9 17V10M10 6L19 3V14M10 10L19 7"/><ellipse cx="5.8" cy="18" rx="3.2" ry="2.6" fill="currentColor"/>',
 play:'<path fill="currentColor" stroke-width="3.8" d="M5 4.5L20 12 5 19.5Z"/>',
 audio:'<path fill="currentColor" d="M3 9H7L12 5V19L7 15H3Z"/><path d="M15 8Q19 12 15 16M18 5Q24 12 18 19"/>',
 muted:'<path fill="currentColor" d="M3 9H7L12 5V19L7 15H3Z"/><path d="M16 10L21 15M16 15L21 10"/>',
 full:'<path d="M4 9V4H9M15 4H20V9M4 15V20H9M15 20H20V15"/>',
 gear:'<path d="M9.5 3L10 1.8H14L14.6 4.1L17 5.5L19.4 5L21.5 8.5L19.6 10.2V14L21.5 15.5L19.3 19L16.9 18.5L14.5 20L14 22H10L9.4 19.8L7 18.5L4.5 19L2.5 15.5L4.4 13.7V10.2L2.5 8.5L4.6 5L7 5.5L9.5 4Z"/><circle cx="12" cy="12" r="3.7"/>',
 pad:'<path d="M7 5H17Q21 5 22 16Q22 22 16 16H8Q1 22 2 16Q3 5 7 5Z"/><path d="M6 10.5H10M8 8.5V12.5M15 11.8H15.1M18 9.2H18.1"/>',
 pin:'<path d="M12 22Q4 14 4 10A8 8 0 1 1 20 10Q20 14 12 22Z"/><circle cx="12" cy="10" r="2.5"/>',
 close:'<path d="M5 5L19 19M19 5L5 19"/>',ok:'<path d="M3 12L9 18 21 5"/>',
 star:'<path fill="currentColor" d="M12 2L15 8.5 22 9 17 14 18.3 21 12 17.5 5.7 21 7 14 2 9 9 8.5Z" stroke-linejoin="round" stroke-width="1.6"/>',
 pause:'<path d="M8 5V19M16 5V19" stroke-width="4.6"/>',
 time:'<circle cx="12" cy="13" r="8.5"/><path d="M10 1.5H14M12 5V1.5M12 8V13L15 15M18.5 6L20 4"/>',
 next:'<path d="M3 12H21M13 4L21 12 13 20"/>',hint:'<path d="M9 17H15C14 14 19 13 19 8.8A7 7 0 0 0 5 8.8C5 13 10 14 9 17ZM10 21H14"/>',
 home:'<path d="M2 11L12 2 22 11M5 10V21H10V15H14V21H19V10"/>',
 again:'<path d="M5 8A8 8 0 1 1 5 17M4 3V9H10"/>',
 book:'<path d="M12 6Q7 3 2 5V19Q7 17 12 20Q17 17 22 19V5Q17 3 12 6V20"/>',
 map:'<path d="M2 5L9 2 15 5 22 2V19L15 22 9 19 2 22ZM9 3V19M15 5V21"/>',
 photo:'<path d="M3 7H7L9 4H15L17 7H21V20H3Z"/><circle cx="12" cy="13" r="4"/>'
};
const icon=k=>'<svg aria-hidden="true" class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2.2">'+icons[k]+'</svg>';
const circle=(id,ic,text,css='')=>'<button id="'+id+'" class="round '+css+'" title="'+text+'" aria-label="'+text+'">'+icon(ic)+'</button>';
const button=(id,text,ic,css='')=>'<button id="'+id+'" class="btn '+css+'">'+(ic?icon(ic):'')+text+'</button>';
const stars=n=>'<div class="stars">'+[1,2,3].map(i=>'<span class="'+(n<i?'off':'')+'">'+icon('star')+'</span>').join('')+'</div>';
let stage='home',modal='',lastFocus='',sound=true,ac;
const letters='ABCD';
const native=window.chrome?.webview;
const on=(id,fn)=>$(id).onclick=fn;
const bind=(id,fn)=>{if($(id))on(id,fn)};
const focus=(id)=>{
 const b=$(id);if(!b)return;
 if(b.tagName==='BUTTON'&&document.body.classList.contains('navMode'))markMenu(b);
 b.focus({preventScroll:true})
};
// MUSIK
const scene=s=>{stage=s;document.body.classList.toggle('game',s!=='home');applyMix()};
function tone(kind){
 if(!sound||!window.AudioContext)return;
 try{
  ac=ac||new AudioContext();if(ac.state==='suspended')ac.resume().catch(()=>{});
  if(kind==='no'){tetot(ac);return}
  const seq=({boss:[196,247,294,392],ok:[523,659,784,1047],end:[523,659,784,1047,784,1047],go:[392,523,659],hint:[587,740],tick:[523]})[kind]||[590];
  seq.forEach((f,i)=>{const osc=ac.createOscillator(),g=ac.createGain(),t=ac.currentTime+i*.105;osc.frequency.value=f;
   osc.type=kind==='no'?'triangle':'sine';g.gain.setValueAtTime(.0001,t);g.gain.exponentialRampToValueAtTime(.103,t+.015);g.gain.exponentialRampToValueAtTime(.0001,t+.3);
   osc.connect(g);g.connect(ac.destination);osc.start(t);osc.stop(t+.31)})
 }catch{}
}
function toggleSound(){sound=!sound;tone('hint');tools();if(modal==='settings'||modal==='pause'){const id=document.activeElement.id;dialog(modal);focus(id)}}
function fullscreen(){
 if(native)native.postMessage('fullscreen');
 else (document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen()).catch(()=>{$('live').textContent='Gunakan F11 untuk layar penuh.'})
}
function tools(){
 $('tools').innerHTML=circle('music',musicLevel?'note':'quiet',musicLevel?'Matikan musik':'Nyalakan musik')+circle('audio',sound?'audio':'muted',sound?'Matikan efek suara':'Nyalakan efek suara')+circle('settings','gear','Pengaturan')+(apkUI?'':circle('full','full','Layar penuh'));
 on('music',()=>setMusic(musicLevel?0:lastLevel));on('audio',()=>{toggleSound();focus('audio')});on('settings',()=>dialog('settings'));bind('full',fullscreen)
}
const rule=(ic,text)=>'<div class="rule">'+icon(ic)+'<div>'+text+'</div></div>';
function dialog(mode){
 if(!modal){
   lastFocus=document.activeElement.id||(stage==='home'?menuTarget:'');
   if(stage==='ask'||stage==='feedback'){
     pausedAt=performance.now();
   }
 }
 modal=mode;applyMix();$('shade').hidden=false;['main','top'].forEach(k=>$(k).inert=true);
 let title='',content='',defaultBtn='dismiss';
 const settingsSound='<div class="setting"><div><b>Musik</b><small>Terbang Pagi</small></div><div class="choices">'+['Mati','Pelan','Sedang'].map((v,i)=>'<button id="music'+i+'" class="pill '+(i===musicLevel?'selected':'')+'" aria-pressed="'+(musicLevel===i)+'">'+v+'</button>').join('')+'</div></div><div class="setting"><b>Efek suara</b><button id="sound2" class="pill selected">'+icon(sound?'audio':'muted')+(sound?'Aktif':'Mati')+'</button></div>';
 if(mode.startsWith('net')){[title,content,defaultBtn]=netPage(mode)}else if(mode==='courses'){
  title=duel?'Duel • Pilih pelajaran':'Pilih pelajaran';defaultBtn='go-geo';content=gallery()
 }else if(mode==='ready'){
  title='Duel 2 Pemain';defaultBtn='launch';content=lobby()
 }else if(mode==='class'){
  title='Pilih kelas';defaultBtn='grade4';
  content='<div class="lesson">'+icon('calc')+' '+courses[course][0]+'</div><div class="gradecards">'+[4,5,6].map((g,i)=>'<button id="grade'+g+'" class="gradecard"><b>'+g+'</b><span><strong>Kelas '+g+'</strong><small>'+['Pola, pecahan, dan uang','FPB, KPK, dan keliling','Rasio, diskon, dan volume'][i]+'</small></span>'+icon('next')+'</button>').join('')+'</div><p class="timing">'+icon('time')+'Pilih kelas untuk soal matematika</p>';
 }else if(mode==='mode'){
   title='Pilih mode';defaultBtn='learn';content=modeMenu()
 }else if(mode==='level'){
   title='Tantangan';defaultBtn='easy';content=difficultyMenu()
 }else if(mode==='practice'){
  title='Latihan stik';defaultBtn='dismiss';content=practicePage()
 }else if(mode==='guide'){
  title='Cara Main';
  content=guideText();
 }else if(mode==='settings'){
  title='Pengaturan';content=settingsSound+rule('time','Pilih durasi saat masuk mode Tantangan. Mode Belajar selalu 5 menit.')+rule('again','Soal diacak saat bermain. Skor dan riwayat tidak disimpan.')+button('dismiss','Selesai','ok','primary')+'<button id="refs" class="text">Sumber & kredit</button>'
 }else if(mode==='pause'){
  title='Jeda';defaultBtn='resume';
  content='<p>'+subject()+' • '+modes[currentMode()].label+'</p><p>'+(lost|| (duel?players.map(p=>'P'+(p.i+1)+' • '+padTime(remainAt(pausedAt,p))).join('&ensp; |&ensp; '):timed()?'Sisa '+padTime(remainAt(pausedAt)):'Sisa '+players[0].lives+' nyawa'))+'</p>'+settingsSound+'<div class="actions">'+button('resume','Kembali Main','play','primary')+button('retire','Akhiri Ronde','star')+'</div>'+(duel?button('pairAgain','Pasangkan ulang stik','pad'):'')+(native?button('diagnostics','Cek stik · F2','gear'):'')
 }else if(mode==='exitGame'&&native){
  title='Keluar dari game?';defaultBtn='back';
  content='<div class="actions">'+button('back','Tetap Main','play','primary')+button('exitNow','Keluar','close')+'</div>'
 }else if(mode==='quit'){
  title='Akhiri ronde?';defaultBtn='back';
  content='<p>Kamu bisa melihat poin dan pembahasan sekarang.</p><div class="actions">'+button('back','Tetap Main','play','primary')+button('quit','Lihat Hasil','star')+'</div>'
 }else if(mode==='refs'){
  title='Sumber & kredit';defaultBtn='back';
  content='<div class="sources" tabindex="0" id="resources"><h3>Materi</h3>'+sources.map(([s,url])=>'<p>'+s+'<br>'+url+'</p>').join('')+'<h3>Foto • Lisensi Unsplash</h3><p>https://unsplash.com/license</p>'+Object.values(credits).map(([_,a,u])=>'<p>'+a+'<br>'+u+'</p>').join('')+'<h3>Huruf, aplikasi Windows dan pemindai QR</h3><pre id="legal"></pre></div>'+button('back','Kembali','ok','primary')
 }
 $('popup').innerHTML=circle('close','close','Tutup','close')+'<h2 id="dialogtitle">'+title+'</h2>'+content;
 $('popup').scrollTop=0;
 for(const b of $('popup').querySelectorAll('[data-course]'))b.onclick=()=>pickCourse(b.dataset.course);
 if(mode==='practice')wirePractice();
 if($('padMeter'))wireMeter();
 if(mode==='ready'){
   bindSwitches('ready');beginPairing();on('newPads',pairAgain)
 }
 bind('pairAgain',pairAgain);bind('diagnostics',()=>native.postMessage('diagnostics'));
 bind('launch',launchDuel);bind('survival',()=>start('survival'));status();
 if($('legal'))$('legal').textContent=licenses;
 for(const k of ['dismiss','resume','close'])bind(k,()=>cancel());
 bind('sound2',toggleSound);bind('refs',()=>{prev=mode;dialog('refs')});bind('retire',()=>dialog('quit'));bind('quit',()=>finish(false));
 bind('back',()=>cancel());
 bind('exitNow',()=>{if(native&&modal==='exitGame')native.postMessage('exit')});
 for(let g=4;g<=6;g++)bind('grade'+g,()=>{grade=g;dialog(duel?readyScreen():'mode')});
 for(let i=0;i<3;i++)bind('music'+i,()=>setMusic(i));
 bind('learn',()=>start('belajar'));bind('challenge',()=>dialog('level'));
 for(let k of ['easy','medium','hard'])bind(k,()=>start(k));
 if(mode.startsWith("net"))bindNet(mode);
 focus(defaultBtn)
}
function mapView(o){
 const v=o.visual;
 const coord=c=>[(c.x-91)*20,210-c.y*20];
 const pin=(c,color,letter='')=>{let [x,y]=coord(c);
 return '<g '+(letter?'data-answer="'+letters.indexOf(letter)+'" ':'')+'transform="translate('+x+' '+y+')"><ellipse rx="18" ry="6" fill="#075c78" opacity=".35"/><path d="M0 0Q-35-34-35-57A35 35 0 1 1 35-57Q35-34 0 0Z" stroke="#123756" stroke-width="10" fill="'+color+'"/><path d="M0 0Q-35-34-35-57A35 35 0 1 1 35-57Q35-34 0 0Z" stroke="#fffdf3" stroke-width="5" fill="'+color+'"/>'+(letter?'<text x="0" y="-41" font-size="46" text-anchor="middle" fill="white" font-family="Lilita">'+letter+'</text>':'<circle cy="-56" r="15" fill="white"/>')+'</g>'};
 const svg=$('maps').innerHTML;let extra='',cap='';
 if(v.trio){extra=o.opts.map((name,i)=>pin(v.trio.find(c=>c.name===name),['#1778d6','#9555ce','#e85a32','#008875'][i],letters[i])).join('');cap='Cocokkan huruf pin dengan pilihan'}
 else if(v.route){const [a,b]=v.route;extra='<path d="M'+coord(a)+'L'+coord(b)+'" stroke="#133967" stroke-width="7" stroke-dasharray="12 8"/>'+pin(a,'#1677da')+pin(b,'#e83a39');cap='Biru = awal   •   Merah = tujuan'}
 else if(v.pin){extra=pin(v.pin,'#f73c39');cap='Peta Indonesia'}
 return svg.replace('</svg>',extra+'</svg>')+'<div class="caption">'+(cap||'Kepulauan Indonesia')+'</div>'
}
function media(o){
 const v=o.visual;
 if(v.card)return wordImage(v);
 if(v.math?.kind==='ruler')return rulerImage(v.math);
 if(v.math)return mathArt(v.math);
 if(v.photo)return '<img class="'+v.photo+'" alt="Foto untuk soal geografi" src="'+photos[v.photo]+'">';
 if(v.hour){
  let dial=Array.from({length:12},(_,i)=>'<text x="'+(100+Math.sin(i*Math.PI/6)*75)+'" y="'+(106-Math.cos(i*Math.PI/6)*75)+'" font-size="19" fill="#10466e" text-anchor="middle">'+(i||12)+'</text>').join('');
  return '<div><div class="clock"><svg viewBox="0 0 200 200">'+dial+'<path d="M100 100V42" stroke="#13729c" stroke-width="6" stroke-linecap="round"/><path d="M100 100V60" transform="rotate('+v.hour*30+' 100 100)" stroke="#f04f36" stroke-width="10" stroke-linecap="round"/><circle cx="100" cy="100" r="7" fill="#123458"/></svg></div><div class="clocktext">'+v.a.name+'<br><strong>'+clock(v.hour)+'</strong></div></div>'
 }
 if(v.cm)return '<div class="scale"><h3>Jarak di peta</h3><div class="blocks">'+icon('pin')+'<i></i>'.repeat(v.cm)+icon('pin')+'</div>'+v.cm+' cm<br><br>1 ruas = 1 cm = '+v.step+' km</div>';
 return mapView(o)
}
$('scene').style.setProperty('--sea','url("'+photos.raja+'")');
$('sparks').innerHTML=[[26,18,1.7],[71,13,1.3],[19,33,1],[82,28,.9],[69,67,1.3],[30,78,.9],[76,73,.72],[37,9,.65],[12,75,1.1],[88,61,.8]].map(([x,y,w],i)=>'<i style="left:'+x+'%;top:'+y+'%;width:'+w+'rem;animation-delay:-'+(i*.63)+'s"></i>').join('');
// KONTROL
home();
setInterval(refresh,60);if(!native)setInterval(pollWebPads,25);

