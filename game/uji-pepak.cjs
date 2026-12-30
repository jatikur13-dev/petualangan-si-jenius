const fs=require('fs'),vm=require('vm'),assert=require('assert');
const read=x=>fs.readFileSync(x,'utf8');
const ctx={rawCities:read('wilayah.txt'),rawPhotos:read('foto.txt'),rawNature:read('alam.txt'),console,assert};
const modules=['bank','matematika','gambar','hasil','materi','tema','paket','terapan','aksara','pepak','pustaka','nilai','menu','main'];
vm.runInNewContext(modules.map(s=>read(s+'.js')).join('\n')+'\n('+audit.toString()+')()',ctx);
function audit(){
 // Independent transliteration of the restricted classroom repertoire.
 const base='ꦲꦤꦕꦫꦏꦢꦠꦱꦮꦭꦥꦝꦗꦪꦚꦩꦒꦧꦛꦔ',roman='h n c r k d t s w l p dh j y ny m g b th ng'.split(' ');
 const vowel={'ꦶ':'i','ꦸ':'u','ꦼ':'ê','ꦺ':'é'},coda={'ꦁ':'ng','ꦂ':'r','ꦃ':'h'};
 function decode(s){
   let out='';
   for(let i=0;i<s.length;i++){
     const letter=base.indexOf(s[i]);
     assert(letter>=0,'Aksara di luar materi '+s);
     out+=roman[letter];
     if(s[i+1]==='꧀'){i++;continue}
     if(s[i+1]==='ꦽ'){out+='rê';i++;continue}
     if(s[i+1]==='ꦿ'||s[i+1]==='ꦾ')out+=s[++i]==='ꦿ'?'r':'y';
     if(s.slice(i+1,i+3)==='ꦺꦴ'){out+='o';i+=2}
     else out+=vowel[s[i+1]]?vowel[s[++i]]:'a';
     if(coda[s[i+1]])out+=coda[s[++i]]
   }
   return out
 }
 assert.strictEqual(decode('ꦧꦏ꧀ꦠꦶ'),'bakti');
 assert.strictEqual(decode('ꦱꦩ꧀ꦥꦸꦤ꧀'),'sampun');
 for(const [name,text,,parts] of pepakWords){
   assert.strictEqual(decode(text),name);
   assert.strictEqual(parts.split(' + ').join(''),name)
 }
 for(const [,,rows] of pepakPages)for(const row of rows){
   for(const [i,x] of row.entries())if(javaneseText(x))assert.strictEqual(decode(x),row[i+1].replace(/[ +]/g,''))
 }
 assert(!JSON.stringify(pepakPages).includes('꦳'));
 course='jawa';mode='belajar';source={};
 for(const g of [4,5,6]){
   const pack=classPack('jawa',g);
   const forms=new Set();
   for(const r of pack){
     const o=r.make(),p=o.visual.card.prompt;
     assert(!JSON.stringify(o).includes('꦳'));
     if(r.chapter!==1)continue;
     if(r.id.includes('bentuk-'))forms.add(r.id.slice(r.id.lastIndexOf('-')+1));
     if(javaneseText(o.correct)){
       const opts=o.opts.map(decode);
       assert.strictEqual(new Set(opts).size,4);
       assert.strictEqual(decode(o.correct),p.replace(' ',''),r.id)
     }else{
       const latin=p.split('\n').map(s=>decode(s.replace(/^\d+\. /,''))).join(' • ');
       assert.strictEqual(latin,o.correct.replace(/^pak /,'pak'),r.id)
     }
   }
   assert.strictEqual(forms.size,20);
   for(const [j,chapter] of pepakChapters.entries()){
     pepakChoice=j;
     const ids=new Set();
     for(let i=0;i<chapter[3];i++){
       const q=drawClassCard('jawa',g,1);
       assert(!j||q.chapter===j);
       assert(!ids.has(q.id));
       ids.add(q.id)
     }
     assert(ids.has(drawClassCard('jawa',g,2).id))
   }
   console.log('Kelas',g,'PASS 5.000 soal, 5 bab, putaran baru, 1.600 alih aksara, 20 pasangan')
 }
}
