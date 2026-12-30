const fs=require('fs'),vm=require('vm'),assert=require('assert');
const read=x=>fs.readFileSync(x,'utf8');
const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),console,assert};
const modules=['bank','matematika','gambar','hasil','materi','tema','paket','terapan','aksara','pepak','nilai','menu','main'];
vm.runInNewContext(modules.map(s=>read(s+'.js')).join('\n')+'\n('+audit.toString()+')()',ctx);
function audit(){
 let count=0,failures=0;
 const related=Object.values(themes).flat();
 for(const k of mainKeys.concat('map','daily')){
   const counts=[],shared=new Map();
   for(const g of [4,5,6]){
    const bag=classPack(k,g),seen=new Map(),ids=new Set();
    assert.strictEqual(bag.length,5000);
    let dup=0;
    for(const a of bag){
     const q=a.make(),v=q.visual;
     assert(!ids.has(a.id));ids.add(a.id);
     const art=[v.card?.prompt,v.photo,v.math,v.pin?.i,v.trio?.map(c=>c.i).sort(),v.route?.map(c=>c.i),v.a?.i,v.b?.i,v.hour,v.cm,v.step];
     const sig=JSON.stringify([q.q,...art]);
     if(seen.has(sig)){
       if(!dup++)console.log('Ganda',k,g,seen.get(sig),a.id,sig.slice(0,165))
     }
     seen.set(sig,a.id);
     // Shared content must always be assigned to the same side, even
     // when the two players request different grades on separate devices.
     const prior=shared.get(sig);
     if(prior&&prior!==a.id){
       if(dup++<3)console.log('Lintas kelas',g,prior,a.id,sig.slice(0,110))
     }
     shared.set(sig,a.id);
     const tag=g+' '+a.id;
     assert(q.opts.length===4&&new Set(q.opts).size===4&&q.opts.every(x=>typeof x==='string'&&x.trim())&&q.opts.includes(q.correct),tag+' '+q.opts);
     q.reason=q.reasonText||q.explain[0];
     const why=q.explanation||(q.grade?explainMath(q):explainGeo(q));
     assert(why.length>=2&&q.hints.length>=2&&!/undefined|NaN|null/.test([q.q,q.opts,v.card?.prompt,q.hints,why].join(' ')),tag+' '+why);
     if(q.title==='Bentuk baku'){
       const t=related.find(t=>t.title===q.title);
       const valid=q.opts.filter(v=>v.split(' • ').every(part=>t.terms.some(word=>word.toLowerCase()===part)));
       assert.deepStrictEqual(valid,[q.correct])
     }else if(['pair','single','order'].includes(a.kind)){
       const t=related.find(t=>t.title===q.title&&t.k===k);
       for(const opt of q.opts)assert(opt.split(' • ').every(part=>t.terms.includes(part)),tag+' '+opt)
     }
     count++
    }
    failures+=dup;counts.push(seen.size)
   }
   console.log(k,counts.join(' / '))
 }
 assert.strictEqual(failures,0);
 for(const g of [4,5,6]){
   const seen=new Set();
   course='ipa';trackMode='';players=[{grade:g,tier:g-4}];
   for(let i=0;i<5000;i++){
     if(i%7===0)source=newSource();
     const q=questionForTurn();
     assert(!seen.has(q.id));seen.add(q.id)
   }
   assert(seen.has(questionForTurn().id))
 }
 console.log('PASS',count,'cards, all grades. IPA full cycles and restart PASS');
}
