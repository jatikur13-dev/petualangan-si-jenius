const fs=require('fs'),assert=require('assert'),vm=require('vm');
const ctx={rawCities:fs.readFileSync('wilayah.txt','utf8'),rawPhotos:fs.readFileSync('foto.txt','utf8'),rawNature:fs.readFileSync('alam.txt','utf8'),console,assert};
vm.runInNewContext(['bank.js','matematika.js','gambar.js','hasil.js'].map(n=>fs.readFileSync(n,'utf8')).join('\n')+`
let count=0;
function check(o) {
 o.reason=pick(o.explain);
 const words=o.grade?explainMath(o):explainGeo(o);
 assert(words.length>=2&&words.every(t=>t&&typeof t==='string'&&!/undefined|NaN|Infinity|object Object/.test(t)),[o.type,o.q,words].join(' '));
 if(o.grade)assert(words.join(' ').includes(o.correct),[o.type,o.correct,words].join(' '));
 count++;
}
for (const r of bank) check({...r.make(),type:r.type,subject:r.subject});
for(let g=4;g<=6;g++)for(let t=0;t<10;t++)for(let i=0;i<100;i++)check(makeMath(g,t,i));
console.log('Uji penjelasan',count,'PASS');
`,ctx)
