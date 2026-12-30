using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

// Windows delivers the same button mask to the game for XInput and older USB pads.
internal sealed class Stik {
    [StructLayout(LayoutKind.Sequential)]
    struct State {
        public uint packet;
        public ushort buttons;
        public byte lt, rt;
        public short x, y, rx, ry;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Position {
        public uint size, flags, x, y, z, r, u, v, buttons, number, pov, reserved1, reserved2;
    }
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
    struct Caps {
        public ushort mid,pid;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string name;
        public uint xmin,xmax,ymin,ymax,zmin,zmax,buttons,minPeriod,maxPeriod;
        public uint rmin,rmax,umin,umax,vmin,vmax,flags,maxAxes,axes,maxButtons;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string reg;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)] public string oem;
    }
    [DllImport("xinput1_4.dll")] static extern uint XInputGetState(uint id,out State state);
    [DllImport("winmm.dll")] static extern uint joyGetNumDevs();
    [DllImport("winmm.dll")] static extern uint joyGetPosEx(uint id,ref Position position);
    [DllImport("winmm.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    static extern uint joyGetDevCapsW(UIntPtr id,out Caps caps,uint size);

    readonly Stopwatch clock=Stopwatch.StartNew();
    readonly bool[] present=new bool[20];
    readonly Caps[] devices=new Caps[16];
    long nextScan;
    bool xinput=true,winmm=true;
    int limit;
    readonly StringBuilder xbox=new StringBuilder(),legacy=new StringBuilder();

    static void Append(StringBuilder buffer,int id,int mask,int x,int y) {
        if(buffer.Length!=0)buffer.Append(',');
        buffer.Append('[').Append(id).Append(',').Append(mask).Append(',').Append(x).Append(',').Append(y).Append(']');
    }
    internal static int Axis(uint v,uint min,uint max){
        if(max<=min){min=0;max=65535;}
        return (int)Math.Max(-32767,Math.Min(32767,((long)v-min)*65534/(max-min)-32767));
    }
    internal static int Buttons(uint bits,uint pov,bool sony){
        int mask=(int)(bits&0x30)<<4; // LB / RB
        if((bits&1)!=0)mask|=sony?16384:4096;
        if((bits&2)!=0)mask|=sony?4096:8192;
        if((bits&4)!=0)mask|=sony?8192:16384;
        if((bits&8)!=0)mask|=32768;
        if((bits&64)!=0)mask|=1024; // LT, kurangi isi keranjang
        if((bits&256)!=0)mask|=32;
        if((bits&512)!=0)mask|=16;
        if(pov<36000){
            switch(((pov+2250)/4500)%8){
                case 0:mask|=1;break; case 1:mask|=9;break;
                case 2:mask|=8;break; case 3:mask|=10;break;
                case 4:mask|=2;break; case 5:mask|=6;break;
                case 6:mask|=4;break; case 7:mask|=5;break;
            }
        }
        return mask;
    }
    int ReadX(bool scan){
        int count=0;
        for(int i=0;i<4 && count<2;i++){
            if(!scan&&!present[i])continue;
            State st;
            present[i]=XInputGetState((uint)i,out st)==0;
            if(!present[i])continue;
            Append(xbox,i,st.buttons|(st.lt>=128?1024:0),st.x,st.y);
            count++;
        }
        return count;
    }
    int ReadUSB(bool scan){
        if(scan)limit=(int)Math.Min(16u,joyGetNumDevs());
        int count=0;
        for(int i=0;i<limit&&count<2;i++){
            if(!scan&&!present[i+4])continue;
            var pos=new Position{size=(uint)Marshal.SizeOf(typeof(Position)),flags=0xc3,pov=65535};
            if(joyGetPosEx((uint)i,ref pos)!=0){present[i+4]=false;continue;}
            if(!present[i+4]){
                Caps dev;
                if(joyGetDevCapsW((UIntPtr)(uint)i,out dev,(uint)Marshal.SizeOf(typeof(Caps)))!=0 || dev.buttons<2)continue;
                devices[i]=dev;present[i+4]=true;
            }
            var c=devices[i];
            string name=(c.name??"").ToLowerInvariant();
            bool sony=c.mid==0x054c||name.Contains("dualshock")||name.Contains("dualsense")||name=="wireless controller";
            int mask=Buttons(pos.buttons,(c.flags&0x10)!=0?pos.pov:65535,sony);
            Append(legacy,i+4,mask,Axis(pos.x,c.xmin,c.xmax),-Axis(pos.y,c.ymin,c.ymax));
            count++;
        }
        return count;
    }
    public string Read(){
        long now=clock.ElapsedMilliseconds;
        bool scan=now>=nextScan;
        if(scan)nextScan=now+450;
        xbox.Clear();legacy.Clear();
        int x=0,u=0;
        if(xinput){
            try{x=ReadX(scan);}
            catch(DllNotFoundException){xinput=false;}
            catch(EntryPointNotFoundException){xinput=false;}
        }
        if(x<2&&winmm){
            try{u=ReadUSB(scan);}
            catch(DllNotFoundException){winmm=false;}
            catch(EntryPointNotFoundException){winmm=false;}
        }
        // WinMM can mirror XInput. Never concatenate both lists.
        return "["+(u>x?legacy:xbox).ToString()+"]";
    }
}
