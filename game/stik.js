// Satu pengaturan untuk tiap stik selama aplikasi terbuka.
const alternate=[false,false],faceKeys=['ok','back','hint','bag'];
let soloSeat=0,trainingSeat=0;
const shapes=['<path d="M4 4L16 16M4 16L16 4"/>','<circle cx="10" cy="10" r="7"/>','<rect x="3.5" y="3.5" width="13" height="13" rx=".7"/>','<path d="M10 2L18 16H2Z"/>'];
function face(j){
 return '<span class="face f'+j+'" aria-label="Xbox '+('ABXY'[j])+' atau PS '+['silang','lingkaran','kotak','segitiga'][j]+'"><i>'+('ABXY'[j])+'</i><svg viewBox="0 0 20 20" aria-hidden="true">'+shapes[j]+'</svg></span>'
}
function padArt(){
 return '<svg class="padArt" viewBox="0 0 160 106" aria-hidden="true"><g stroke="#092e50" stroke-width="5" stroke-linejoin="round"><path fill="#446489" d="M31 28L35 8Q53 2 62 8L65 23Z"/><path class="trigger" fill="#ffda36" d="M94 20L99 6Q114 2 127 9L133 28Z"/>'+
 '<path fill="currentColor" d="M64 19C42 7 22 15 15 36L4 78C-1 104 20 111 33 95L51 75Q80 71 109 75L127 95C140 111 161 104 156 78L145 36C138 15 118 7 96 19Q80 22 64 19Z"/>'+
 '<path stroke="none" fill="#fff" opacity=".39" d="M14 54Q21 8 64 22Q79 25 96 22Q138 8 145 54Q135 20 100 31Q80 35 60 31Q24 20 14 54Z"/>'+
 '<path class="crosspad" fill="#e6fbff" d="M35 30H46V41H57V52H46V63H35V52H24V41H35Z"/><path d="M73 38H87" stroke-linecap="round"/>'+
 '<circle cx="64" cy="62" r="9" fill="#506b8c"/><circle cx="96" cy="62" r="9" fill="#506b8c"/>'+
 [[119,61],[134,46],[104,46],[119,31]].map(([x,y],j)=>'<circle class="lamp lamp'+j+'" stroke-width="3" cx="'+x+'" cy="'+y+'" r="7.5" fill="'+['#61f598','#ff697d','#67ccff','#ffe353'][j]+'"/>').join('')+'</g></svg>'
}
const modeLabel=i=>alternate[i]?'Alternatif':'Normal';
function switchText(i){
 return padArt()+'<span class="switchText"><strong>P'+(i+1)+' · '+modeLabel(i)+'</strong><small>'+(alternate[i]?'Langsung A–D':'Arah + A / ✕')+'</small></span><kbd>R2 / RT</kbd>'
}
function switches(prefix){
 return '<div class="switches">'+alternate.map((v,i)=>'<button aria-pressed="'+v+'" id="'+prefix+i+'" class="padChoice seat'+i+'">'+switchText(i)+'</button>').join('')+'</div>'
}
function bindSwitches(prefix){
 for(let i=0;i<2;i++)on(prefix+i,()=>toggleLayout(i))
}
function toggleLayout(i){
 alternate[i]=!alternate[i];
 for(const prefix of ['pick','ready','demo']){
  const b=$(prefix+i);
  if(!b)continue;
  b.innerHTML=switchText(i);b.setAttribute('aria-pressed',alternate[i])
 }
 if(modal==='practice'){trials[i].steering=false;showPractice(i)}
 $('live').textContent='Pemain '+(i+1)+' memakai mode '+modeLabel(i);
 tone('tick')
}
const trials=[{cursor:0,target:2},{cursor:0,target:2}];
function practicePage(){
 return '<div class="training">'+switches('demo')+meter()+
 '<p>Tekan <b>R2 / RT</b> di stikmu untuk ganti cara menjawab.</p>'+
 '<div id="example"></div><div class="trialKeys">'+answerIds.map(j=>'<button id="try'+j+'">'+face(j)+'<strong>'+letters[j]+'</strong></button>').join('')+'</div>'+
 '<p id="reaction" role="status"></p>'+button('dismiss','Selesai · Start','ok','primary')+'</div>'
}
function wirePractice(){
 for(const t of trials){t.cursor=0;t.steering=false}
 bindSwitches('demo');
 answerIds.forEach(j=>on('try'+j,()=>showPractice(trainingSeat,j)));
 showPractice(trainingSeat)
}
function showPractice(i,j=-1){
 trainingSeat=i;
 const trial=trials[i];
 const hit=j===trial.target;
 if(j>=0){
  trial.cursor=j;
  trial.steering=false;
  if(hit)trial.target=(j+3)%4;
  tone(hit?'ok':'no')
 }
 for(let n=0;n<2;n++)$('demo'+n).classList.toggle('demoActive',n===i);
 const direct=alternate[i]&&!trial.steering;
 $('example').innerHTML='<b>P'+(i+1)+' · Coba pilih '+letters[trial.target]+'!</b><small>'+(direct?'Tekan tombol di atas hurufnya, atau geser dulu lalu tekan A / ✕.':'Geser satu langkah, lepas arah, lalu tekan A / ✕ untuk memilih.')+'</small>';
 for(const k of answerIds){
  $('try'+k).className=(!direct&&k===trial.cursor?'aim ':'')+(j===k?(hit?'hit':'miss'):'');
  $('demo'+i).querySelector('.lamp'+k).classList.toggle('lit',j===k)
 }
 $('reaction').textContent=j===-1?'Latihan bebas tanpa waktu dan poin.':(hit?'Tepat! ':'Coba lagi. ')+'Kamu memilih '+letters[j]+'.'
}
function practiceInput(i,k){
 if(k==='pause'||(k==='back'&&!alternate[i])){cancel();return}
 const t=trials[i];
 if(k==='left'||k==='right'){
  const next=Math.max(0,Math.min(3,t.cursor+(k==='left'?-1:1)));
  if(next!==t.cursor){t.cursor=next;t.steering=true}
 }
 if(k==='ok'&&(!alternate[i]||t.steering))showPractice(i,t.cursor);
 else showPractice(i,alternate[i]?faceKeys.indexOf(k):-1)
}
