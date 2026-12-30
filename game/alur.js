function modeCard(id,name,description,symbol,accent){
 return '<button class="gradecard modecard '+accent+'" id="'+id+'"><b>'+icon(symbol)+'</b><span><strong>'+name+'</strong><small>'+description+'</small></span>'+icon('next')+'</button>'
}
function modeMenu(){
 return '<div class="lesson">'+courses[course][1]+' '+subject()+'</div><div class="gradecards modes">'+
 modeCard('learn','Belajar • 5 menit','Soal tanpa batas. Salah pun waktumu tidak dipotong.','book','mint')+
 modeCard('challenge','Tantangan','Tiap 5 soal, langit berubah dan jam makin cepat hingga 1,3×.','time','sun')+
 modeCard('survival','Survival • 3 nyawa','20 detik tiap soal. Salah atau waktu habis, hilang 1 nyawa.','heart','rose')+'</div>'
}
function difficultyMenu(){
 return '<div class="lesson">'+icon('time')+'Jam makin cepat tiap 5 jawaban</div><div class="gradecards levels">'+
 ['easy','medium','hard'].map((k,i)=>'<button class="gradecard levelcard '+['mint','sun','rose'][i]+'" id="'+k+'"><b>'+icon('time')+'</b><span><strong>'+modes[k].label+'</strong><small>'+['Easy','Medium','Hard'][i]+'</small></span><em>'+['3 menit','2 menit','60 detik'][i]+'</em></button>').join('')+
 '</div><div class="timing bonus-rule"><span>'+icon('ok')+' Benar +1 detik</span><span>'+icon('close')+' Salah −3 detik</span></div>'
}
function padTime(ms){
 const s=Math.ceil(Math.max(0,ms)/1000);
 return Math.floor(s/60)+':'+String(s%60).padStart(2,'0')
}
function tetot(ctx){
 // Dua bunyi pendek dari osilator yang ditapis, volumenya turun halus.
 for(const [dt,from,to,len] of [[0,345,286,.13],[.154,210,143,.29]]){
   const t=ctx.currentTime+dt,osc=ctx.createOscillator(),g=ctx.createGain(),filter=ctx.createBiquadFilter();
   osc.type='square';osc.frequency.setValueAtTime(from,t);osc.frequency.exponentialRampToValueAtTime(to,t+len*.87);
   filter.type='lowpass';filter.frequency.value=1060;filter.Q.value=.48;
   g.gain.setValueAtTime(.0001,t);g.gain.linearRampToValueAtTime(.084,t+.011);
   g.gain.setValueAtTime(.072,t+len*.65);g.gain.exponentialRampToValueAtTime(.0001,t+len);
   osc.connect(filter);filter.connect(g);g.connect(ctx.destination);osc.start(t);osc.stop(t+len+.01)
 }
}
