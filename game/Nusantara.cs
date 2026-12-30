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
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr GetForegroundWindow();
    readonly Stik controllers=new Stik();
    readonly Timer pads=new Timer();
    string lastFrame=null;
    bool foreground,wasActive;
    void SendPadMessage(bool active,string frame,bool reset){
        view.CoreWebView2.PostWebMessageAsJson("{\"hostActive\":"+(active?"true":"false")+
            ",\"reset\":"+(reset?"true":"false")+",\"frames\":"+frame+"}");
    }
    void CheckPads(){
        if(IsDisposed||Disposing||view.IsDisposed||view.CoreWebView2==null)return;
        bool active=Visible&&WindowState!=FormWindowState.Minimized&&GetForegroundWindow()==Handle;
        if(!active){
            if(foreground)SendPadMessage(false,"[]",false);
            foreground=false;lastFrame=null;
            return;
        }
        // WebView2 may have keyboard focus in its own child HWND. The active
        // top-level window determines which game receives the controller.
        if(!foreground)view.Focus();
        string frame=controllers.Read();
        if(GetForegroundWindow()!=Handle)return;
        if(frame!=lastFrame||!foreground){
            SendPadMessage(true,frame,!foreground&&wasActive);
            lastFrame=frame;
        }
        foreground=wasActive=true;
    }
    void EnablePads(){
        pads.Interval=15;
        pads.Tick+=(s,e)=>CheckPads();
        Activated+=(s,e)=>CheckPads();
        Deactivate+=(s,e)=>CheckPads();
        FormClosed+=(s,e)=>pads.Dispose();
        CheckPads();pads.Start();
    }

    public Game() {
        Text="Petualangan Si Jenius 4.3";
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
        FormClosed+=(s,e)=>{guard.Dispose();controllers.Dispose();view.Dispose();};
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
            controllers.Initialize(root);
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
            web.WebMessageReceived+=(s,a)=>{
                if(a.Source!=Url||GetForegroundWindow()!=Handle||Bootstrap.check)return;
                var command=a.TryGetWebMessageAsString();
                if(command=="fullscreen")ToggleScreen();
                if(command=="exit")BeginInvoke(new Action(Close));
            };
            web.NavigationCompleted+=Ready;
            web.Navigate(Url);
        } catch(Exception ex) { code=Bootstrap.Fail(ex);Close(); }
    }
    // Exercise the same WebView message path as a physical controller. These
    // inputs stay in the invisible self-test window and never reach Windows.
    void Press(int first,int second,int unused=0){
        SendPadMessage(true,"[[7,"+unused+",0,0],[0,"+first+",0,0],[1,"+second+",0,0]]",false);
        SendPadMessage(true,"[[7,0,0,0],[0,0,0,0],[1,0,0,0]]",false);
    }
    async Task ExpectPad(string step,string condition){
        for(int attempt=0;attempt<25;attempt++){
            await Task.Delay(16);
            if(await view.CoreWebView2.ExecuteScriptAsync("Boolean("+condition+")")=="true")return;
        }
        string context=await view.CoreWebView2.ExecuteScriptAsync("[stage,modal,menuTarget,hostActive,document.hidden,document.hasFocus(),connected]");
        throw new Exception("Pad test "+step+": "+context);
    }
    async Task VerifyControls(){
        const int a=4096,b=8192,start=16,right=8,left=4;
        if(Stik.Buttons(128,0,true)!=2048||Stik.Buttons(2048,0,false)!=128||
           Stik.Buttons(1,0,false)!=a||Stik.Buttons(2,2,true)!=(a|right)||
           Stik.Buttons(512,8,false)!=(start|left))throw new Exception("Windows joystick mapping");
        await view.CoreWebView2.ExecuteScriptAsync("sound=false;musicLevel=0;");
        await ExpectPad("startup","stage==='home'&&$('solo').classList.contains('padFocus')");
        Press(a,0);
        await ExpectPad("first A","modal==='courses'&&menuTarget==='go-geo'");
        Press(a,0);Press(a,0);
        await ExpectPad("solo","stage==='ask'&&!duel&&!modal");
        Press(right,0);Press(a,0);
        await ExpectPad("answer","players[0].log[0]?.chosen===1");
        Press(start,0);Press(right,0);Press(a,0);
        await ExpectPad("quit","modal==='quit'&&menuTarget==='back'");
        Press(right,0);Press(a,0);
        await ExpectPad("report","stage==='done'&&!modal");
        Press(b,0);Press(0,2048);
        await ExpectPad("R2 P2","!alternate[0]&&alternate[1]");
        Press(right,0);Press(a,0);Press(a,0);
        await ExpectPad("waiting","modal==='ready'&&paired[0]===null");
        Press(a,0);Press(a,0);
        await ExpectPad("one pad only","modal==='ready'&&paired[0]!==null&&paired[1]===null");
        Press(0,a);Press(0,0,start);Press(0,0,b);Press(0,0,2048);
        await ExpectPad("third in lobby","modal==='ready'&&paired.join(',')==='s0,s1'&&!alternate[0]&&alternate[1]");
        Press(start,0);
        await ExpectPad("duel","stage==='ask'&&duel&&!modal&&players.length===2");
        Press(0,0,a);Press(0,0,start);Press(0,0,right);
        await ExpectPad("third in duel","!modal&&players.every(p=>!p.lock&&p.cursor===0)");
        Press(512,0);
        await ExpectPad("separate clocks","!players[0].freeze&&players[1].freeze&&players[0].expires-players[1].expires===5000");
        Press(right,0);Press(a,32768);
        await ExpectPad("dual answer","players[0].log[0]?.chosen===1&&players[1].log[0]?.chosen===3");
        SendPadMessage(false,"[]",false);
        PressAfterReturn();
        await ExpectPad("return","modal==='pause'&&hostActive");
        Press(start,0);
        await ExpectPad("resume","!modal&&stage!=='done'");
        SendPadMessage(true,"[[7,0,0,0],[0,0,0,0]]",false);
        await ExpectPad("disconnect","modal==='pause'&&lost.length>0");
        Press(0,a);
        await ExpectPad("reconnect held","modal==='pause'&&connected.length===3");
        Press(start,0);
        await ExpectPad("reconnect","!modal&&connected.length===3");
        await view.CoreWebView2.ExecuteScriptAsync("home()");
        Press(b,0);Press(right,0);
        await ExpectPad("exit","modal==='exitGame'&&menuTarget==='exitNow'");
        Press(b,0);
        await ExpectPad("cancel exit","stage==='home'&&!modal");
        Console.WriteLine("PAD ONLY: first A, solo, report, R2, ordered P1 P2, third blocked, two clocks, mixed controls, background, resume, reconnect, exit dialog PASS");
    }
    void PressAfterReturn(){
        SendPadMessage(true,"[[0,4096,0,0],[1,0,0,0]]",true);
        SendPadMessage(true,"[[0,0,0,0],[1,0,0,0]]",false);
    }
    async void Ready(object sender, CoreWebView2NavigationCompletedEventArgs e){
        try{
            if(!e.IsSuccess)throw new Exception(e.WebErrorStatus.ToString());
            if(GetForegroundWindow()==Handle)view.Focus();
            if(!Bootstrap.check){EnablePads();return;}
            Console.WriteLine("Windows pads present "+(controllers.Read().Split('[').Length-2));
            controllers.TestDevices();
            var web=view.CoreWebView2;
            var initial=await web.ExecuteScriptAsync("JSON.stringify([stage,bank.length,typeof navigator.getGamepads,isSecureContext,document.querySelectorAll('.home .btn').length])");
            Console.WriteLine("MENU "+initial);
            await VerifyControls();
            var result=await web.ExecuteScriptAsync(@"(() => {
                if(stage!=='home'||bank.length!==1000||typeof navigator.getGamepads!=='function'||!isSecureContext)return 'init';
                sound=false;musicLevel=0;
                for(const courseId of ['geo','math','ipa','en','id','sejarah','umum','mix','map','daily']){
                 home();$('solo').click();$('go-'+courseId).click();if(modal==='class')$('grade5').click();
                 $('learn').click();
                 for(let step=1;step<=12;step++){
                    if(stage!=='ask'||turn!==step||document.querySelectorAll('.answer').length!==4)return 'question '+courseId;
                    const o=players[0].q;
                    if(step===11&&!o.boss)return 'boss';
                    choose(0,(o.opts.indexOf(o.correct)+(step===12?1:0))%4);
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
                choose(1,3);if(stage!=='ask'||!players[1].lock||players[1].q.chosen!==3)return 'lock2';
                players[0].expires=0;refresh();
                if(!players[0].finished||players[1].finished||stage!=='ask')return 'timeout1';
                players[1].expires=0;players[1].due=0;refresh();
                if(!document.getElementById('report1'))return 'duel report';
                return 'PASS';
            })()");
            Console.WriteLine("10 ROUTES + BOSS + RESTART + DUEL "+result);
            code=result=="\"PASS\""?0:3;
            Close();
        }catch(Exception ex){code=Bootstrap.Fail(ex);Close();}
    }
}
