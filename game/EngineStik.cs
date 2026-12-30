using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Web.Script.Serialization;

// Preserve SDL's order within one device. Positive masks update button bits
// or the entire D-pad. Horizontal and vertical motion carry signed positions.
internal struct PadChange {
    public const int AxisX=-1,AxisY=-2;
    public readonly int mask,value;
    public PadChange(int mask,int value){this.mask=mask;this.value=value;}
    public int Apply(int held){return (held&~mask)|value;}
}
internal sealed class PadReading {
    internal readonly string id,name;
    internal readonly int keys,x,y;
    internal readonly List<PadChange> changes;
    internal PadReading(string id,string name,int keys,int x=0,int y=0,List<PadChange> changes=null){
        this.id=id;this.name=name;this.keys=keys;this.x=x;this.y=y;this.changes=changes;
    }
    internal static int Generic(uint bits,uint hat,bool sony){
        int mask=(int)(bits&0x30)<<4;
        if((bits&1)!=0)mask|=sony?16384:4096;
        if((bits&2)!=0)mask|=sony?4096:8192;
        if((bits&4)!=0)mask|=sony?8192:16384;
        if((bits&8)!=0)mask|=32768;
        if((bits&64)!=0)mask|=1024;
        if((bits&128)!=0)mask|=2048;
        if((bits&2048)!=0)mask|=128;
        if((bits&256)!=0)mask|=32;
        if((bits&512)!=0)mask|=16;
        if((hat&1)!=0)mask|=1;
        if((hat&2)!=0)mask|=8;
        if((hat&4)!=0)mask|=2;
        if((hat&8)!=0)mask|=4;
        return mask;
    }
}
internal interface IPadReader {
    string Label {get;}
    List<PadReading> Read();
}
internal sealed class EngineStik {
    // One push gives one step. A new step requires a return to the center.
    // A held diagonal cannot change columns or spill into the next screen.
    sealed class State {
        public int keys,axisX,axisY;
        bool latched;
        long readyAt;
        public int Analog(long now,bool reset,bool digital){
            int x=Math.Abs(axisX),y=Math.Abs(axisY),radius=Math.Max(x,y);
            if(reset||digital){latched=radius>11000;return 0;}
            if(radius<=11000){latched=false;return 0;}
            if(latched)return 0;
            if(now<readyAt||radius<22282||Math.Abs(x-y)<3300)return 0;
            latched=true;readyAt=now+175;
            return x>y?(axisX<0?4:8):(axisY<0?2:1);
        }
    }
    readonly IPadReader[] readers;
    readonly Dictionary<string,State> states=new Dictionary<string,State>();
    readonly Stopwatch watch=Stopwatch.StartNew();
    readonly JavaScriptSerializer json=new JavaScriptSerializer();
    static readonly int[] bits={16,2048,128,8192,16384,32768,256,512,1024,32,4096,1,2,4,8};
    static readonly string[] names={"pause","trigger","more","back","hint","bag","half","ice","less","screen","ok","up","down","left","right"};
    int choice=-1,current=-1;
    bool resync;
    string visible="";
    public EngineStik(params IPadReader[] sources){readers=sources;}
    public void NextReader(){
        choice=(current+1)%readers.Length;
        resync=true;
    }
    public string Driver {get{return current<0?"Otomatis":readers[current].Label;}}
    public string Detail {get;private set;}
    readonly Dictionary<string,string> lastPress=new Dictionary<string,string>();
    static readonly string[] display={"Start","RT / R2","R3","B / ○","X / □","Y / △","LB / L1","RB / R1","LT / L2","View","A / ✕","Atas","Bawah","Kiri","Kanan"};
    public void Suspend(){
        resync=true;visible="";
    }
    static List<PadReading> Poll(IPadReader reader){
        try{return reader.Read();}
        catch(Exception e){
            if(!(e is System.Runtime.InteropServices.COMException || e is InvalidOperationException || e is TypeLoadException || e is DllNotFoundException || e is EntryPointNotFoundException))throw;
            return new List<PadReading>();
        }
    }
    // Prefer SDL's mapped device IDs. Never discard a second controller
    // because a narrower API reported the first button a frame earlier.
    List<PadReading> Sample(){
        if(choice>=0){current=choice;return Poll(readers[current]);}
        var list=Poll(readers[0]);
        current=0;
        if(list.Count>=2||readers.Length==1){choice=0;return list;}
        for(int i=1;i<readers.Length;i++){
            var candidate=Poll(readers[i]);
            if(candidate.Count>list.Count){list=candidate;current=i;}
        }
        return list;
    }
    void Emit(string id,int bit,List<string[]> actions){
        int index=Array.IndexOf(bits,bit);
        if(index<0)return;
        actions.Add(new[]{id,names[index]});
        lastPress[id]=display[index];
    }
    int ReadChanges(State state,PadReading pad,long now,List<string[]> actions){
        int held=state.keys,pending=0,step=0;
        bool moved=false;
        if(pad.changes!=null){
            // Replay ALL edges in SDL order, including neutral between two taps.
            // Defer a D-pad step just long enough to discard a diagonal chord.
            foreach(var change in pad.changes){
                if(change.mask==PadChange.AxisX){state.axisX=change.value;moved=true;continue;}
                if(change.mask==PadChange.AxisY){state.axisY=change.value;moved=true;continue;}
                int before=held;
                held=change.Apply(held);
                if((change.mask&15)!=0){
                    int direction=held&15;
                    if(direction==0){
                        if(pending!=0){Emit(pad.id,pending,actions);step=pending;}
                        pending=0;
                    }else if((direction&(direction-1))!=0)pending=0;
                    else if((before&15)==0)pending=direction;
                }else if((held&~before)!=0){
                    if(pending!=0){Emit(pad.id,pending,actions);step=pending;pending=0;}
                    // Evaluate X and Y together at the button edge, so a tilt
                    // before A takes effect before A, but a later tilt cannot.
                    if(moved){
                        int analog=state.Analog(now,false,step!=0||(held&15)!=0);
                        if(analog!=0){Emit(pad.id,analog,actions);step=analog;}
                        moved=false;
                    }
                    Emit(pad.id,held&~before,actions);
                }
            }
        }
        // Reconcile with current state for controls without SDL events and
        // for the Windows/XInput readers. Already delivered edges stay held.
        int dpad=pad.keys&15;
        if(dpad!=0&&(dpad&(dpad-1))==0&&((held&15)==0||pending==dpad)){
            Emit(pad.id,dpad,actions);step=dpad;
        }
        int edge=pad.keys&~held&~15;
        if(edge!=0)foreach(int bit in bits)if((edge&bit)!=0){Emit(pad.id,bit,actions);break;}
        return step;
    }
    public string Tick(){
        var pads=Sample();
        var actions=new List<string[]>();
        var devices=new List<string[]>();
        long now=watch.ElapsedMilliseconds;
        bool dirty=resync;
        foreach(string old in states.Keys.Where(id=>!pads.Any(p=>p.id==id)).ToArray()){
            states.Remove(old);lastPress.Remove(old);
        }
        foreach(var p in pads){
            State s;
            if(!states.TryGetValue(p.id,out s))states.Add(p.id,s=new State());
            int step=resync?0:ReadChanges(s,p,now,actions);
            s.axisX=p.x;s.axisY=p.y;
            int analog=s.Analog(now,resync,step!=0||(p.keys&15)!=0);
            if(analog!=0)Emit(p.id,analog,actions);
            s.keys=p.keys;
            string held="";
            for(int k=0;k<bits.Length;k++){
                if((((p.keys&~15)|step|analog)&bits[k])!=0){held=names[k];break;}
            }
            devices.Add(new[]{p.id,p.name,held});
        }
        resync=false;
        var tag=readers[current].Label;
        string snapshot=tag+"|"+String.Join("|",devices.Select(x=>x[0]+":"+x[2]));
        if(!dirty&&actions.Count==0&&visible==snapshot)return null;
        visible=snapshot;
        Detail=devices.Count==0?"Belum ada stik. Coba pembaca lain.":String.Join(Environment.NewLine+Environment.NewLine,
            devices.Select((d,i)=>(i+1)+"  "+d[1]+Environment.NewLine+"     "+(lastPress.ContainsKey(d[0])?"Tombol terakhir   "+lastPress[d[0]]:"Belum menerima tombol")));
        return json.Serialize(new {hostActive=true,driver=tag,devices=devices,actions=actions});
    }
}
