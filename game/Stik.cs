using System;
using System.Linq;
using System.IO;
using System.Collections.Generic;
using System.Runtime.InteropServices;

// SDL enumerates every device. The game assigns seats only on input.
// SDL joystick IDs stay distinct even for controllers of the same model.
internal sealed class Stik: IDisposable, IPadReader {
    public string Label {get{return "SDL3";}}
    [DllImport(Lib)] static extern IntPtr SDL_GetJoystickName(IntPtr stick);
    const string Lib="SDL3.dll";
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode,SetLastError=true)]
    static extern IntPtr LoadLibraryEx(string path,IntPtr file,uint flags);
    [DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr module);
    [DllImport(Lib)] static extern byte SDL_Init(uint flags);
    [DllImport(Lib)] static extern void SDL_Quit();
    [DllImport(Lib)] static extern void SDL_PumpEvents();
    // SDL3 SDL_Event union. Joystick and Gamepad button events share these offsets.
    [StructLayout(LayoutKind.Explicit,Size=128)]
    struct InputEvent {
        [FieldOffset(0)] public uint type;
        [FieldOffset(16)] public uint which;
        [FieldOffset(20)] public byte index; // button, hat or axis
        [FieldOffset(21)] public byte hatValue;
        [FieldOffset(24)] public short axisValue;
    }
    [DllImport(Lib)] static extern int SDL_PeepEvents(out InputEvent ev,int count,int action,uint min,uint max);
    [DllImport(Lib)] static extern void SDL_UpdateGamepads();
    [DllImport(Lib)] static extern IntPtr SDL_GetJoysticks(out int count);
    [DllImport(Lib)] static extern void SDL_free(IntPtr memory);
    [DllImport(Lib)] static extern IntPtr SDL_OpenGamepad(uint id);
    [DllImport(Lib)] static extern byte SDL_IsGamepad(uint id);
    [DllImport(Lib)] static extern void SDL_CloseGamepad(IntPtr pad);
    [DllImport(Lib)] static extern short SDL_GetGamepadAxis(IntPtr pad,int axis);
    [DllImport(Lib)] static extern byte SDL_GetGamepadButton(IntPtr pad,int button);
    [DllImport(Lib)] static extern IntPtr SDL_OpenJoystick(uint id);
    [DllImport(Lib)] static extern void SDL_CloseJoystick(IntPtr stick);
    [DllImport(Lib)] static extern int SDL_GetNumJoystickButtons(IntPtr stick);
    [DllImport(Lib)] static extern ushort SDL_GetJoystickVendor(IntPtr stick);
    [DllImport(Lib)] static extern short SDL_GetJoystickAxis(IntPtr stick,int axis);
    [DllImport(Lib)] static extern byte SDL_GetJoystickButton(IntPtr stick,int button);
    [DllImport(Lib)] static extern byte SDL_GetJoystickHat(IntPtr stick,int index);
    [DllImport(Lib)] static extern byte SDL_JoystickConnected(IntPtr stick);
    [DllImport(Lib)] static extern IntPtr SDL_GetGamepadJoystick(IntPtr pad);
    readonly Dictionary<uint,Device> devices=new Dictionary<uint,Device>();
    readonly System.Diagnostics.Stopwatch clock=System.Diagnostics.Stopwatch.StartNew();
    long nextScan;
    IntPtr library;
    bool ready;
    static string Extract(string dir,string file){
        string path=Path.Combine(dir,file);
        byte[] bytes=Bootstrap.Resource(file);
        if(!File.Exists(path)){
            using(var stream=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                stream.Write(bytes,0,bytes.Length);
        }
        if(!System.Linq.Enumerable.SequenceEqual(bytes,File.ReadAllBytes(path)))
            throw new InvalidDataException(file+" tidak sesuai dengan paket.");
        return path;
    }
    public void Initialize(string root){
        string dir=Path.Combine(root,"SDL3-3.4.22-x64");
        Directory.CreateDirectory(dir);
        Extract(dir,"SDL3-LICENSE.txt");
        library=LoadLibraryEx(Extract(dir,Lib),IntPtr.Zero,0x900);
        if(library!=IntPtr.Zero)ready=SDL_Init(0x2000)!=0;
    }
    sealed class Device {
        public IntPtr pad,joy;
        public string name;
        public bool sony;
        public List<PadChange> changes;
        public int count;
        public void Close(){
            if(pad!=IntPtr.Zero)SDL_CloseGamepad(pad);
            else if(joy!=IntPtr.Zero)SDL_CloseJoystick(joy);
        }
    }
    void Discover(){
        int count;
        var list=SDL_GetJoysticks(out count);
        if(list==IntPtr.Zero)return;
        try{
            for(int i=0;i<count;i++){
                uint id=(uint)Marshal.ReadInt32(list,4*i);
                if(devices.ContainsKey(id))continue;
                var d=new Device();
                if(SDL_IsGamepad(id)!=0)d.pad=SDL_OpenGamepad(id);
                d.joy=d.pad==IntPtr.Zero?SDL_OpenJoystick(id):SDL_GetGamepadJoystick(d.pad);
                if(d.joy==IntPtr.Zero){d.Close();continue;}
                d.count=SDL_GetNumJoystickButtons(d.joy);
                if(d.count<2){d.Close();continue;}
                d.sony=SDL_GetJoystickVendor(d.joy)==0x054c;
                d.name=Marshal.PtrToStringAnsi(SDL_GetJoystickName(d.joy))??"Gamepad";
                if(d.name.Length>42)d.name=d.name.Substring(0,42);
                devices[id]=d;
            }
        }finally{SDL_free(list);}
    }
    static readonly int[] map={4096,8192,16384,32768,32,0,16,64,128,256,512,1,2,4,8};
    static int ReadButtons(Device d){
        if(d.pad==IntPtr.Zero){
            uint bits=0;
            for(int i=0;i<Math.Min(12,d.count);i++)
                if(SDL_GetJoystickButton(d.joy,i)!=0)bits|=1u<<i;
            return PadReading.Generic(bits,SDL_GetJoystickHat(d.joy,0),d.sony);
        }
        int mask=0;
        for(int i=0;i<map.Length;i++)if(SDL_GetGamepadButton(d.pad,i)!=0)mask|=map[i];
        if(SDL_GetGamepadAxis(d.pad,4)>16383)mask|=1024;
        if(SDL_GetGamepadAxis(d.pad,5)>16383)mask|=2048;
        return mask;
    }
    void ReadChanges(){
        const uint JoyAxis=0x600,PadAxis=0x650,JoyHat=0x602,JoyDown=0x603,JoyUp=0x604,PadDown=0x651,PadUp=0x652;
        const int GetEvent=2;
        InputEvent ev;
        while(SDL_PeepEvents(out ev,1,GetEvent,0,0xffff)>0){
            Device d;
            if(!devices.TryGetValue(ev.which,out d))continue;
            // A mapped device emits both raw and mapped events. Use mapped only.
            int mask,value;
            if(ev.type==(d.pad!=IntPtr.Zero?PadAxis:JoyAxis)&&ev.index<2){
                mask=ev.index==0?PadChange.AxisX:PadChange.AxisY;
                value=ev.index==0?(int)ev.axisValue:-(int)ev.axisValue;
            }else if(d.pad!=IntPtr.Zero){
                if((ev.type!=PadDown&&ev.type!=PadUp)||ev.index>=map.Length)continue;
                mask=map[ev.index];value=ev.type==PadDown?mask:0;
            }else if(ev.type==JoyHat&&ev.index==0){
                mask=15;value=PadReading.Generic(0,ev.hatValue,false);
            }else if((ev.type==JoyDown||ev.type==JoyUp)&&ev.index<12){
                mask=PadReading.Generic(1u<<ev.index,0,d.sony);
                value=ev.type==JoyDown?mask:0;
            }else continue;
            if(mask==0)continue;
            if(d.changes==null)d.changes=new List<PadChange>();
            d.changes.Add(new PadChange(mask,value));
        }
    }
    public List<PadReading> Read(){
        var output=new List<PadReading>();
        if(!ready)return output;
        SDL_PumpEvents();
        SDL_UpdateGamepads();
        long now=clock.ElapsedMilliseconds;
        if(now>=nextScan){nextScan=now+200;Discover();}
        ReadChanges();
        List<uint> gone=null;
        foreach(var item in devices){
            var d=item.Value;
            if(SDL_JoystickConnected(d.joy)==0){
                if(gone==null)gone=new List<uint>();
                gone.Add(item.Key);d.Close();continue;
            }
            int x=d.pad==IntPtr.Zero?SDL_GetJoystickAxis(d.joy,0):SDL_GetGamepadAxis(d.pad,0);
            // SDL uses positive Y down. PadReading uses positive Y up (like XInput).
            int y=-(int)(d.pad==IntPtr.Zero?SDL_GetJoystickAxis(d.joy,1):SDL_GetGamepadAxis(d.pad,1));
            if(!Bootstrap.check||testIds.Contains(item.Key))
                output.Add(new PadReading("s"+item.Key,d.name,ReadButtons(d),x,y,d.changes));
            d.changes=null;
        }
        if(gone!=null)foreach(var id in gone)devices.Remove(id);
        return output;
    }
    public void Dispose(){
        foreach(var d in devices.Values)d.Close();
        devices.Clear();
        if(ready)SDL_Quit();
        if(library!=IntPtr.Zero)FreeLibrary(library);
    }
    // In-process virtual joysticks for --uji-lokal. Never sent to Windows.
    [StructLayout(LayoutKind.Sequential,Size=136)]
    struct VirtualPad {
        public uint version;
        public ushort type,padding,vendor,product,axes,buttons,balls,hats;
    }
    [DllImport(Lib)] static extern uint SDL_AttachVirtualJoystick(ref VirtualPad desc);
    [DllImport(Lib)] static extern byte SDL_SetJoystickVirtualButton(IntPtr joy,int button,byte down);
    [DllImport(Lib)] static extern byte SDL_SetJoystickVirtualAxis(IntPtr joy,int axis,short value);
    [DllImport(Lib)] static extern byte SDL_SetJoystickVirtualHat(IntPtr joy,int hat,byte value);
    [DllImport(Lib)] static extern byte SDL_SetGamepadMapping(uint id,string mapping);
    [DllImport(Lib)] static extern byte SDL_DetachVirtualJoystick(uint id);
    readonly uint[] testIds=new uint[3];
    public void AttachTest(int slot){
        if(!Bootstrap.check||!ready)throw new InvalidOperationException();
        var desc=new VirtualPad{version=136,type=1,vendor=0xfffe,product=(ushort)(slot+1),axes=6,buttons=15};
        if(slot==2){desc.buttons=16;desc.hats=1;}
        uint id=testIds[slot]=SDL_AttachVirtualJoystick(ref desc);
        if(id==0)throw new Exception("Virtual device unavailable");
        // Explicit layout for a generic pad. Use a separate virtual VID/PID,
        // never the identity of a connected physical device.
        if(slot==2&&SDL_SetGamepadMapping(id,"*,Test 16-button pad,a:b0,b:b1,x:b3,y:b4,back:b10,start:b11,dpup:h0.1,dpright:h0.2,dpdown:h0.4,dpleft:h0.8,leftx:a0,lefty:a1,rightx:a3,righty:a4,leftshoulder:b6,rightshoulder:b7,lefttrigger:b8,righttrigger:b9,leftstick:b13,rightstick:b14,")==0)
            throw new Exception("Virtual mapping");
        nextScan=0;Read();
        if(!devices.ContainsKey(id)||devices[id].pad==IntPtr.Zero)throw new Exception("Virtual gamepad "+id);
    }
    public void DetachTest(int slot){
        if(!Bootstrap.check)throw new InvalidOperationException();
        SDL_DetachVirtualJoystick(testIds[slot]);
        testIds[slot]=0;
    }
    public void TestInput(int slot,int mask){
        if(!Bootstrap.check)throw new InvalidOperationException();
        var device=devices[testIds[slot]].joy;
        if(slot==2){
            int[] buttons={4096,8192,0,16384,32768,0,256,512,1024,2048,32,16,0,64,128,0};
            for(int n=0;n<buttons.Length;n++)
                SDL_SetJoystickVirtualButton(device,n,(byte)((buttons[n]&mask)!=0?1:0));
            SDL_SetJoystickVirtualHat(device,0,(byte)((mask&1)|((mask&8)>>2)|((mask&2)<<1)|((mask&4)<<1)));
            return;
        }
        for(int n=0;n<map.Length;n++)
            SDL_SetJoystickVirtualButton(device,n,(byte)((map[n]&mask)!=0?1:0));
        SDL_SetJoystickVirtualAxis(device,5,(short)((mask&2048)!=0?32767:-32768));
    }
    public void TestState(int slot,int mask){
        TestInput(slot,mask);SDL_UpdateGamepads();
    }
    public void TestTap(int slot,int mask){
        // Press and release before the host asks for the next state.
        TestState(slot,mask);TestState(slot,0);
    }
    public void TestTilt(int slot,short x,short y){
        if(!Bootstrap.check)throw new InvalidOperationException();
        var device=devices[testIds[slot]].joy;
        SDL_SetJoystickVirtualAxis(device,0,x);
        SDL_SetJoystickVirtualAxis(device,1,y);
    }
}
