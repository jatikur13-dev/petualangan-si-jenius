const fs=require('fs'),vm=require('vm'),assert=require('assert');
const read=x=>fs.readFileSync(x,'utf8');
const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),rawLessons:read('pelajaran.txt'),console,assert};
vm.runInNewContext(['bank.js','matematika.js','gambar.js','hasil.js','materi.js','tema.js','paket.js','terapan.js','aksara.js','pepak.js','nilai.js','menu.js','main.js'].map(read).join('\n')+`
let numChecks=0;
function check(q){
 assert(q.opts.length===4&&q.opts.every(x=>x&&typeof x==='string')&&new Set(q.opts).size===4&&q.opts.includes(q.correct),[q.type,q.q,q.correct,q.opts]);
 assert(q.hints.length>=2&&q.explain.length>=2);
 q.reason=q.reasonText||q.explain[0];
 const txt=q.explanation||(q.grade?explainMath(q):explainGeo(q));
 assert(txt.length>=2&&!/undefined|NaN/.test(txt.join(' ')),[q.type,q.q,txt]);numChecks++
}
for(const [k,set] of Object.entries(themes))for(const t of set){
 for(const r of t.examples)if(t.terms.length>=4&&t.title!=='Bentuk baku'){
   const q=matchTask(t,'single',[r],0);check(q);
   assert(q.opts.every(v=>t.terms.includes(v))&&q.correct===r.term)
 }
}
for(let kind=0;kind<3;kind++)for(let i=0;i<100;i++)for(let t=0;t<3;t++){
 const o=mathLife(kind,i,t);check(o);
 const v=o.visual.math;
 assert(o.correct===(kind===0?rupiah(v.pay-v.qty*v.price):kind===1?hourText(v.m+v.dt):num(v.b-v.a)+' cm'));
}
for(let c of cities)for(let t=0;t<3;t++){
 const set=mapSets().findIndex(a=>a.includes(c));const q=mapQuiz(t+4,set);check(q);assert(q.visual.trio.length===4&&q.opts.includes(c.name));
}
for(const k of mainKeys.concat('mix')){
 course=k;source=newSource();players=[playerState(0)];let drawn=[];
 for(turn=1;turn<=240;turn++){
  players[0].tier=turn%3;
  const q=questionForTurn();drawn.push(q.course);check(q);
 }
 if(k==='mix')for(let n=0;n+mainKeys.length<=drawn.length;n+=mainKeys.length)assert(new Set(drawn.slice(n,n+mainKeys.length)).size===mainKeys.length)
}
console.log('PASS content checks',numChecks);
`,ctx);
