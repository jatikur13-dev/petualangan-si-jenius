using System;
using System.IO;
using System.Drawing;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

internal static class Bootstrap {
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool SetProcessDPIAware();
    internal static bool check;
    internal static byte[] Resource(string name) {
        using (var input = Assembly.GetExecutingAssembly().GetManifestResourceStream(name))
        using (var ms = new MemoryStream()) {
            if(input==null) throw new InvalidDataException(name);
            input.CopyTo(ms);
            return ms.ToArray();
        }
    }
    static Assembly Resolve(object sender, ResolveEventArgs e) {
        var n=new AssemblyName(e.Name).Name;
        if(n!="Microsoft.Web.WebView2.Core" && n!="Microsoft.Web.WebView2.WinForms") return null;
        return Assembly.Load(Resource(n+".dll"));
    }
    [STAThread] static int Main(string[] args) {
        check=args.Length==1 && args[0]=="--uji-lokal";
        try {
            AppDomain.CurrentDomain.AssemblyResolve+=Resolve;
            SetProcessDPIAware();
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            return Run();
        } catch(Exception e) { return Fail(e); }
    }
    [System.Runtime.CompilerServices.MethodImpl(System.Runtime.CompilerServices.MethodImplOptions.NoInlining)]
    static int Run() { using (var f=new Game()) {Application.Run(f);return f.code;} }
    internal static int Fail(Exception e) {
        if(check) Console.Error.WriteLine(e.ToString());
        else MessageBox.Show("Game tidak dapat dibuka. Pastikan Microsoft Edge WebView2 Runtime tersedia, atau buka versi HTML di Edge atau Chrome.\n\n"+e.Message,"Petualangan Si Jenius",MessageBoxButtons.OK,MessageBoxIcon.Warning);
        return 1;
    }
}
internal sealed class Game: Form {
    const string Url="https://jelajah.invalid/";
    readonly WebView2 view=new WebView2();
    readonly Timer guard=new Timer();
    byte[] document;
    Rectangle previous;
    FormWindowState previousState;
    bool fullscreen;
    internal int code;
    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    struct State {
        public uint packet;
        public ushort buttons;
        public byte lt, rt;
        public short x, y, rx, ry;
    }
    [System.Runtime.InteropServices.DllImport("xinput1_4.dll")]
    static extern uint XInputGetState(uint index, out State state);
    readonly Timer pads=new Timer();
    string lastFrame=null;
    string ReadPads(){
        string result="";
        for(uint i=0;i<4;i++){
            State st;
            if(XInputGetState(i,out st)!=0)continue;
            if(result.Length>0)result+=",";
            result+="["+i+","+st.buttons+","+st.x+","+st.y+"]";
        }
        return "["+result+"]";
    }
    void EnablePads(){
        pads.Interval=23;
        pads.Tick+=(s,e)=>{
            if(!ContainsFocus||Form.ActiveForm!=this)return;
            try{
                string frame=ReadPads();
                if(frame!=lastFrame){
                    view.CoreWebView2.PostWebMessageAsJson(frame);
                    lastFrame=frame;
                }
            }catch(DllNotFoundException){pads.Stop();}
             catch(EntryPointNotFoundException){pads.Stop();}
             catch(InvalidOperationException){pads.Stop();}
        };
        FormClosed+=(s,e)=>pads.Dispose();
        pads.Start();
    }

