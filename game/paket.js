// A card is identified by the learning task and its data, never by answer order.
// Build compact indexes only for the selected subject. No scores are persisted.
const classSize=5000;
const catalogues=new Map(),soloBags=new Map(),recency=new Map();
function indexRandom(n){
 let a=n>>>0;
 return ()=>{a=(Math.imul(a,1664525)+1013904223)>>>0;return a/4294967296}
}
function keyHash(s,seed=0){
 let h=seed>>>0;
 for(let j=0;j<s.length;j++)h=Math.imul(h^s.charCodeAt(j),16777619)>>>0;
 h^=h>>>16;h=Math.imul(h,0x7feb352d);h^=h>>>15;
 return h>>>0
}
function chooseSet(a,n){
 const result=[];
 function visit(start,s){
  if(s.length===n){result.push(s);return}
  for(let i=start;i<=a.length-(n-s.length);i++)visit(i+1,s.concat([a[i]]))
 }
 visit(0,[]);return result
}
function prepared(k,title,prompt,text,answers,hint,detail,visual){
 const notes=Array.isArray(detail)?detail:[detail,'Jawaban yang tepat adalah '+answers[0]+'.'];
 const hints=Array.isArray(hint)?hint:[hint,'Baca lagi bagian yang ditanyakan sebelum memilih.'];
 const item=qa(title,[text],answers,hints,notes,visual||{card:{prompt,k}});
 return {...item,course:k,skill:title,type:'study',explanation:notes,reasonText:notes.join(' ')}
}
function numeral(k,title,prompt,question,n,unit,hint,why,step=1,format=num,near=[]){
 const fmt=v=>format(v)+unit;
 const opts=[...new Set([n,...near,...shuffle([1,-1,2,-2,3,-3,4,-4]).map(d=>n+d*step)].filter(x=>x>=0).map(fmt))];
 return prepared(k,title,prompt,question,opts.slice(0,4),hint,[why,'Jadi, jawabannya '+fmt(n)+'.'])
}
function indexedLines(lines){return lines.map((v,i)=>(i+1)+'. '+v).join('\n')}
function matchTask(t,kind,items,rotation){
 const {k,title,label,hint,terms}=t;
 const rows=shuffle(items,indexRandom(rotation)),names=rows.map(r=>r.term);
 const diets={Herbivor:'pemakan tumbuhan',Karnivor:'pemakan hewan',Omnivor:'pemakan tumbuhan dan hewan'};
 const details=rows.map(r=>r.cue+' → '+r.term+(diets[r.term]?' ('+diets[r.term]+')':'')+'.');
 const prompt=indexedLines(rows.map(r=>r.cue));
 let text,options;
 if(kind==='single'){
   text='Pilih '+label+' yang tepat.';
   const a=rows[0];
   options=[a.term,...shuffle(terms.filter(v=>v!==a.term)).slice(0,3)];
   return prepared(k,title,a.cue,text,options,hint,[details[0],hint])
 }
 if(title==='Bentuk baku'){
   const masks=rows.length===2?[0,1,2,3]:[0,1,2,4];
   const spellings=masks.map(m=>rows.map((r,j)=>m&(1<<j)?r.cue:r.term.toLowerCase()).join(' • '));
   return prepared(k,title,prompt,'Pilih baris yang semua katanya sudah diperbaiki sesuai ejaan baku.',spellings,hint,details)
 }
 if(kind==='pair'){
   const [a,b]=names;
   const others=shuffle(terms.filter(v=>v!==a&&v!==b));
   const c=others[0],d=others[1]||c;
   options=shuffle([0,1])[0]&&others.length>1?[[a,b],[c,b],[a,d],[c,d]]:[[a,b],[b,a],[a,c],[c,b]];
   options=options.map(r=>r.join(' • '));
   text=title==='Jenis makanan hewan'?'Berdasarkan makanannya, apa kelompok hewan 1 dan 2 secara berurutan?':'Apa urutan '+label+' untuk nomor 1 dan 2?'
 }else if(kind==='group'){
   const target=names.find(n=>names.indexOf(n)!==names.lastIndexOf(n));
   const yes=[],no=[];
   names.forEach((n,i)=>(target===n?yes:no).push(i+1));
   text='Pilih dua nomor yang cocok dengan “'+target+'”.';
   const [a,b]=yes,[c,d]=shuffle(no);
   options=[[a,b],[a,c],[b,d],[c,d]].map(pair=>pair.sort((x,y)=>x-y).join(' dan '))
 }else{
   const orders=[[0,1,2],[1,0,2],[2,1,0],[0,2,1],[1,2,0],[2,0,1]];
   if(kind==='order'){
     text='Bagaimana urutan '+label+' dari nomor 1 sampai 3?';
     options=[orders[0],...shuffle(orders.slice(1)).slice(0,3)].map(order=>order.map(i=>names[i]).join(' • '))
   }else{
     const goal=orders[rotation%6];
     text='Mana urutan nomor untuk '+goal.map(i=>names[i]).join(', ')+'?';
     options=[goal,...shuffle(orders.filter(v=>v!==goal)).slice(0,3)].map(order=>order.map(i=>i+1).join(' – '))
   }
 }
 return prepared(k,title,prompt,text,options,[hint,'Cocokkan satu per satu, mulai dari yang kamu kenal.'],details)
}
function themedSets(k,g){
 const byKind={single:[],pair:[],group:[],order:[],sequence:[]};
 for(const [ti,t] of themes[k].entries()){
  const rows=t.examples.map((r,i)=>({...r,i}));
  function add(kind,items){
    const token=k+'/'+ti+'/'+items.map(r=>r.i).join('.');
    const rotation=keyHash(token);
    byKind[kind].push({id:token,topic:t.title,kind,cues:items.map(r=>r.cue),make:()=>matchTask(t,kind,items,rotation)})
  }
  if(t.terms.length>=4&&t.title!=='Bentuk baku')for(const row of rows)add('single',[row]);
  for(const pair of chooseSet(rows,2)){
    if(pair[0].term===pair[1].term)continue;
    add('pair',pair)
  }
  for(const trio of chooseSet(rows,3)){
   if(new Set(trio.map(r=>r.term)).size!==3||trio.reduce((n,r)=>n+r.cue.length,0)>101)continue;
   const token=keyHash(k+'-'+ti+'-'+trio.map(r=>r.i).join('.'));
   if(t.title==='Bentuk baku'||token%5<2&&trio.reduce((n,r)=>n+r.term.length,0)<=40)add('order',trio);
   else add('sequence',trio)
  }
  // Two examples of one concept and two related, distinct distractors.
  for(const term of t.terms){
    const same=rows.filter(r=>r.term===term),rest=rows.filter(r=>r.term!==term);
    const diff=chooseSet(rest,2).filter(([a,b])=>a.term!==b.term);
    for(const pair of chooseSet(same,2)){
      const seed=keyHash(t.title+pair[0].cue+pair[1].cue);
      for(const two of shuffle(diff,indexRandom(seed)).slice(0,10)){
        const all=pair.concat(two).sort((a,b)=>a.i-b.i);
        if(all.reduce((n,r)=>n+r.cue.length,0)<=92)add('group',all)
      }
    }
  }
 }
 return byKind
}
function registerPack(k,g){
 if(k==='jawa')return pepakPack(g);
 const items=[],used=new Set();
 function put(id,topic,kind,make,cues=[]){
  if(used.has(id))throw Error('ID soal ganda '+id);
  used.add(id);items.push({id,topic,kind,make,cues})
 }
 function series(tag,topic,count,make){
  for(let i=0;i<count;i++)put(k+'/'+tag+'/'+i,topic,tag,()=>make(i))
 }
 if(k==='math')mathSet(g,series);
 else if(k==='geo')geographySet(g,series);
 else if(k==='map')mapSet(g,series);
 else if(k==='daily')dailySet(g,series);
 else{
   appliedSet(k,g,series);
   const all=themedSets(k,g);
   const mix=({4:[1,50,30,15,5],5:[1,35,28,21,16],6:[1,23,25,24,28]})[g];
   const remaining=classSize-items.length-all.single.length;
   let extra=0;
   for(const [idx,kind] of Object.keys(all).entries()){
     const ranked=shuffle(all[kind],indexRandom(keyHash(k+kind)));
     const n=idx===0?ranked.length:idx===4?classSize-items.length:Math.floor(remaining*mix[idx]/100)+extra;
     const total=ranked.length;
     const start=Math.floor((g-4)*total/3);
     const size=Math.min(total,n);
     for(let i=0;i<size;i++){
       const a=ranked[(start+i)%total];put(a.id,a.topic,kind,a.make,a.cues)
     }
     extra=n-size
   }
 }
 if(items.length!==classSize)throw Error('Ukuran bank '+k+' '+g+' = '+items.length);
 return items
}
function classPack(k,g){
 const key=k+g;
 if(!catalogues.has(key))catalogues.set(key,registerPack(k,g));
 return catalogues.get(key)
}
function drawClassCard(k,g,level){
 const chapter=k==='jawa'&&course==='jawa'&&mode!=='lan'?pepakChoice:0;
 const key=k+g+(chapter?'/'+chapter:''),duo=source.side!=null;
 const bags=duo?(source.classBags??=new Map()):soloBags;
 const history=recency.get(k+g)||{topics:[],cues:[],last:new Set()};
 recency.set(k+g,history);
 let pile=bags.get(key);
 if(!pile?.length){
   let list=classPack(k,g);
   if(chapter)list=list.filter(a=>a.chapter===chapter);
   if(duo)list=list.filter(r=>keyHash(r.id,source.seed)%2===source.side);
   pile=shuffle(list);bags.set(key,pile)
 }
 let best=pile.length-1,top=-1;
 // Keep nearby questions varied without silently discarding any cards.
 for(let i=pile.length-1;i>=Math.max(0,pile.length-50);i--){
   const r=pile[i],deeper=['order','sequence','group'].includes(r.kind);
   const score=(history.last.has(r.id)?0:16)+(history.topics.includes(r.topic)?0:6)+(r.cues.some(c=>history.cues.includes(c))?0:3)+
     (level===1||(level===2)===deeper?1:0);
   if(score>top){top=score;best=i}
   if(score===26)break
 }
 const chosen=pile[best];
 pile[best]=pile[pile.length-1];pile.pop();
 history.last.add(chosen.id);
 if(history.last.size>800)history.last.delete(history.last.values().next().value);
 history.cues.push(...chosen.cues);history.cues=history.cues.slice(-48);
 history.topics.push(chosen.topic);
 if(history.topics.length>3)history.topics.shift();
 const q=chosen.make();
 q.id=chosen.id;q.schoolGrade=g;q.chapter=chosen.chapter;
 if(q.course==='math')q.grade=g;
 q.kind=chosen.kind;
 return q
}
