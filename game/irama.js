// Original 4/4 score. Each slot is an eighth note. A dot leaves room to breathe.
// Chord, melody in C major (1 = middle C, 8 = the next C), answering phrase.
const journeys=[
 {name:'Langit Pagi',bpm:100,lead:'wood',bars:[
  ['C','5.3.2.3.','..835.3.'],['G','2..3.5..','2.5..2..'],
  ['Am','6.5.3..2','3.6..5.3'],['F','1...4.3.','4..3.1..'],
  ['Dm','2.4..6..','6.4.2..4'],['Em','5..3.2.3','3.5..7..'],
  ['F','4.3.1..2','6.8.6.4.'],['G','2...5...','5.2..7..']]},
 {name:'Bukit Ungu',bpm:110,lead:'tine',bars:[
  ['F','6..5.4.3','4.6.8..6'],['G','2.5..7..','5..7.9.7'],
  ['Em','3..5.7.5','5.3..5..'],['Am','6.8..6..','6..5.3.2'],
  ['F','4..6.8.6','1.4..6..'],['C','5.3..2.3','5.8..5.3'],
  ['Dm','4.2.4..6','2.4.6..5'],['G','5...2..3','7..5.2..']]},
 {name:'Puncak Bara',bpm:120,lead:'pluck',bars:[
  ['Am','6.3.6.8.','8..6.5.3'],['Em','7.5..3.2','3.5.7..5'],
  ['F','4.6.8..6','6.4..1.4'],['G','5..2.5.7','2..5.7..'],
  ['Am','8..6.3.6','3.6.8..6'],['C','5.3..5.8','5..8.5.3'],
  ['Dm','9.6.4..6','6.4.2.4.'],['G','5..7.5..','5..2.7..']]},
 {name:'Laut Bintang',bpm:130,lead:'bell',bars:[
  ['C','8.5..8.9','3.5.8..5'],['G','7..5.2.5','2..5.7.9'],
  ['Am','6.8.6..3','8.6..5.3'],['Em','5..3.7.5','7.5.3..5'],
  ['F','6..4.6.8','4..6.8.6'],['Dm','9.6..4.6','6.4..2.4'],
  ['G','7.9.7..5','2.5..7.9'],['C','8..5.3..','8...5..3']]}
];
const harmony={
 C:[36,55,60,64,67],G:[43,55,59,62,67],Am:[45,57,60,64,69],
 F:[41,57,60,65,69],Dm:[38,57,62,65,69],Em:[40,55,59,64,67]
};
const melodyScale=[0,60,62,64,65,67,69,71,72,74];

// Generate a small reusable set of instrument samples. Pitch is set at note-on,
// independently of the tempo. No network or autoplay dependency for these sounds.
function orchestra(ctx){
 const sr=24000,sounds={};
 let seed=185;
 function sample(name,duration,synth){
   const data=ctx.createBuffer(1,Math.round(duration*sr),sr),wave=data.getChannelData(0);
   for(let i=0;i<wave.length;i++){
     const t=i/sr;
     wave[i]=synth(t)*Math.min(1,i/42,(wave.length-1-i)/450)
   }
   sounds[name]=data
 }
 const sin=x=>Math.sin(2*Math.PI*x);
 const noise=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/2147483648-1};
 const timbres={
   wood:[.003,6.2,3.98,.37,9.7,.08],tine:[.012,3.9,2,.32,4.005,.16],
   pluck:[.003,5.1,2,.56,3,.31],bell:[.01,3.35,2.007,.26,5.012,.25],
   bass:[.009,3.8,2,.46,3,.09],pad:[.14,1.15,1.006,.44,2,.12]
 };
 for(const [name,[attack,decay,h1,v1,h2,v2]] of Object.entries(timbres)){
   const freq=name==='bass'?65.406:261.626;
   sample(name,name==='pad'?2.4:1.36,t=>{
     const x=freq*t,e=Math.exp(-decay*t);
     return (1-Math.exp(-t/attack))*e*(sin(x)+v1*e*sin(h1*x)+v2*e*e*sin(h2*x))*.78
   })
 }
 sample('drum',.36,t=>sin(60*t+1.35*(1-Math.exp(-41*t)))*Math.exp(-13*t));
 sample('tom',.32,t=>(sin(155*t+.85*(1-Math.exp(-60*t)))+.31*sin(246*t))*Math.exp(-16*t));
 sample('reeds',1.3,t=>(1-Math.exp(-t*31))*Math.exp(-3.2*t)*
   (.62*sin(261.626*t+.035*sin(4.8*t))+.14*sin(523.25*t)+.11*sin(784.87*t)));
 sample('tap',.20,t=>(sin(340*t)*.73+sin(506*t)*.32+noise()*.42)*Math.exp(-29*t));
 let previous=0;
 sample('brush',.15,t=>{
   const n=noise(),diff=n-previous;previous=n;
   return diff*Math.exp(-38*t)*.68
 });
 return sounds
}
function scoreVoice(ctx,out){
 const samples=orchestra(ctx);
 // A quiet stereo echo gives the short notes space without a feedback loop.
 const left=ctx.createStereoPanner(),right=ctx.createStereoPanner();
 left.pan.value=-.36;right.pan.value=.36;
 const echo=ctx.createDelay(.5),send=ctx.createGain();
 echo.delayTime.value=.223;send.gain.value=.12;
 echo.connect(send);send.connect(out);
 for(const node of [left,right]){node.connect(out);node.connect(echo)}
 return (at,type,note,level,side=0)=>{
   const voice=ctx.createBufferSource(),amp=ctx.createGain();
   voice.buffer=samples[type];
   if(note)voice.playbackRate.value=2**((note-(type==='bass'?36:60))/12);
   amp.gain.value=level;
   voice.connect(amp);amp.connect(side<0?left:side>0?right:out);voice.start(at)
 }
}