    public Game() {
        Text="Petualangan Si Jenius";
        BackColor=Color.FromArgb(30,174,228);
        StartPosition=FormStartPosition.CenterScreen;
        ClientSize=new Size(1280,720);
        MinimumSize=new Size(760,500);
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        view.Dock=DockStyle.Fill;
        Controls.Add(view);
        if(Bootstrap.check) {
            ShowInTaskbar=false;Opacity=0;code=2;
            guard.Interval=30000;
            guard.Tick+=(s,e)=>{code=Bootstrap.Fail(new TimeoutException("WebView2 initialization"));Close();};
            guard.Start();
        } else WindowState=FormWindowState.Maximized;
        Shown+=LoadGame;
        FormClosed+=(s,e)=>{guard.Dispose();view.Dispose();};
    }
    void ToggleScreen(){
        if(!fullscreen){
            previous=RestoreBounds;previousState=WindowState;
            WindowState=FormWindowState.Normal;
            FormBorderStyle=FormBorderStyle.None;
            Bounds=Screen.FromControl(this).Bounds;
        }else{
            FormBorderStyle=FormBorderStyle.Sizable;Bounds=previous;WindowState=previousState;
        }
        fullscreen=!fullscreen;
        view.Focus();
    }
    async void LoadGame(object sender,EventArgs e){
        try {
            string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"PetualanganSiJenius");
            string dllDir=Path.Combine(root,"WebView2-1.0.4402.50-x64");
            Directory.CreateDirectory(dllDir);
            string loader=Path.Combine(dllDir,"WebView2Loader.dll");
            byte[] expected=Bootstrap.Resource("WebView2Loader.dll");
            if(!File.Exists(loader)){
                using(var file=new FileStream(loader,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                    file.Write(expected,0,expected.Length);
            }
            if(!System.Linq.Enumerable.SequenceEqual(expected,File.ReadAllBytes(loader)))throw new InvalidDataException("WebView2Loader.dll tidak sesuai dengan paket.");
            CoreWebView2Environment.SetLoaderDllFolderPath(dllDir);
            document=Bootstrap.Resource("game.html");
            view.CreationProperties=new CoreWebView2CreationProperties {
                UserDataFolder=Path.Combine(root,"WebView"),IsInPrivateModeEnabled=true,
                AdditionalBrowserArguments="--disable-background-networking --disable-component-update --autoplay-policy=no-user-gesture-required"
            };
            await view.EnsureCoreWebView2Async(null);
            var web=view.CoreWebView2;
            web.Settings.AreDefaultContextMenusEnabled=false;
            web.Settings.AreDevToolsEnabled=false;
            web.Settings.IsZoomControlEnabled=false;
            web.Settings.IsStatusBarEnabled=false;
            web.Settings.IsBuiltInErrorPageEnabled=false;
            web.Settings.AreBrowserAcceleratorKeysEnabled=false;
            web.Settings.IsGeneralAutofillEnabled=false;
            web.Settings.IsPasswordAutosaveEnabled=false;
            web.NewWindowRequested+=(s,a)=>{a.Handled=true;};
            web.NavigationStarting+=(s,a)=>{a.Cancel=a.Uri!=Url;};
            web.AddWebResourceRequestedFilter("*",CoreWebView2WebResourceContext.All);
            web.WebResourceRequested+=(s,a)=>{
                bool match=a.Request.Uri==Url;
                a.Response=web.Environment.CreateWebResourceResponse(
                    match?new MemoryStream(document,false):new MemoryStream(new byte[0]),
                    match?200:404,match?"OK":"Not Found","Content-Type: text/html; charset=utf-8\r\nCache-Control: no-store");
            };
            web.WebMessageReceived+=(s,a)=>{if(a.Source==Url && a.TryGetWebMessageAsString()=="fullscreen") ToggleScreen();};
            web.NavigationCompleted+=Ready;
            web.Navigate(Url);
        } catch(Exception ex) { code=Bootstrap.Fail(ex);Close(); }
    }
    async void Ready(object sender, CoreWebView2NavigationCompletedEventArgs e){
        try{
            if(!e.IsSuccess)throw new Exception(e.WebErrorStatus.ToString());
            view.Focus();
            if(!Bootstrap.check){EnablePads();return;}
            try{Console.WriteLine("XInput controllers present "+(ReadPads().Split('[').Length-2));}catch(Exception){Console.WriteLine("XInput unavailable");}
            var web=view.CoreWebView2;
            var initial=await web.ExecuteScriptAsync("JSON.stringify([stage,bank.length,typeof navigator.getGamepads,isSecureContext,document.querySelectorAll('.home .btn').length])");
            Console.WriteLine("MENU "+initial);
            var result=await web.ExecuteScriptAsync(@"(() => {
                if(stage!=='home'||bank.length!==1000||typeof navigator.getGamepads!=='function'||!isSecureContext)return 'init';
                sound=false;musicLevel=0;
                for(const courseId of ['geo','math','ipa','en','id','sejarah','umum','mix','map','daily']){
                 home();$('solo').click();$('go-'+courseId).click();if(modal==='class')$('grade5').click();
                 $('learn').click();
                 for(let step=1;step<=12;step++){
                    if(stage!=='ask'||turn!==step||document.querySelectorAll('.answer').length!==5)return 'question '+courseId;
                    const o=players[0].q;
                    if(step===11&&!o.boss)return 'boss';
                    choose(0,(o.opts.indexOf(o.correct)+(step===12?1:0))%5);
                    if(stage!=='feedback')return 'feedback';
                    feedbackDue=0;refresh();
                 }
                 finish();if(stage!=='done'||players[0].score!==2000||players[0].hits!==11)return 'report';
                 $('again').click();if(turn!==1||players[0].score!==0)return 'reset'
                }
                home();$('duel').click();$('go-geo').click();$('launch').click();
                if(players.length!==2||document.querySelectorAll('.lane').length!==2)return 'duel';
                readNative([[0,0,0,0],[1,0,0,0]]);
                if(nativePads.length!==2)return 'native';
                if(players[0].q.id===players[1].q.id)return 'duplicate';
                const still=players[1].q;
                choose(0,1);if(!players[0].lock||players[1].lock||stage!=='ask')return 'lock';
                players[0].due=0;refresh();if(players[0].lock||players[1].q!==still)return 'independent';
                choose(1,4);if(stage!=='ask'||!players[1].lock||players[1].q.chosen!==4)return 'lock2';
                finish();if(!$('report1'))return 'duel report';
                return 'PASS';
            })()");
            Console.WriteLine("10 ROUTES + BOSS + RESTART + DUEL "+result);
            code=result=="\"PASS\""?0:3;
            Close();
        }catch(Exception ex){code=Bootstrap.Fail(ex);Close();}
    }
}
