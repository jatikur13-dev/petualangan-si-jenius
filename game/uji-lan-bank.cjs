const fs=require('fs'),vm=require('vm'),assert=require('assert'),read=x=>fs.readFileSync(x,'utf8');
function device(side){
 const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),rawLessons:read('pelajaran.txt'),console,assert,performance,side};
 vm.runInNewContext(['bank.js','matematika.js','gambar.js','hasil.js','materi.js','nilai.js','menu.js','main.js'].map(read).join('\n')+`
function tone(){}
this.paths=Object.keys(courses);
this.deal=(path,seed,g)=>{
  course=path==='daily'?'math':path==='map'?'geo':path;
  mode='lan';duel=false;trackMode=['daily','map'].includes(path)?path:'';
  grade=g;players=[playerState(0)];const p=players[0];
  p.deck={...newSource(),side,seed};
  const hand=[];
  for(let i=0;i<120;i++){
    drawFor(p);let q=p.q;
    hand.push(q.course+'#'+q.id);
    let a=q.visual;
    hand.push(JSON.stringify([q.q,a.card?.prompt,a.photo,a.math,a.pin?.i,a.trio?.map(t=>t.i).sort(),a.route?.map(t=>t.i),a.a?.i,a.b?.i,a.hour,a.cm,a.step]));
    q.chosen=(q.opts.indexOf(q.correct)+(Math.random()<.23?1:0))%4;
    applyScore(p);
    if(!q.hit&&!q.retry)p.deck.retry.push({due:p.number+3,q});
  }
  return hand;
};
`,ctx);
 return ctx
}
const a=device(0),b=device(1);
let draws=0;
for(const name of [...a.paths,'map','daily']){
 for(let n=1;n<=10;n++){
  const seed=Math.floor(Math.random()*2147483647);
  const [host,guest]=[a,b].map(m=>m.deal(name,seed,4+n%3));
  const prior=new Set(host);
  assert(!guest.some(q=>prior.has(q)),name);
  draws+=(host.length+guest.length)/2;
 }
}
console.log('Two independent game instances PASS',draws,'draws in 100 LAN rounds');

