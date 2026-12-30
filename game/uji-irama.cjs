// node uji-irama.cjs — deterministic clock and instrument events, no audio device.
const fs=require('fs'),vm=require('vm'),assert=require('assert/strict');
const read=path=>fs.readFileSync(path,'utf8');
let pump;
const ctx={currentTime:0,createBuffer:(_,length)=>{
 const data=new Float32Array(length);return {getChannelData:()=>data,data}
}};
vm.runInNewContext(read('irama.js')+'\n('+audit.toString()+')()',{
 assert,console,ctx,setInterval:callback=>{assert(!pump);pump=callback;return 1},
 clearInterval:()=>{pump=null},advance:dt=>{ctx.currentTime+=dt;pump?.()}
});
function audit(){
 const sounds=orchestra(ctx),expected=[100,110,120,130],printed=new Set();
 assert.equal(journeys.length,4);
 for(const sample of Object.values(sounds)){
   assert(sample.data.every(Number.isFinite));
   assert(sample.data.some(v=>Math.abs(v)>.05))
 }
 for(let n=0;n<4;n++){
   const part=journeys[n],pattern=[];
   assert.equal(part.bpm,expected[n]);assert.equal(part.bars.length,8);
   for(const [chord,a,b] of part.bars){
     assert(harmony[chord]);assert.match(a,/^[1-9.]{8}$/);assert.match(b,/^[1-9.]{8}$/)
   }
   for(let step=0;step<512;step++){
     const at=step*30/part.bpm;
     playTick((t,type,note,gain)=>{
       assert(sounds[type]&&Number.isFinite(note)&&t>=at&&t<at+.3&&gain>0&&gain<.4);
       if(step<64)pattern.push(type+note)
     },at,step,n,part.bpm)
   }
   printed.add(pattern.join('.'))
 }
 assert.equal(printed.size,4);
 // The scheduler must not queue old notes after suspension or a stalled frame.
 const onsets=[];
 ctx.createGain=()=>({gain:{},connect(){}});
 ctx.createDelay=()=>({delayTime:{},connect(){}});
 ctx.createStereoPanner=()=>({pan:{},connect(){}});
 ctx.createBufferSource=()=>({playbackRate:{},connect(){},start(t){onsets.push(t)}});
 const c=makeConductor(ctx,{});
 c.set(0,false,true);c.run(true);c.run(true);
 for(let n=0;n<4;n++){
   c.set(n,false,false);
   for(let i=0;i<50;i++)advance(.055);
   assert.equal(c.status().bpm,expected[n]);
   const count=onsets.length;c.run(false);advance(3);assert.equal(onsets.length,count);
   c.run(true);assert(onsets[count]>=ctx.currentTime)
 }
 c.set(3,true,false);
 for(let i=0;i<155;i++)advance(.055);
 assert.equal(c.status().bpm,100);
 c.run(false);assert(!c.status().playing);
 console.log('PASS 4 scores, 2048 eighth notes, tempo ramp, steady mode, pause, restart')
}
// Check the lightest/darkest surfaces of each gradient against text colors.
const css=read('langit.css');
const colors=[...css.matchAll(/body\[data-sky(?:="\d")?\]\{([^}]+)\}/g)].slice(0,4);
assert.equal(colors.length,4);
function light(hex){
 const c=hex.slice(1).match(/../g).map(x=>parseInt(x,16)/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);
 return c[0]*.2126+c[1]*.7152+c[2]*.0722
}
function ratio(a,b){const x=light(a)+.05,y=light(b)+.05;return Math.max(x/y,y/x)}
const results=[];
for(const [,s] of colors){
 const p=Object.fromEntries([...s.matchAll(/--(\w+):(#[\da-f]{6})/gi)].map(x=>x.slice(1)));
 for(const bg of [p.wash,p.surface])for(const fg of [p.label,p.heading])results.push(ratio(bg,fg));
 results.push(ratio('#ffffff',p.band))
}
for(const [,bg] of css.matchAll(/\.answer:nth-child\(\d\) b\{background:(#[\da-f]{6})/g))results.push(ratio('#ffffff',bg));
assert(results.length>=24&&Math.min(...results)>=4.5,results.join(', '));
console.log('PASS',results.length,'text pairs, minimum contrast',Math.min(...results).toFixed(2));
