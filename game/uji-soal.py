import subprocess,json,math
from fractions import Fraction
js="""const fs=require('fs');const bank=fs.readFileSync('bank.js','utf8').split('function makeRegions()')[0]; const math=fs.readFileSync('matematika.js','utf8'),draw=fs.readFileSync('gambar.js','utf8');const rawCities=fs.readFileSync('wilayah.txt','utf8');eval(bank+math+draw+`
 let all=[];for(let g=4;g<=6;g++)for(let t=0;t<10;t++)for(let i=0;i<100;i++){
  const c=mathCase(g,t,i),q=makeMath(g,t,i);
  if(!c.hints.every(Boolean)||c.hints[0]===c.hints[1]||!c.explain.every(Boolean)||c.explain[0]===c.explain[1])throw Error('Hint '+q.id);
  const art=mathArt(q.visual.math);if(!art.includes(c.draw.kind==='dots'?'<circle':'<text')||/NaN|undefined|Infinity/.test(JSON.stringify(c)+art))throw Error(q.id);
  all.push([g,t,i,c.code,c.values,c.correct,c.pool,q.opts]);}
 for(let n=0;n<1000;n++){let g=4+n%3;let d=mathRound(g);if(new Set(d.map(x=>x.id)).size!==10||!d.every(x=>x.grade===g))throw Error('deal')}
 console.log(JSON.stringify(all));
`)"""
rows=json.loads(subprocess.check_output(["node","-e",js],encoding="utf8"))
def verify(k,params):
    x,y,*args=params
    if k=='place':return (x//y%10)*y
    if k=='add':return x+y
    if k=='sub':return x-y
    if k=='array':return x*y
    if k=='split':return (x*y)//x
    if k=='pattern':return params[-1]+(y-x)
    if k=='shaded':return Fraction(x if args[0] else y-x,y)
    if k=='length':return 100*x+y
    if k=='mass':return 1000*x+y
    if k=='grid':return x*y
    if k=='money':return args[0]-x*y
    if k=='graph':
        vals=params[1:]
        if x==4:return vals[0]+vals[2]
        if x==5:return abs(sum(vals[:2])-sum(vals[2:]))
        return Fraction(sum(vals),len(vals))
    if k=='multiply':return x*y
    if k=='divide':return (x*y)//y
    if k=='addFraction':return Fraction(x,y)+Fraction(*args)
    if k=='perimeter':return 2*x+2*y
    if k=='lcm':return math.lcm(x,y)
    if k=='gcd':return math.gcd(x,y)
    if k=='time':return x+y
    if k=='percent':return Fraction(x*y,100)
    if k=='ratio':return y*args[0]
    if k=='box':return math.prod(params)
    if k=='triangle':return Fraction(x*y,2)
    if k=='distance':return int((x*100000*y)/100000)
    if k=='share':return Fraction(x,y)*args[0]
    if k=='decimal':return Fraction(x,10)+Fraction(y,10)
    if k=='unknown':return Fraction(args[0]-y,x)
    if k=='discount':return Fraction(x*(100-y),100)
    raise ValueError(k)
def val(k,s):
    if k=='time':
        h,m=s.split('.')
        return int(h)*60+int(m)
    return Fraction(s.removeprefix('Rp').split()[0].replace('.','').replace(',','.'))
assert len(rows)==3000
ids=set()
for g,t,i,k,params,answer,pool,opts in rows:
    idx=(g,k,tuple(params))
    assert idx not in ids,idx
    ids.add(idx)
    assert val(k,answer)==verify(k,params),(idx,answer)
    assert len(set(val(k,s) for s in pool))==len(pool)>=5,(idx,pool)
    assert len(opts)==4 and opts.count(answer)==1 and len(set(opts))==4
print(len(rows),'entries,',len(ids),'unique grade / operation / data tuples. Independent answers, numeric distractors, graphics, clues, explanations, shuffled rounds PASS')

