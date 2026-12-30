const canFreeze=()=>mode!=='survival'&&mode!=='lan';
// Deadlines use real milliseconds. Rewards and penalties use game milliseconds.
// Keep the exact balance while a locked solo answer is being shown.
const remainAt=(t,p=players[0])=>p.balance??Math.max(0,p.expires-Math.max(p.iceUntil,t))*p.rate;
function openQuestionClock(p){
 const now=performance.now();
 p.q.opened=now;
 if(mode==='survival'){
   p.balance=null;
   p.expires=now+modes.survival.seconds*1000
 }else if(challenge()){
   const ms=p.balance??modes[mode].seconds*1000;
   p.speedLevel=1+Math.min(3,Math.floor(p.log.length/5));
   p.rate=(9+p.speedLevel)/10;
   p.balance=null;
   p.expires=Math.max(now,p.iceUntil)+ms/p.rate
 }
}
function roundBadge(p){
 if(mode==='survival')return '<span class="tag lifeTag" role="img" id="lives">'+icon('heart').repeat(3)+'</span>';
 if(challenge())return '<span class="tag paceTag"><b>Lv. '+p.speedLevel+'</b> '+p.rate.toFixed(1).replace('.',',')+'×</span>';
 return '<span class="tag mode-tag">'+modes[mode].label+'</span>'
}
function pauseSummary(){
 if(duel)return players.map(p=>'P'+(p.i+1)+' • '+padTime(remainAt(pausedAt,p))).join('&ensp; |&ensp; ');
 const p=players[0];
 return 'Sisa '+padTime(remainAt(pausedAt,p))+(mode==='survival'?' • '+p.lives+' nyawa':challenge()?' • Level '+p.speedLevel:'')
}
const answerIds=[0,1,2,3];
const optId=(i,j)=>'ans'+i+'-'+j;
const opt=(i,j)=>$(optId(i,j));
const playerState=i=>({i,expires:0,iceUntil:0,balance:null,rate:1,speedLevel:1,finished:false,score:0,hits:0,lives:3,combo:0,best:0,steps:0,tier:0,bossDue:false,bossCount:0,half:true,freeze:true,log:[]});
function start(selected){
 waitingForPlayers=false;mode=selected;duel=mode==='duel';closeDialog(false);unlockMusic();lost='';
 players=duel?[playerState(0),playerState(1)]:[playerState(0)];
 const seed=mode==='lan'?room.seed:Math.floor(Math.random()*4294967296);
 const deadline=performance.now()+modes[mode].seconds*1000;
 for(const p of players){
   p.expires=deadline;
   p.grade=duel?battleGrades[p.i]:grade;
   p.tier=p.grade-4;
   p.direct=alternate[duel?p.i:soloSeat];
   p.deck=newSource();
   if(duel||mode==='lan'){p.deck.side=duel?p.i:room.side;p.deck.seed=seed}
 }
 source=players[0].deck;turn=0;viewPlayer=0;
 tone('go');nextTurn();
 if(duel&&paired?.some(Boolean))document.body.classList.add('navMode');
 if(duel&&paired?.includes(null)&&connected.length)waitForPair();else showSeats()
}
function powerBar(p){
 const i=p.i;
 return '<div class="powerbar" id="bar'+i+'"><button id="hint'+i+'">'+icon('hint')+(p.direct?'R2 · ':'')+'Petunjuk</button><button id="half'+i+'" '+(p.half?'':'disabled')+'>50:50</button>'+(canFreeze()?'<button id="ice'+i+'" '+(p.freeze?'':'disabled')+'>'+icon('time')+'Beku 5 dtk</button>':'')+'</div>'
}
function shop(p){
 const i=p.i,v=p.q.visual.math;
 return '<div class="shop"><div class="price">🏪 '+rupiah(v.price)+' / '+v.item+'</div><div>Uangmu <b>'+rupiah(v.pay)+'</b></div><div class="basket"><button id="minus'+i+'" aria-label="Kurangi barang">−</button><span id="bag'+i+'"></span><button id="plus'+i+'" aria-label="Tambah barang">+</button></div><div id="bill'+i+'"></div></div>'
}
function shopCount(i,d){
 const p=players[i];
 if(!p||p.lock||modal||stage!=='ask'||!$('bag'+i))return;
 const v=p.q.visual.math;
 p.qty=Math.min(v.qty,Math.max(0,(p.qty||0)+d));
 $('bag'+i).textContent=p.qty+' / '+v.qty+' '+v.item;
 $('bill'+i).textContent='Belanja '+rupiah(p.qty*v.price);
 $('minus'+i).disabled=p.qty===0;$('plus'+i).disabled=p.qty===v.qty;
 if(d)tone('tick')
}
function pane(p){
 const i=p.i,o=p.q;
 const compact=!duel&&o.opts.every(a=>a.length<=14);
 const itemLabel=duel?'P'+(i+1)+' • Soal '+p.number:subject();
 const score='<div class="pscore">'+(duel?'<span class="layoutName" id="layout'+i+'"></span><span class="padSignal" id="input'+i+'"></span><strong id="seat'+i+'">'+itemLabel+'</strong>':'')+'<span id="combo'+i+'">'+(p.combo?'🔥 '+p.combo:'')+'</span>'+icon('star')+'<b id="pts'+i+'">'+p.score+'</b></div>';
 const title=o.boss?'👑 BOSS • 500 poin':duel?'Kelas '+p.grade+' • Soal '+p.number:levelNames[o.tier]+' • '+(10-p.hits%10)+' benar lagi ke Boss';
 const visual=o.type==='daily'&&o.lifeKind===0?shop(p):uniqueArt(o,'p'+i);
 return '<section class="lane lane'+i+(o.boss?' bossLane':'')+'" id="lane'+i+'"><div class="lane-top"><div class="turnname '+(o.boss?'boss':'')+'">'+title+'</div>'+(duel?'':journeyBadge())+score+'</div>'+
 '<div class="panel quiz"><div class="media" id="pic'+i+'">'+visual+'</div>'+
 '<div class="question"><div class="topic">'+courses[o.course][0]+(duel?'':' • Kelas '+p.grade)+' • '+o.title+'</div><h1>'+o.q+'</h1>'+
 '<div class="answers '+(compact?'compact':'long')+(o.course==='jawa'&&javaneseText(o.correct)?' jvAnswers':'')+'">'+o.opts.map((v,j)=>'<button class="answer" id="'+optId(i,j)+'"><b>'+letters[j]+'</b><span>'+(o.type==='mapgame'?'Pin '+letters[j]:v)+'</span>'+(p.direct?face(j):'')+'</button>').join('')+'</div></div></div>'+powerBar(p)+'</section>'
}
function showPins(p){
 const v=p.q.visual;if(!v.trio)return;
 const i=p.i,art=$('pic'+i);
 for(const node of art.querySelectorAll('g[data-answer]')){
   const j=Number(node.dataset.answer);
   node.onclick=()=>selectAnswer(i,j);node.style.cursor='pointer';
   node.setAttribute('aria-label','Pin '+letters[j]);node.setAttribute('role','button')
 }
}
function drawFor(p){
 source=p.deck;p.number=p.log.length+1;
 const q=questionForTurn(p,p.number,duel?players[1-p.i].q:null);
 p.q={...q,opts:[...q.opts],opened:0,timedOut:false,chosen:-1,hit:false,gain:0};
 turn=Math.max(turn,p.number);if(!p.i)baseQ=q;
 p.cursor=0;p.steering=false;p.hidden=[];p.lock=false;p.help=false;p.qty=0;
 openQuestionClock(p);
 if(q.boss)tone('boss')
}
function clockStrip(i){
 const duelLabel=duel?'<b>P'+(Number(i)+1)+'</b>':'';
 return '<div class="track" id="track'+i+'"><i id="fill'+i+'"></i></div><div class="counter" id="counter'+i+'">'+duelLabel+icon('time')+'<span id="time'+i+'"></span></div>'
}
function nextTurn(){
 for(const p of players)drawFor(p);
 scene('ask');
 const stop=circle('pause','pause','Jeda');
 const hud=duel?'<div class="duel-clock">'+clockStrip(0)+'</div>'+stop+'<div class="duel-clock">'+clockStrip(1)+'</div>':
   stop+'<span class="tag" id="roundtag">'+(mode==='lan'?'Lawan • '+room.rival:'Soal '+turn)+'</span>'+roundBadge(players[0])+clockStrip('');
 $('main').innerHTML='<div class="arena '+(duel?'split':'single')+'"><div class="hud">'+hud+'</div><div class="lanes">'+players.map(pane).join('')+'</div></div>';
 if(duel)$('main').insertAdjacentHTML('beforeend','<div id="pairNote" hidden role="status"></div>');
 on('pause',pause);
 for(const p of players)wire(p);
 renderClock();$('live').textContent=players.map(p=>p.q.q).join('. ')
}
function wire(p){
  const i=p.i;
  for(let j=0;j<answerIds.length;j++)on(optId(i,j),()=>selectAnswer(i,j));
  on('hint'+i,()=>power(i,'hint'));on('half'+i,()=>power(i,'half'));bind('ice'+i,()=>power(i,'ice'));
  if($('bag'+i)){on('plus'+i,()=>shopCount(i,1));on('minus'+i,()=>shopCount(i,-1));shopCount(i,0)}
  showPins(p);updateCursor(p)
}
function advanceDuel(p){
 drawFor(p);syncJourney();$('lane'+p.i).outerHTML=pane(p);wire(p);showSeats();
 $('live').textContent='Pemain '+(p.i+1)+'. '+p.q.q
}
function renderClock(){
 const t=waitingForPlayers?waitingSince:performance.now();
 for(const p of players){
  const i=duel?p.i:'',r=remainAt(t,p),frozen=t<p.iceUntil&&r>0;
  const urgent=r<=(mode==='survival'?5000:10000)&&!frozen;
  $('counter'+i).classList.toggle('urgent',urgent);
  $('counter'+i).classList.toggle('cold',frozen);
  $('track'+i).classList.toggle('urgent',urgent);
  const stamp=(frozen?'❄ '+Math.ceil((p.iceUntil-t)/1000)+' • ':'')+padTime(Math.round(r));
  if($('time'+i).textContent!==stamp)$('time'+i).textContent=stamp;
  if(mode==='survival'&&$('lives').dataset.count!==String(p.lives)){
    $('lives').dataset.count=p.lives;
    [...$('lives').children].forEach((heart,j)=>heart.classList.toggle('empty',j>=p.lives));
    $('lives').setAttribute('aria-label',p.lives+' nyawa tersisa')
  }
  $('fill'+i).style.width=Math.min(100,100*r/(modes[mode].seconds*1000))+'%'
 }
}
function endLane(p){
 if(p.finished)return;
 if(!p.lock)applyScore(p);
 p.finished=p.lock=true;
 $('lane'+p.i).innerHTML='<div class="panel finished">'+icon('star')+'<h2>Waktu P'+(p.i+1)+' habis!</h2><strong>'+p.score+' poin</strong><p>'+p.hits+' jawaban benar</p><p>Yuk, tunggu temanmu selesai.</p></div>';
 if(players.every(v=>v.finished))finish()
}
function timeIsUp(p,t){
 if(remainAt(t,p)>0)return false;
 if(mode==='survival'){
   if(!p.lock){
     p.lock=true;p.q.chosen=-1;p.q.timedOut=true;p.q.elapsed=t-p.q.opened;
     applyScore(p);tone('no');
     if(!p.lives)finish();else nextTurn()
   }
 }else if(duel)endLane(p);else finish(true);
 return true
}
function updateCursor(p){
 for(let j=0;j<answerIds.length;j++)opt(p.i,j).classList.toggle('marked',(!p.direct||p.steering)&&!p.lock&&j===p.cursor);
 for(const node of $('pic'+p.i).querySelectorAll('g[data-answer]')){
  const j=Number(node.dataset.answer);node.classList.toggle('targetPin',(!p.direct||p.steering)&&!p.lock&&j===p.cursor);
  node.style.opacity=p.hidden.includes(j)?'.16':'1'
 }
}
function stepCursor(p,d,vertical){
 if(p.lock)return;
 const lane=$('lane'+p.i),list=answerIds.map(j=>opt(p.i,j));
 const grid=lane.querySelector('.compact')&&list[0].offsetTop===list[1].offsetTop;
 let next=p.cursor;
 if(grid&&!p.hidden.length){
  const enabled=list.filter(b=>!b.disabled);
  const target=neighbor(enabled,list[p.cursor],d,vertical);
  if(target)next=list.indexOf(target)
 }else{
  for(let j=p.cursor+d;j>=0&&j<list.length;j+=d){
   if(!list[j].disabled){next=j;break}
  }
 }
 if(next===p.cursor)return;
 // Direct mode still permits selecting with the stick for this question.
 if(p.direct){
  p.steering=true;lane.classList.add('steering');showSeats()
 }
 p.cursor=next;updateCursor(p)
}
function power(i,k){
 const p=players[i];if(!p||stage!=='ask'||modal||p.lock)return;
 const t=waitingForPlayers?waitingSince:performance.now();if(timeIsUp(p,t))return;
 if(k==='half'&&p.half){
  const right=p.q.opts.indexOf(p.q.correct);
  p.hidden=shuffle(answerIds.filter(j=>j!==right)).slice(0,2);
  for(const j of p.hidden){opt(i,j).disabled=true;opt(i,j).classList.add('eliminated')}
  if(p.hidden.includes(p.cursor))p.cursor=answerIds.find(j=>!p.hidden.includes(j));
  updateCursor(p);p.half=false;$('half'+i).disabled=true
 }else if(k==='ice'&&p.freeze&&canFreeze()&&t>=p.iceUntil){
  p.freeze=false;p.iceUntil=t+5000;p.expires+=5000;$('ice'+i).disabled=true;renderClock()
 }else if(k==='hint'){
  const box=$('lane'+i),old=box.querySelector('.hinttext');
  if(old){old.remove();return}
  box.insertAdjacentHTML('beforeend','<button class="hinttext">'+icon('hint')+'<span>'+p.q.clue+'</span>'+icon('close')+'</button>');
  const tip=box.querySelector('.hinttext');tip.onclick=()=>tip.remove();$('live').textContent=p.q.clue;p.help=true
 }else return;
 tone('hint')
}
function choose(i,j){
 const p=players[i];if(stage!=='ask'||modal||!p||p.lock||p.hidden.includes(j)||!(j>=0&&j<answerIds.length))return;
 beginClock();
 const now=performance.now();if(timeIsUp(p,now))return;
 lockAnswer(p,j,now)
}
function lockAnswer(p,j,now){
 const i=p.i;
 $('lane'+i).querySelector('.teacherChoice')?.classList.remove('teacherChoice');
 p.lock=true;p.q.chosen=j;p.q.timedOut=j<0;p.q.elapsed=now-p.q.opened;
 if(j>=0)p.cursor=j;
 updateCursor(p);
 $('lane'+i).querySelector('.hinttext')?.remove();
 for(let n=0;n<answerIds.length;n++)opt(i,n).disabled=true;
 if(mode==='survival'||challenge())p.balance=remainAt(now,p);
 settle(p)
}
function applyScore(p){
 const o=p.q;
 p.log.push(o);o.hit=o.chosen===o.opts.indexOf(o.correct);o.usedHint=p.help;
 if(o.chosen<0&&!o.timedOut)return;
 if(o.hit){
   p.hits++;p.combo++;p.best=Math.max(p.best,p.combo);
   if(p.hits%10===0)p.bossDue=true;
   if(o.boss)p.bossCount++;
   o.bonus=p.combo%5===0?250:0;o.gain=(o.boss?500:100)+o.bonus;
   p.score+=o.gain;
   if(++p.steps>=3){p.tier=Math.min(2,p.tier+1);p.steps=0}
 }else{
   p.combo=0;p.steps=0;p.tier=Math.max(0,p.tier-1);
   if(mode==='survival')p.lives--
 }
 const delta=o.hit?1000:-3000;
 if(challenge())p.balance=Math.max(0,p.balance+delta);
 else if(duel)p.expires+=delta
}
function settle(p){
 applyScore(p);
 p.due=performance.now()+(duel?(p.q.hit?340:510):850);
 if(!duel){scene('feedback');feedbackDue=p.due}
    const o=p.q,i=p.i,j=o.chosen,good=o.opts.indexOf(o.correct),b=opt(i,j);
   $('lane'+i).classList.remove('sealed');
   if(b){b.classList.add(o.hit?'good':'bad','pulse');b.innerHTML+=icon(o.hit?'ok':'close')}
   if(!o.hit){const c=opt(i,good);c.classList.add('reveal');c.innerHTML+=icon('ok')}
   $('pts'+i).textContent=p.score;$('combo'+i).textContent=p.combo?'🔥 '+p.combo:'';
   const word=o.hit?(o.bonus?'Combo! ':o.boss?'Boss kalah! ':'Benar! ')+'+'+o.gain:(o.timedOut?'Waktu habis':'Salah')+' • '+letters[good]+' benar';
   const delta=challenge()||duel?(o.hit?' • +1 dtk':' • −3 dtk'):mode==='survival'&&!o.hit?' • −1 nyawa':'';
   $('bar'+i).innerHTML='<span class="'+(o.hit?'yes':'no')+'">'+icon(o.hit?'ok':'close')+word+delta+'</span>';
   for(const pin of $('pic'+i).querySelectorAll('g[data-answer]'))pin.classList.toggle('solved',+pin.dataset.answer===good)
 if(mode==='lan')lanSend('score',p.score);
 tone(o.hit?(o.bonus||o.boss?'end':'ok'):'no');
 renderClock();$('live').textContent=$('bar'+i).textContent
}
function refresh(){
 if(mode==='lan'&&modal==='netLeave'&&!remainAt(performance.now())){finish(true);return}
 if(waitingForPlayers||modal||!['ask','feedback'].includes(stage))return;
 renderClock();
 const now=performance.now(),over=!remainAt(now);
 if(duel){
   for(const p of players){
    if(p.finished||p.lock&&now<p.due)continue;
    if(!timeIsUp(p,now)&&p.lock)advanceDuel(p)
   }
 }else if(mode==='lan'&&over)finish(true);
 else if(stage==='feedback'){
    if(now>=feedbackDue){
      if(mode==='survival'?players[0].lives===0:over)finish(true);
      else nextTurn()
    }
 }else if(over)timeIsUp(players[0],now)
}
function finish(timeout=false){
 if(!['ask','feedback'].includes(stage))return;
 waitingForPlayers=false;closeDialog(false);
 if(timeout)for(const p of players)if(!p.lock)applyScore(p);
 if(mode==='lan'){lanEnd(timeout);return}
 scene('done');showReport(0);if(players.some(p=>p.hits>0))cheer();else tone('end')
}
