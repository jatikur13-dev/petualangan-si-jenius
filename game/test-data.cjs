const fs=require('fs'),vm=require('vm'),assert=require('assert');
const read=x=>fs.readFileSync(x,'utf8');
const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),rawLessons:read('pelajaran.txt'),console,assert};
vm.runInNewContext(['bank.js','matematika.js','gambar.js','hasil.js','materi.js','nilai.js','menu.js','main.js'].map(read).join('\n')+`
let numChecks=0;
function check(q){
 assert(q.opts.length===5&&q.opts.every(x=>x&&typeof x==='string')&&new Set(q.opts).size===5&&q.opts.includes(q.correct),[q.type,q.q,q.correct,q.opts]);
 assert(q.hints.length>=2&&q.explain.length>=2);
 q.reason=q.reasonText||q.explain[0];
 const txt=q.explanation||(q.grade?explainMath(q):explainGeo(q));
 assert(txt.length>=2&&!/undefined|NaN/.test(txt.join(' ')),[q.type,q.q,txt]);numChecks++
}
for(const k in pools){
 console.log(k,pools[k].length);
 for(const row of pools[k])for(let tier=0;tier<3;tier++){
   let q=wordPuzzle(row,tier);q.tier=tier;check(q);check(retryQuestion(q))
 }
}
for(let kind=0;kind<3;kind++)for(let i=0;i<100;i++)for(let t=0;t<3;t++){
 const o=mathLife(kind,i,t);check(o);
 const v=o.visual.math;
 assert(o.correct===(kind===0?rupiah(v.pay-v.qty*v.price):kind===1?hourText(v.m+v.dt):num(v.b-v.a)+' cm'));
}
for(let c of cities)for(let t=0;t<3;t++){
 const q=mapPuzzle(c,t);check(q);assert(q.visual.trio.length===5&&q.opts.includes(c.name));
}
for(const k of mainKeys.concat('mix')){
 course=k;source=newSource();players=[playerState(0)];let drawn=[];
 for(turn=1;turn<=240;turn++){
  players[0].tier=turn%3;
  const q=questionForTurn();drawn.push(q.course);check(q);check(retryQuestion(q));
 }
 if(k==='mix')for(let n=0;n<231;n+=7)assert(new Set(drawn.slice(n,n+7)).size===7)
}
console.log('PASS content checks',numChecks);
`,ctx);
