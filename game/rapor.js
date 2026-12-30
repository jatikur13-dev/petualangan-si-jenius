function medal(rate,n){
 return !n?'Belum dinilai':rate>=.9?'💎 Berlian':rate>=.75?'🥇 Emas':rate>=.6?'🥈 Perak':'🥉 Perunggu'
}
function awards(p,a){
 const titles=[];
 if(p.hits>=5&&a.rate>=.75){
   if(course==='math')titles.push('Raja Hitung');
   if(course==='geo')titles.push('Master Nusantara');
   if(['ipa','mix','umum','id','en','sejarah'].includes(course))titles.push('Profesor Cilik')
 }
 const fast=p.log.filter(q=>q.hit&&q.elapsed<3000).length;
 if(fast>=5&&a.rate>=.75)titles.push('Si Paling Cepat');
 if(p.bossCount)titles.push('Penakluk Boss × '+p.bossCount);
 return titles.join(' • ')
}
function lessonReport(records){
 const topics=new Map();
 for(const q of records){
  if(q.chosen<0&&!q.timedOut)continue;
  const skill=q.skill;
  if(!topics.has(skill))topics.set(skill,[0,0]);
  const x=topics.get(skill);x[0]+=Number(q.hit);x[1]++
 }
 function group(good){
  const list=[...topics].filter(([,s])=>(s[0]/s[1]>=.75)===good);
  return list.map(([name,[hits,n]])=>'<span>'+name+' <b>'+hits+'/'+n+'</b></span>').join('')||'Belum ada'
 }
 return '<article class="topics-card"><h3>Rapor materi</h3><h4>Sudah dikuasai</h4><div>'+group(true)+'</div><h4>Yuk, latih lagi</h4><div>'+group(false)+'</div></article>'
}
function showReport(id){
 viewPlayer=id;
 const p=players[id],log=p.log,stat=appreciation(log.filter(q=>q.chosen>=0||q.timedOut));
 const late=log.filter(q=>q.timedOut).length;
 const {title,n,right,accuracy,rate,tip}=stat,missed=log.length-n,wrong=n-right;
 const winner=mode==='lan'?room.outcome:!duel?'':players[0].score===players[1].score?'Duel seri!':'Pemain '+(players[0].score>players[1].score?'1':'2')+' menang!';
 const line=mode==='lan'?'<div class="duel-tabs"><strong>'+winner+'</strong><b>Kamu '+p.score+' • Lawan '+room.rival+'</b></div>':duel?'<div class="duel-tabs"><strong>'+winner+'</strong>'+players.map(v=>'<button class="pill '+(v.i===id?'selected':'')+'" id="report'+v.i+'">P'+(v.i+1)+' • '+v.score+'</button>').join('')+'</div>':'';
 const prizes=awards(p,stat);
 const heading='<header class="total"><div class="badgeGroup">'+buddy('dance')+'<div><div class="subject-label">'+(duel?'Pemain '+(id+1)+' • ':'')+medal(rate,n)+'</div><h1>'+title+'</h1></div></div><div class="total-score"><b>'+p.score+' poin</b><span>'+right+' benar dari '+n+' soal</span></div></header>';
 const metrics='<div class="metrics"><div class="metrics-row"><span>'+accuracy+' tepat</span><span>'+wrong+' salah</span><span>'+p.best+' beruntun</span></div>'+(prizes?'<p>'+prizes+'</p>':'')+'</div>';
 $('main').innerHTML='<section class="panel summary final"><div>'+line+heading+'</div>'+metrics+
 '<div class="review-nav"><h2 id="review-label">Rapor</h2><button class="pill" id="filter"></button></div><section id="reviews" aria-labelledby="review-label" tabindex="0"></section><div class="summary-actions">'+button('menu','Ke Menu','home')+button('again','Main Lagi','again','primary')+'</div></section>';
 let all=wrong+missed===0,visible=[],count=0;
 const reviews=$('reviews');
 function append(){
  const batch=visible.slice(count,count+5);count+=batch.length;
  reviews.insertAdjacentHTML('beforeend',batch.map(i=>reviewCard(log[i],i)).join(''))
 }
 function update(){
  $('filter').hidden=!(right&&(wrong+missed));
  $('filter').textContent=all?'Perlu dilatih':'Lihat semua';
  $('review-label').textContent=!log.length?'Belum ada jawaban':all?'Pembahasan '+log.length+' soal':(wrong-late)+' salah'+(late?' • '+late+' waktu habis':'')+(missed?' • '+missed+' belum dijawab':'');
  visible=log.map((q,i)=>i).filter(i=>all||!log[i].hit);count=0;
  const lesson=duel||mode==='lan'?courseName()+' • Kelas '+p.grade:subject();
  reviews.innerHTML='<div class="summary-copy">'+lesson+' • '+modes[mode].label+(challenge()?' • Level '+p.speedLevel:'')+'<p>'+tip+(late?' Waktu habis juga mengurangi satu nyawa.':'')+(missed?' Soal yang belum dijawab bebas nilai.':'')+'</p></div>'+lessonReport(log);
  append();reviews.scrollTop=0
 }
 reviews.onscroll=()=>{if(count<visible.length&&reviews.scrollTop+reviews.clientHeight>=reviews.scrollHeight-600)append()};
 update();on('filter',()=>{all=!all;update()});on('again',()=>{if(mode==='lan'){home();$('duel').click()}else start(mode)});on('menu',home);
 for(let i=0;i<2;i++)bind('report'+i,()=>showReport(i));
 focus('again');$('live').textContent=winner+' '+title+' '+p.score+' poin. '+right+' benar dari '+n+' jawaban.'
}
