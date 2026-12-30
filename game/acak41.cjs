const fs=require('fs'),vm=require('vm'),assert=require('assert'),read=x=>fs.readFileSync(x,'utf8');
const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),rawLessons:read('pelajaran.txt'),console,assert,performance};
vm.runInNewContext(['bank.js','matematika.js','gambar.js','hasil.js','materi.js','tema.js','paket.js','terapan.js','aksara.js','pepak.js','nilai.js','menu.js','main.js'].map(read).join('\n')+`
function tone(){}
function sig(o){
 let a=o.visual;
 return JSON.stringify([o.q,a.card?.prompt,a.photo,a.math,a.pin?.i,a.trio?.map(t=>t.i).sort(),a.route?.map(t=>t.i),a.a?.i,a.b?.i,a.hour,a.cm,a.step])
}
let total=0,collisions={},counts={};
duel=true;mode='duel';
for(let path of [...Object.keys(courses),'daily','map']){
 course=path==='daily'?'math':path==='map'?'geo':path;
 trackMode=['daily','map'].includes(path)?path:'';
 for(let r=1;r<=9;r++){
   grade=4+(r%3);players=[playerState(0),playerState(1)];let used=[new Set(),new Set()],keys=[new Set(),new Set()];
   players.forEach(p=>{
     p.grade=4+(p.i?(r-1)%3:Math.floor((r-1)/3));
     p.deck={...newSource(),side:p.i,seed:29771*r}
   });
   for(let n=0;n<210;n++){
     let i=n===0?0:n<4?1:Math.random()<.53?1:0,p=players[i],other=players[1-i];
     drawFor(p);let q=p.q;
     if(other.q)assert(q.opts.indexOf(q.correct)!==other.q.opts.indexOf(other.q.correct));
     assert(!keys[1-i].has(q.course+'#'+q.id),q.course+' '+q.id);
     keys[i].add(q.course+'#'+q.id);
     if(used[1-i].has(sig(q))){
       if(!collisions[path])console.log('duplicate',path,q.q,JSON.stringify(q.visual).slice(0,120));
       collisions[path]=(collisions[path]||0)+1;
     }
     used[i].add(sig(q));
     q.chosen=(q.opts.indexOf(q.correct)+(Math.random()<.25?1:0))%4;
     applyScore(p);
     total++;
   }
 }
 counts[path]=true;
}
console.log('Across',Object.keys(counts).length,'paths',total,'draws checked, identical prompts and art',JSON.stringify(collisions));
assert(!Object.keys(collisions).length);
`,ctx);
function fail(){}
