using System;
using System.Text;
using System.IO;
using System.Collections.Generic;
using System.Runtime.InteropServices;

// SDL enumerates every device. The game assigns seats only on input.
// SDL joystick IDs stay distinct even for controllers of the same model.
internal sealed class Stik: IDisposable {
    const string Lib="SDL3.dll";
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode,SetLastError=true)]
    static extern IntPtr LoadLibraryEx(string path,IntPtr file,uint flags);
    [DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr module);
    [DllImport(Lib)] static extern byte SDL_Init(uint flags);
    [DllImport(Lib)] static extern void SDL_Quit();
    [DllImport(Lib)] static extern void SDL_PumpEvents();
    [DllImport(Lib)] static extern void SDL_FlushEvents(uint from,uint to);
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
    readonly StringBuilder output=new StringBuilder();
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
        // Keep the WebView Gamepad API available if the SDL driver cannot start.
        if(library!=IntPtr.Zero)ready=SDL_Init(0x2000)!=0;
    }
    sealed class Device {
        public IntPtr pad,joy;
        public bool sony;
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
                devices[id]=d;
            }
        }finally{SDL_free(list);}
    }
    // Unmapped generic USB pads, including the older Sony button order.
    internal static int Buttons(uint bits,uint hat,bool sony){
        int mask=(int)(bits&0x30)<<4; // LB / RB
        if((bits&1)!=0)mask|=sony?16384:4096;
        if((bits&2)!=0)mask|=sony?4096:8192;
        if((bits&4)!=0)mask|=sony?8192:16384;
        if((bits&8)!=0)mask|=32768;
        if((bits&64)!=0)mask|=1024; // LT, kurangi isi keranjang
        if((bits&128)!=0)mask|=2048; // RT / R2
        if((bits&2048)!=0)mask|=128; // R3
        if((bits&256)!=0)mask|=32;
        if((bits&512)!=0)mask|=16;
        if((hat&1)!=0)mask|=1;
        if((hat&2)!=0)mask|=8;
        if((hat&4)!=0)mask|=2;
        if((hat&8)!=0)mask|=4;
        return mask;
    }
    static readonly int[] map={4096,8192,16384,32768,32,0,16,64,128,256,512,1,2,4,8};
    static int ReadButtons(Device d){
        if(d.pad==IntPtr.Zero){
            uint bits=0;
            for(int i=0;i<Math.Min(12,d.count);i++)
                if(SDL_GetJoystickButton(d.joy,i)!=0)bits|=1u<<i;
            return Buttons(bits,SDL_GetJoystickHat(d.joy,0),d.sony);
        }
        int mask=0;
        for(int i=0;i<map.Length;i++)if(SDL_GetGamepadButton(d.pad,i)!=0)mask|=map[i];
        if(SDL_GetGamepadAxis(d.pad,4)>16383)mask|=1024;
        if(SDL_GetGamepadAxis(d.pad,5)>16383)mask|=2048;
        return mask;
    }
    public string Read(){
        if(!ready)return "[]";
        SDL_PumpEvents();
        SDL_UpdateGamepads();
        SDL_FlushEvents(0,0xffff);
        long now=clock.ElapsedMilliseconds;
        if(now>=nextScan){nextScan=now+350;Discover();}
        output.Clear();
        List<uint> gone=null;
        foreach(var item in devices){
            var d=item.Value;
            if(SDL_JoystickConnected(d.joy)==0){
                if(gone==null)gone=new List<uint>();
                gone.Add(item.Key);d.Close();continue;
            }
            int x=d.pad==IntPtr.Zero?SDL_GetJoystickAxis(d.joy,0):SDL_GetGamepadAxis(d.pad,0);
            int y=d.pad==IntPtr.Zero?SDL_GetJoystickAxis(d.joy,1):SDL_GetGamepadAxis(d.pad,1);
            if(output.Length>0)output.Append(',');
            output.Append('[').Append(item.Key).Append(',').Append(ReadButtons(d)).Append(',').Append(x).Append(',').Append(-y).Append(']');
        }
        if(gone!=null)foreach(var id in gone)devices.Remove(id);
        return "["+output.ToString()+"]";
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
        public ushort type,padding,vendor,product,axes,buttons;
    }
    [DllImport(Lib)] static extern uint SDL_AttachVirtualJoystick(ref VirtualPad desc);
    [DllImport(Lib)] static extern byte SDL_SetJoystickVirtualButton(IntPtr joy,int button,byte down);
    [DllImport(Lib)] static extern byte SDL_SetJoystickVirtualAxis(IntPtr joy,int axis,short value);
    [DllImport(Lib)] static extern byte SDL_DetachVirtualJoystick(uint id);
    public void TestDevices(){
        if(!ready)throw new Exception("SDL3 init");
        var ids=new uint[3];
        try{
            for(int n=0;n<3;n++){
                var d=new VirtualPad{version=136,type=1,axes=6,buttons=15};
                ids[n]=SDL_AttachVirtualJoystick(ref d);
            }
            nextScan=0;Read();
            foreach(uint id in ids)if(!devices.ContainsKey(id)||devices[id].pad==IntPtr.Zero)
                throw new Exception("Virtual gamepad "+id);
            SDL_SetJoystickVirtualButton(devices[ids[1]].joy,0,1);
            SDL_SetJoystickVirtualButton(devices[ids[2]].joy,3,1);
            SDL_SetJoystickVirtualAxis(devices[ids[2]].joy,5,32767);
            var frames=Read();
            if(!frames.Contains("["+ids[0]+",0,")||!frames.Contains("["+ids[1]+",4096,")||!frames.Contains("["+ids[2]+",34816,"))
                throw new Exception("Virtual pads "+frames);
            SDL_DetachVirtualJoystick(ids[0]);
            if(Read().Contains("["+ids[0]+","))throw new Exception("Detach");
            Console.WriteLine("SDL3: 3 virtual pads, idle first, simultaneous second + third, RT, detach PASS");
        }finally{
            foreach(uint id in ids)if(id!=0&&devices.ContainsKey(id))SDL_DetachVirtualJoystick(id);
            Read();
        }
    }
}
