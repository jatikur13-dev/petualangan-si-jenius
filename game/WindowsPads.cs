using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using Windows.Gaming.Input;

internal sealed class XboxPads:IPadReader{
    [StructLayout(LayoutKind.Sequential)]
    struct Controller {public uint packet;public ushort buttons;public byte lt,rt;public short x,y,rx,ry;}
    [DllImport("xinput1_4.dll")] static extern uint XInputGetState(uint slot,out Controller state);
    public string Label {get{return "XInput";}}
    readonly long[] nextCheck=new long[4];
    readonly System.Diagnostics.Stopwatch clock=System.Diagnostics.Stopwatch.StartNew();
    public List<PadReading> Read(){
        var pads=new List<PadReading>();
        long now=clock.ElapsedMilliseconds;
        for(uint n=0;n<4;n++){
            if(nextCheck[n]>now)continue;
            Controller s;
            if(XInputGetState(n,out s)!=0){nextCheck[n]=now+320;continue;}
            int keys=(s.buttons&0xf3ff)|(s.lt>=128?1024:0)|(s.rt>=128?2048:0);
            pads.Add(new PadReading("x"+n,"XInput "+(n+1),keys,s.x,s.y));
        }
        return pads;
    }
}

// Keep one identity for the raw and standardized views of a Windows device.
internal sealed class WindowsPads:IPadReader{
    public string Label {get{return "Windows";}}
    static readonly int[] labels={0,32,16,16,32,1,2,4,8,4096,8192,16384,32768,256,1024,64,512,2048,128,
        0,0,0,0,0,32,16,32,32,16,16,32,1,2,4,8,4096,8192,0,256,512,16384,32768,0,4096,8192,16384,32768,
        256,1024,64,256,1024,64,512,2048,128,512,2048,128};
    static readonly int[] hat={0,1,9,8,10,2,6,4,5};
    internal static int GameKeys(GamepadReading g){
        var b=g.Buttons;
        return ((int)(b&(GamepadButtons.A|GamepadButtons.B|GamepadButtons.X|GamepadButtons.Y))<<10)
          |((int)(b&(GamepadButtons.DPadUp|GamepadButtons.DPadDown|GamepadButtons.DPadLeft|GamepadButtons.DPadRight))>>6)
          |((int)(b&(GamepadButtons.LeftShoulder|GamepadButtons.RightShoulder))>>2)
          |((int)(b&(GamepadButtons.LeftThumbstick|GamepadButtons.RightThumbstick))>>6)
          |((int)(b&(GamepadButtons.Menu|GamepadButtons.View))<<4)
          |(g.LeftTrigger>=.5?1024:0)|(g.RightTrigger>=.5?2048:0);
    }
    sealed class Device{
        public RawGameController raw;
        public Gamepad pad;
        public string id,name;
        public bool[] buttons;
        public double[] axes;
        public GameControllerSwitchPosition[] switches;
        public int[] masks;
        public Device(RawGameController r,int n){
            raw=r;pad=Gamepad.FromGameController(r);id="w"+n;
            name=r.DisplayName;
            if(String.IsNullOrWhiteSpace(name))name="Stik Windows";
            if(name.Length>42)name=name.Substring(0,42);
            if(pad!=null)return;
            buttons=new bool[r.ButtonCount];axes=new double[r.AxisCount];
            switches=new GameControllerSwitchPosition[r.SwitchCount];masks=new int[r.ButtonCount];
            for(int j=0;j<masks.Length;j++){
                int label=(int)r.GetButtonLabel(j);
                masks[j]=label>=0&&label<labels.Length?labels[label]:0;
                if(masks[j]==0&&j<12)masks[j]=PadReading.Generic(1u<<j,0,r.HardwareVendorId==0x054c);
            }
        }
        public PadReading Sample(){
            if(pad!=null){
                var g=pad.GetCurrentReading();
                return new PadReading(id,name,GameKeys(g),(int)(32767*g.LeftThumbstickX),(int)(32767*g.LeftThumbstickY));
            }
            raw.GetCurrentReading(buttons,switches,axes);
            int k=0;
            for(int i=0;i<buttons.Length;i++)if(buttons[i])k|=masks[i];
            if(switches.Length>0&&(uint)switches[0]<hat.Length)k|=hat[(int)switches[0]];
            int x=axes.Length>=2?(int)((axes[0]-.5)*65534):0;
            int y=axes.Length>=2?(int)((.5-axes[1])*65534):0;
            return new PadReading(id,name,k,x,y);
        }
    }
    readonly Dictionary<RawGameController,Device> devices=new Dictionary<RawGameController,Device>();
    int sequence;
    long nextScan;
    readonly System.Diagnostics.Stopwatch clock=System.Diagnostics.Stopwatch.StartNew();
    void Discover(){
        var present=new HashSet<RawGameController>();
        foreach(var r in RawGameController.RawGameControllers){
            try{
                if(r.ButtonCount<2)continue;
                present.Add(r);
                if(!devices.ContainsKey(r))devices.Add(r,new Device(r,++sequence));
            }catch(COMException){}catch(ArgumentException){}
        }
        foreach(var r in new List<RawGameController>(devices.Keys))if(!present.Contains(r))devices.Remove(r);
    }
    public List<PadReading> Read(){
        long now=clock.ElapsedMilliseconds;
        if(now>=nextScan){nextScan=now+300;Discover();}
        var pads=new List<PadReading>();
        foreach(var d in devices.Values){
            try{pads.Add(d.Sample());}catch(COMException){nextScan=0;}catch(ArgumentException){nextScan=0;}
        }
        return pads;
    }
}
