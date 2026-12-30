// Hanya APK yang menyediakan penghubung jaringan lokal.
let room=null;
const readyScreen=()=>room?'netOpen':'ready';
const netChoices=(...rows)=>'<div class="gradecards modes">'+rows.join('')+'</div>';
const netIntro='<p>Hubungkan kedua HP ke Wi-Fi yang sama atau hotspot salah satu HP. Tidak perlu internet.</p>';
function makeRoom(side){
 leaveRoom();
 room={side,rival:0,seed:Math.floor(Math.random()*2147483647),address:0,state:'lobby'};
 return room
}
function leaveRoom(){
 if(!room)return;
 clearInterval(room.tick);clearTimeout(room.wait);room=null;window.Lokal?.end()
}
function netPage(m){
 if(m==='netPick')return ['Duel 2 Pemain',netChoices(
   modeCard('together','Satu layar','Dua pemain di satu perangkat.','pad','mint'),
   modeCard('create','Buat ruang','HP pertama memilih pelajaran.','star','sun'),
   modeCard('join','Gabung ruang','HP kedua memindai QR atau mengetik PIN.','pin','rose'))+netIntro,'together'];
 if(m==='netOpen')return ['Ruang duel', '<div class="lesson">'+courseName()+' • 2 menit</div><div id="invitation"><p>Menyiapkan kode…</p></div>','close'];
 if(m==='netJoin')return ['Gabung ruang',netIntro+button('scan','Pindai QR','photo','primary')+
 '<div class="manual"><b>Atau masukkan kode dari HP teman</b><label>Alamat HP<input id="hostIP" autocomplete="off" inputmode="decimal" placeholder="192.168.1.10" maxlength="15"></label><label>PIN ruang<input id="roomPin" autocomplete="off" type="tel" inputmode="numeric" maxlength="6" placeholder="6 angka"></label></div><p role="status" id="netStatus"></p>'+button('joinNow','Gabung','play','primary'),'scan'];
 if(m==='netWait')return ['Duel 2 HP','<div class="lesson">'+courseName()+' • 2 menit</div><p>Pilih kelasmu. Kelas lawan boleh berbeda.</p>'+gradeBar(room.side)+'<p>Jawab sebanyak mungkin. Jam terus berjalan tanpa jeda.</p><div id="readyBox">'+(room.side?button('imReady','Aku Siap','ok','primary'):'<p>Menunggu teman siap…</p>')+'</div>',room.side?'imReady':'close'];
 if(m==='netCount')return ['Bersiap!','<div class="bigCount" id="count">3</div><p>'+subject()+'</p>','close'];
 if(m==='netLeave')return ['Keluar duel?', '<p>Waktu tetap berjalan. Kalau keluar, duel berakhir untuk kalian berdua.</p><div class="actions">'+button('backPlay','Tetap Main','play','primary')+button('stopDuel','Keluar','close')+'</div>','backPlay'];
 if(m==='netResult')return ['Waktu habis!','<p>Mencocokkan skor akhir…</p>','close'];
 return ['Belum terhubung','<p>'+(room?.message||'Ruang telah ditutup.')+'</p>'+netIntro+button('netAgain','Coba Lagi','again','primary'),'netAgain']
}
function cancelNet(){
 if(modal==='netLeave'){closeDialog(false);return}
 if(modal==='netResult')return;
 if(modal==='netPick'){home();return}
 if(modal==='netCount'){lanSend('quit');leaveRoom();home();return}
 leaveRoom();duel=true;dialog('netPick')
}
function joinRoom(ip,pin){
 if(modal!=='netJoin')return;
 if(!/^\d{1,3}(\.\d{1,3}){3}$/.test(ip)||!/^\d{6}$/.test(pin)){
  $('netStatus').textContent='Periksa alamat dan enam angka PIN.';return
 }
 $('joinNow').disabled=$('scan').disabled=true;
 $('netStatus').textContent='Menghubungkan…';window.Lokal.join(ip,pin)
}
function openRoom(){window.Lokal.host(room.address)}
function bindNet(m){
 if(m==='netWait')wireGrades();
 bind('together',()=>{leaveRoom();duel=true;dialog('courses')});
 bind('create',()=>{makeRoom(0);duel=true;dialog('courses')});
 bind('join',()=>{makeRoom(1);dialog('netJoin')});
 if(m==='netOpen')openRoom();
 if(m==='netResult')$('close').hidden=true;
 bind('scan',()=>window.Lokal.scan());
 bind('joinNow',()=>joinRoom($('hostIP').value.trim().replaceAll(',','.'),$('roomPin').value.trim()));
 bind('imReady',()=>{lockGrade();$('readyBox').innerHTML='<p>Menunggu teman memulai…</p>';lanSend('ready',grade)});
 bind('netAgain',cancelNet);bind('backPlay',cancelNet);bind('stopDuel',()=>finish(false))
}
function lockGrade(){
 grade=battleGrades[room.side];
 for(const b of document.querySelectorAll('.gradeBar button'))b.disabled=true
}
function lanSend(type,...args){
 if(room)window.Lokal.send([type,...args].join('|'))
}
function countdown(delay){
 const r=room;
 r.state='count';dialog('netCount');const deadline=performance.now()+delay;
 let last=0;
 r.tick=setInterval(()=>{
  if(room!==r){clearInterval(r.tick);return}
  const t=Math.ceil((deadline-performance.now())/1000);
  if(t>0){if(t!==last){last=t;$('count').textContent=t;tone('tick')}return}
  clearInterval(r.tick);r.state='playing';start('lan');players[0].expires=deadline+120000
 },35)
}
function lanEnd(timeout){
 const r=room;
 if(!timeout){lanSend('quit');lanReport('Duel dihentikan');return}
 scene('waiting');r.state='waiting';dialog('netResult');
 lanSend('final',players[0].score);
 r.wait=setTimeout(()=>lanReport('Koneksi terputus'),6500);
 if(r.final)compareFinal()
}
function compareFinal(){
 const d=players[0].score-room.rival;
 lanReport(d===0?'Duel seri!':d>0?'Kamu menang!':'Lawan menang!')
}
function lanReport(outcome){
 if(!room||room.state==='done')return;
 const r=room;
 clearTimeout(r.wait);r.state='done';r.outcome=outcome;
 closeDialog(false);scene('done');showReport(0);if(players[0].hits)cheer();else tone('end');
 window.Lokal.end()
}
function lostRoom(message){
 if(!room||room.state==='done')return;
 if(['playing','waiting'].includes(room.state)){lanReport(message);return}
 clearInterval(room.tick);room.message=message;room.state='error';window.Lokal.end();dialog('netError')
}
window.lanEvent=(type,...args)=>{
 const r=room;if(!r||r.state==='done')return;
 if(type==='open'&&modal==='netOpen'){
  const [ip,pin,image,count]=args;
  $('invitation').innerHTML='<img id="qrCode" alt="QR ruang duel"><div class="netCode"><b id="ipLabel"></b> • PIN <b id="pinLabel"></b></div><p>Di HP kedua pilih Gabung ruang, lalu Pindai QR.</p>'+(count>1?'<button class="pill" id="switchIP">Ganti alamat</button>':'');
  $('qrCode').src='data:image/png;base64,'+image;$('ipLabel').textContent=ip;$('pinLabel').textContent=pin;
  bind('switchIP',()=>{r.address=(r.address+1)%count;dialog('netOpen')});return
 }
 if(type==='scanFail'&&modal==='netJoin'){$('netStatus').textContent='Kamera tidak tersedia. Ketik alamat dan PIN dari HP teman.';return}
 if(type==='scanned'&&modal==='netJoin'){
  $('hostIP').value=args[0];$('roomPin').value=args[1];joinRoom(...args);return
 }
 if(type==='error'){
  if(modal==='netJoin'&&r.state==='lobby'){
   $('joinNow').disabled=$('scan').disabled=false;
   $('netStatus').textContent='Cek alamat, PIN, dan Wi-Fi. Coba hotspot jika Wi-Fi membatasi koneksi.';return
  }
  if(r.state==='playing'&&r.final)return;
  lostRoom(modal==='netOpen'?'Aktifkan Wi-Fi atau hotspot lalu buat ruang lagi.':'Koneksi terputus');return
 }
 if(type==='peer'&&r.side===0&&modal==='netOpen'){
  dialog('netWait');lanSend('config',trackMode||course,battleGrades[0],r.seed);return
 }
 if(type!=='data')return;
 const [op,x,y,z]=args[0].split('|'),v=Number(x);
 if(op==='quit'){lostRoom('Teman keluar');return}
 if(op==='config'&&r.side===1&&modal==='netJoin'&&[...Object.keys(courses),'daily','map'].includes(x)&&[4,5,6].includes(+y)&&Number.isInteger(+z)&&+z>=0&&+z<2147483648){
  trackMode=['daily','map'].includes(x)?x:'';course=x==='map'?'geo':x==='daily'?'math':x;r.seed=+z;dialog('netWait')
 }else if(op==='ready'&&r.side===0&&modal==='netWait'){
  $('readyBox').innerHTML=([4,5,6].includes(v)?'<p>P2 siap • Kelas '+v+'</p>':'')+button('goLan','Mulai Duel','play','primary');
  on('goLan',()=>{lockGrade();r.ping=performance.now();$('goLan').disabled=true;lanSend('ping')})
 }else if(op==='ping'&&r.side===1&&modal==='netWait'){lanSend('pong')}
 else if(op==='pong'&&r.side===0&&r.ping&&modal==='netWait'){
  const wait=Math.min(400,Math.round((performance.now()-r.ping)/2));
  lanSend('go',3000-wait);countdown(3000)
 }else if(op==='go'&&r.side===1&&modal==='netWait'&&v>=2600&&v<=3000)countdown(v);
 else if(['score','final'].includes(op)&&['count','playing','waiting'].includes(r.state)&&Number.isSafeInteger(v)&&v>=r.rival&&v%50===0){
  r.rival=v;if($('roundtag'))$('roundtag').textContent='Lawan • '+v;
  if(op==='final'){r.final=true;if(r.state==='waiting')compareFinal()}
 }
};