// Interlock bass, chords, pitched percussion and a syncopated response.
// The second eight bars answer the first. Rotate through new melodies after that.
function playTick(play,at,step,chapter,bpm,steady=false){
 const bar=Math.floor(step/8),slot=step%8,row=bar%8,reply=bar%16>=8;
 const part=journeys[(chapter+Math.floor(bar/16))%4];
 const [chord,call,response]=part.bars[row],notes=harmony[chord];
 const note=melodyScale[(reply?response:call)[slot]];
 const lead=part.lead;
 const beat=60/bpm,energy=steady?0:chapter;
 const offset=slot%2?.021*beat:0;
 const hit=(type,key,velocity,pan=0,delay=0)=>play(at+offset+delay,type,key,velocity,pan);
 if(slot===0){
   for(let i=1;i<=3;i++)hit('pad',notes[i],.079,i===2?1:-1,i*.009)
 }
 if(slot===0||slot===4)hit('bass',notes[0]+(slot===4&&row%2===1?7:0),.235);
 if(energy>=2&&slot===7&&row%2===0)hit('bass',notes[0]+12,.12);
 if(note)hit(lead,note,.255,reply?1:-1);
 if(energy===2&&[1,5].includes(slot)){
   for(const i of [1,2,3])hit('pluck',notes[i],.069,-1,.014*(i-1))
 }
 if(energy===3){
   if(slot===0||slot===4)hit('reeds',notes[slot===0?3:2]+12,.116,-1);
   if(slot===1||slot===5)hit('bell',notes[slot===1?1:3]+12,.068,1)
 }
 if((slot===3||slot===6||slot===1&&energy>=1||slot===5&&energy>=2)&&!(row%4===3&&slot===6)){
   const index=1+(slot+row)%3;
   hit(lead==='pluck'?'wood':'pluck',notes[index],.108,reply?-1:1)
 }
 if(row%4===3&&[5,7].includes(slot))hit('bell',notes[slot===5?3:2]+12,.098,1);
 if(slot===0||slot===(energy>=2?4:5))hit('drum',0,slot===0?.204:.153);
 if(slot===2||slot===6)hit('tap',0,.088,1);
 if(energy>=2&&(slot===3||row%2===1&&slot===7))hit('tom',0,.128,-1);
 if(slot%2||energy>=2)hit('brush',0,slot%2?.068:.038,-1);
 if(energy===3&&slot===7&&row%2===1)hit('tap',0,.059,1,beat*.25)
}
function makeConductor(ctx,output){
 const play=scoreVoice(ctx,output);
 let step=0,next=0,bpm=100,goal=100,chapter=0,steady=false,interval=null;
 function pump(){
   // The audio clock stops during pause. Skip stale deadlines after a stalled frame.
   const now=ctx.currentTime;
   if(next<now)next=now+.012;
   while(next<now+.19){
     bpm+=Math.max(-1.25,Math.min(1.25,goal-bpm));
     playTick(play,next,step++,chapter,bpm,steady);
     next+=30/bpm
   }
 }
 function stop(){
   if(interval!==null)clearInterval(interval);
   interval=null
 }
 return {
  set(index,calm,reset){
    chapter=index;steady=calm;goal=calm?100:journeys[index].bpm;
    if(reset){step=0;bpm=goal;next=ctx.currentTime+.065}
  },
  run(enabled){
    if(!enabled){stop();return}
    if(interval===null){pump();interval=setInterval(pump,55)}
  },
  status(){return {bpm,goal,chapter,step,playing:interval!==null}}
 }
}
