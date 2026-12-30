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
    EngineStik engine;
    bool foreground,reading,checking;
    void SendInput(){
        string packet=engine.Tick();
        if(packet!=null&&(Bootstrap.check||GetForegroundWindow()==Handle))
            view.CoreWebView2.PostWebMessageAsJson(packet);
    }
    void SuspendInput(){
        foreground=false;
        engine.Suspend();
        view.CoreWebView2.PostWebMessageAsJson("{\"hostActive\":false}");
    }
    void CheckPads(){
        if(checking||reading||IsDisposed||Disposing||view.IsDisposed||view.CoreWebView2==null)return;
        bool active=Visible&&WindowState!=FormWindowState.Minimized&&GetForegroundWindow()==Handle;
        if(!active){
            if(foreground)SuspendInput();
            return;
        }
        reading=true;
        try{
            if(!foreground)view.Focus();
            foreground=true;
            SendInput();
        }finally{reading=false;}
    }
    void EnablePads(){
        pads.Interval=10;
        pads.Tick+=(s,e)=>CheckPads();
        Activated+=(s,e)=>CheckPads();
        Deactivate+=(s,e)=>CheckPads();
        FormClosed+=(s,e)=>pads.Dispose();
        CheckPads();pads.Start();
    }

    // This window reads the PC engine without any JavaScript or Gamepad API.
    void CheckDevices(){
        if(checking||Bootstrap.check||IsDisposed||GetForegroundWindow()!=Handle)return;
        checking=true;
        SuspendInput();
        try{
            using(var panel=new Form())
            using(var refresh=new Timer()){
                panel.Text="Cek stik • Petualangan Si Jenius";
                panel.Font=new Font("Segoe UI",11);
                panel.StartPosition=FormStartPosition.CenterParent;
                panel.ClientSize=new Size(540,390);panel.MinimumSize=new Size(480,340);
                panel.MinimizeBox=false;panel.MaximizeBox=false;
                var info=new Label{Dock=DockStyle.Top,Height=76,Padding=new Padding(14,12,6,6),UseMnemonic=false};
                var list=new TextBox{ReadOnly=true,Multiline=true,ScrollBars=ScrollBars.Vertical,Dock=DockStyle.Fill,BackColor=Color.White,BorderStyle=BorderStyle.None};
                var row=new FlowLayoutPanel{Dock=DockStyle.Bottom,Height=60,Padding=new Padding(8,8,0,0)};
                var next=new Button{Text="Ganti pembaca",AutoSize=true};
                var back=new Button{Text="Kembali",AutoSize=true,DialogResult=DialogResult.OK};
                row.Controls.Add(next);row.Controls.Add(back);
                panel.Controls.Add(list);panel.Controls.Add(info);panel.Controls.Add(row);
                panel.CancelButton=back;panel.AcceptButton=back;
                next.Click+=(s,e)=>engine.NextReader();
                refresh.Interval=15;
                refresh.Tick+=(s,e)=>{
                    if(!panel.Visible||GetForegroundWindow()!=panel.Handle)return;
                    engine.Tick();
                    string text=engine.Driver+"    •    Tekan tombol di tiap stik.\r\nJika tombol tidak muncul, coba ganti pembaca.";
                    if(info.Text!=text)info.Text=text;
                    if(list.Text!=engine.Detail)list.Text=engine.Detail;
                };
                refresh.Start();panel.ShowDialog(this);
            }
        }finally{
            engine.Suspend();checking=false;
            if(!IsDisposed)CheckPads();
        }
    }

    public Game() {
        Text="Petualangan Si Jenius 4.9";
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
            engine=Bootstrap.check?new EngineStik(controllers):new EngineStik(controllers,new WindowsPads(),new XboxPads());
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
                if(command=="diagnostics")BeginInvoke(new Action(CheckDevices));
                if(command=="reader"){engine.NextReader();CheckPads();}
                if(command=="fullscreen")ToggleScreen();
                if(command=="exit")BeginInvoke(new Action(Close));
            };
            web.NavigationCompleted+=Ready;
            web.Navigate(Url);
        } catch(Exception ex) { code=Bootstrap.Fail(ex);Close(); }
    }
    // Self-test uses the same poll, edge detection, transport and input dispatch as normal play.
    void Press(int first,int second,int unused=0){
        controllers.TestInput(0,unused);
        controllers.TestInput(1,first);
        controllers.TestInput(2,second);
        SendInput();
        for(int n=0;n<3;n++)controllers.TestInput(n,0);
        SendInput();
    }
    async Task ExpectPad(string step,string condition){
        for(int attempt=0;attempt<25;attempt++){
            await Task.Delay(16);
            if(await view.CoreWebView2.ExecuteScriptAsync("Boolean("+condition+")")=="true")return;
        }
        string context=await view.CoreWebView2.ExecuteScriptAsync("[stage,modal,menuTarget,hostActive,document.hidden,document.hasFocus(),connected,paired,players.map(p=>[p.cursor,p.log.length,p.lock])]");
        throw new Exception("Pad test "+step+": "+context);
    }
    async Task VerifyControls(){
        const int a=4096,b=8192,start=16,right=8,left=4;
        if(PadReading.Generic(128,0,true)!=2048||PadReading.Generic(2048,0,false)!=128||
           PadReading.Generic(1,0,false)!=a||PadReading.Generic(2,2,true)!=(a|right)||
           PadReading.Generic(512,8,false)!=(start|left))throw new Exception("Windows joystick mapping");
        await view.CoreWebView2.ExecuteScriptAsync("sound=false;musicLevel=0;");
        await ExpectPad("startup","stage==='home'&&$('solo').classList.contains('padFocus')");
        Press(a,0);
        await ExpectPad("first A","modal==='courses'&&menuTarget==='go-geo'");
        Press(a,0);
        await ExpectPad("solo grade","modal==='class'&&menuTarget==='grade4'");
        Press(a,0);Press(a,0);
        await ExpectPad("solo","stage==='ask'&&!duel&&!modal");
        Press(right,0);Press(a,0);
        await ExpectPad("answer","players[0].log[0]?.chosen===1");
        Press(start,0);Press(2,0);Press(a,0);
        await ExpectPad("quit","modal==='quit'&&menuTarget==='back'");
        Press(2,0);Press(a,0);
        await ExpectPad("report","stage==='done'&&!modal");
        Press(b,0);Press(0,2048);
        await ExpectPad("R2 P2","!alternate[0]&&alternate[1]");
        await view.CoreWebView2.ExecuteScriptAsync("$('duel').click();$('go-geo').click()");
        await ExpectPad("waiting","modal==='ready'&&paired[0]===null");
        Press(a,0);Press(a,0);
        await ExpectPad("one pad only","modal==='ready'&&paired[0]!==null&&paired[1]===null");
        Press(0,a);Press(0,0,start);Press(0,0,b);Press(0,0,2048);
        await ExpectPad("third in lobby","modal==='ready'&&paired[0]===connected[1]&&paired[1]===connected[2]&&!alternate[0]&&alternate[1]");
        Press(start,0);
        await ExpectPad("duel","stage==='ask'&&duel&&!modal&&players.length===2");
        Press(0,0,a);Press(0,0,start);Press(0,0,right);
        await ExpectPad("third in duel","!modal&&players.every(p=>!p.lock&&p.cursor===0)");
        Press(512,0);
        await ExpectPad("separate clocks","!players[0].freeze&&players[1].freeze&&players[0].expires-players[1].expires===5000");
        Press(right,0);Press(a,32768);
        await ExpectPad("dual answer","players[0].log[0]?.chosen===1&&players[1].log[0]?.chosen===3");
        SuspendInput();
        PressAfterReturn();
        await ExpectPad("return","modal==='pause'&&hostActive");
        Press(start,0);
        await ExpectPad("resume","!modal&&stage!=='done'");
        controllers.DetachTest(2);SendInput();
        await ExpectPad("disconnect","modal==='pause'&&lost.length>0");
        controllers.AttachTest(2);
        Press(0,a);
        await ExpectPad("reconnect held","modal==='pause'&&connected.length===3&&missingSeat()===1");
        Press(0,a);Press(start,0);
        await ExpectPad("reconnect","!modal&&connected.length===3");
        await view.CoreWebView2.ExecuteScriptAsync("home();$('duel').click();$('go-map').click();$('launch').click()");
        await ExpectPad("mouse launch","duel&&stage==='ask'&&paired.length===2&&paired.every(x=>x===null)&&waitingForPlayers");
        Press(a,0);Press(0,a);
        await ExpectPad("late pair","!waitingForPlayers&&paired.every(Boolean)&&players.every(p=>p.log.length===0)");
        Press(0,0,start);Press(a,8192);
        await ExpectPad("late answers","players[0].log[0]?.chosen===0&&players[1].log[0]?.chosen===1");
        await TestDuelDirections();
        await TestFastDuel();
        await view.CoreWebView2.ExecuteScriptAsync("home()");
        Press(b,0);Press(2,0);
        await ExpectPad("exit","modal==='exitGame'&&menuTarget==='exitNow'");
        Press(b,0);
        await ExpectPad("cancel exit","stage==='home'&&!modal");
        Console.WriteLine("SDL3 END-TO-END: mouse launch, late pair, first A, solo, report, R2, ordered P1 P2, third blocked, two clocks, mixed controls, background, resume, reconnect, exit dialog PASS");
    }
    void PressAfterReturn(){Press(4096,0);}
    async Task TestDuelDirections(){
        var web=view.CoreWebView2;
        await web.ExecuteScriptAsync("home();alternate.fill(false);$('duel').click();$('go-geo').click()");
        Press(4096,0);Press(0,4096);
        await ExpectPad("two normal","paired.every(Boolean)&&document.querySelectorAll('.joined').length===2");
        Press(16,0);
        await ExpectPad("normal launch","stage==='ask'&&!waitingForPlayers&&!players[1].direct");
        Press(0,1);
        await ExpectPad("at top","players.every(p=>p.cursor===0)");
        controllers.TestTilt(2,14000,4000);SendInput();
        controllers.TestTilt(2,27200,3500);SendInput();
        await ExpectPad("P2 analog","players[1].cursor===1&&players[0].cursor===0");
        await Task.Delay(470);
        controllers.TestTilt(2,24000,-28000);SendInput();
        await Task.Delay(265);SendInput();
        await ExpectPad("no repeat or diagonal slide","players[1].cursor===1&&players[0].cursor===0");
        controllers.TestTilt(2,0,0);SendInput();
        controllers.TestTilt(2,0,29400);SendInput();
        controllers.TestTilt(2,0,0);SendInput();
        await ExpectPad("P2 next","players[1].cursor===2");
        await Task.Delay(210);
        controllers.TestTilt(2,0,short.MinValue);SendInput();
        controllers.TestTilt(2,0,0);SendInput();
        await ExpectPad("P2 up","players[1].cursor===1");
        controllers.TestTilt(2,13000,0);SendInput();
        Press(0,2);
        Press(0,2);
        await ExpectPad("D-pad with drift","players[1].cursor===3");
        controllers.TestTilt(2,0,0);SendInput();
        Press(0,2);Press(0,4096);
        await ExpectPad("P2 first answer","players[1].log[0]?.chosen===3&&players[0].log.length===0");
        await web.ExecuteScriptAsync("players[1].due=0;refresh()");
        Press(2,2);Press(4096,4096);
        await ExpectPad("both pressed","players[0].log[0]?.chosen===1&&players[1].log[1]?.chosen===1");
        await web.ExecuteScriptAsync("home();$('duel').click();$('go-map').click()");
        Press(0,4096);Press(4096,0);Press(0,16);
        await ExpectPad("swapped","paired[0]===connected[2]&&paired[1]===connected[1]&&stage==='ask'");
        Press(2,0);Press(4096,0);
        await ExpectPad("P2 swapped","players[1].log[0]?.chosen===1&&!players[0].lock");
        Console.WriteLine("PASS mixed SDL layouts, P2 normal, one step per tilt, D-pad, limits, simultaneous answers, swapped seats");
    }
    async Task TestFastDuel(){
        await view.CoreWebView2.ExecuteScriptAsync("home();alternate.fill(false);$('duel').click();$('go-math').click()");
        controllers.TestTap(1,4096);controllers.TestTap(2,4096);SendInput();
        await ExpectPad("short join","paired.every(Boolean)");
        controllers.TestTap(1,4);controllers.TestTap(2,8);SendInput();
        await ExpectPad("two grades","battleGrades[0]===4&&battleGrades[1]===6");
        controllers.TestTap(1,16);SendInput();
        await ExpectPad("mixed launch","stage==='ask'&&players[0].q.grade===4&&players[1].q.grade===6");
        controllers.TestTap(2,2);controllers.TestTap(2,4096);
        controllers.TestTap(1,4096);controllers.TestTap(0,16);SendInput();
        await ExpectPad("fast A and down-A","!modal&&players[0].log[0]?.chosen===0&&players[1].log[0]?.chosen===1");
        await Task.Delay(560);
        await ExpectPad("second questions","players.every(p=>p.number===2&&!p.lock)");
        controllers.TestState(1,2);controllers.TestState(2,2);SendInput();
        await ExpectPad("hold down","players.every(p=>p.cursor===1)");
        // No host read at neutral. P1 repeats down, P2 reverses then confirms.
        controllers.TestState(1,0);controllers.TestState(2,0);
        controllers.TestState(1,2);controllers.TestTap(2,1);controllers.TestTap(2,4096);
        SendInput();SendInput();
        await ExpectPad("repress and reverse","players[0].cursor===2&&players[0].log.length===1&&players[1].log.length===2&&players[1].log[1].chosen===0");
        controllers.TestState(1,0);controllers.TestTap(1,4096);SendInput();
        await ExpectPad("one answer each","players[0].log.length===2&&players[0].log[1].chosen===2&&players[1].log.length===2");
        await Task.Delay(560);
        await ExpectPad("third questions","players.every(p=>p.number===3&&!p.lock)");
        controllers.TestTilt(1,31000,0);controllers.TestState(1,0);
        controllers.TestTap(1,4096);controllers.TestTap(2,4096);
        controllers.TestTilt(2,0,31000);controllers.TestState(2,0);SendInput();
        await ExpectPad("tilt before A vs A before tilt","players[0].log[2]?.chosen===1&&players[1].log[2]?.chosen===0");
        controllers.TestTilt(1,0,0);controllers.TestTilt(2,0,0);SendInput();
        Console.WriteLine("PASS analog before A and A before analog in one read");
        Console.WriteLine("PASS release-repress and reverse-confirm across reads, held D-pad, both seats");
        Console.WriteLine("PASS SDL short taps between frames, simultaneous join, grade 4 vs 6, P2 down+A, no duplicate");
    }
    async void Ready(object sender, CoreWebView2NavigationCompletedEventArgs e){
        try{
            if(!e.IsSuccess)throw new Exception(e.WebErrorStatus.ToString());
            if(GetForegroundWindow()==Handle)view.Focus();
            if(!Bootstrap.check){EnablePads();return;}
            Console.WriteLine("Windows Gaming Input "+new WindowsPads().Read().Count+", XInput "+new XboxPads().Read().Count);
            for(int n=0;n<3;n++)controllers.AttachTest(n);
            SendInput();
            var web=view.CoreWebView2;
            var initial=await web.ExecuteScriptAsync("JSON.stringify([stage,bank.length,typeof navigator.getGamepads,isSecureContext,document.querySelectorAll('.home .btn').length])");
            Console.WriteLine("MENU "+initial);
            await VerifyControls();
            var result=await web.ExecuteScriptAsync(@"(() => {
                if(stage!=='home'||classSize!==5000||bank.length!==1000||typeof navigator.getGamepads!=='function'||!isSecureContext)return 'init';
                sound=false;musicLevel=0;
                for(const courseId of ['geo','math','ipa','en','id','sejarah','umum','jawa','mix','map','daily']){
                 home();$('solo').click();$('go-'+courseId).click();if(modal!=='class')return 'class '+courseId;$('grade5').click();
                 if(courseId==='jawa'){
                    if(modal!=='pepak'||!document.fonts.check('24px Carakan','ꦧꦸꦏꦸ'))return 'pepak font';
                    $('readPepak').click();$('nextPage').click();$('closeBook').click();$('bab1').click()
                 }
                 $('learn').click();
                 for(let step=1;step<=12;step++){
                    if(stage!=='ask'||turn!==step||document.querySelectorAll('.answer').length!==4)return 'question '+courseId;
                    const o=players[0].q;
                    if(courseId==='jawa'&&(o.chapter!==1||o.course!=='jawa'))return 'pepak';
                    if(step===11&&!o.boss)return 'boss';
                    choose(0,(o.opts.indexOf(o.correct)+(step===12?1:0))%4);
                    if(stage!=='feedback')return 'feedback';
                    feedbackDue=0;refresh();
                 }
                 finish();if(stage!=='done'||players[0].score!==2000||players[0].hits!==11)return 'report';
                 $('again').click();if(turn!==1||players[0].score!==0)return 'reset'
                }
                home();$('solo').click();$('go-geo').click();$('grade4').click();$('survival').click();
                const survivor=players[0];
                for(let n=0;n<21;n++){
                    if(survivor.expires-survivor.q.opened!==20000||survivor.q.boss!==(n===10||n===20))return '20s per question';
                    choose(0,survivor.q.opts.indexOf(survivor.q.correct));feedbackDue=0;refresh();
                }
                for(let n=1;n<=3;n++){
                    survivor.expires=0;refresh();refresh();
                    if(survivor.lives!==3-n||!survivor.log.at(-1).timedOut)return 'timeout';
                    if(n<3&&(stage!=='ask'||survivor.number!==22+n||document.querySelectorAll('#lives .empty').length!==n))return 'hearts';
                    if(n===3&&stage!=='done')return 'last life';
                    feedbackDue=0;refresh();
                }
                if(stage!=='done'||survivor.log.length!==24)return 'survival report';
                home();$('solo').click();$('go-geo').click();$('grade4').click();$('challenge').click();$('hard').click();
                const racer=players[0];
                for(let n=0;n<=16;n++){
                    const rate=(10+Math.min(3,Math.floor(n/5)))/10;
                    if(journey!==racer.speedLevel-1||journeys[journey].bpm!==Math.round(rate*100)||!document.querySelector('.skyBadge'))return 'theme';
                    if(racer.rate!==rate||Math.abs(remainAt(racer.q.opened,racer)-remainAt(racer.q.opened+1000,racer)-1000*rate)>.01)return 'pace';
                    choose(0,racer.q.opts.indexOf(racer.q.correct));feedbackDue=0;refresh();
                }
                home();$('duel').click();$('go-geo').click();$('launch').click();
                if(players.length!==2||document.querySelectorAll('.lane').length!==2)return 'duel';
                if(connected.length!==3)return 'native';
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
            Console.WriteLine("11 ROUTES + BOSS + RESTART + SURVIVAL 20s + HEARTS + PACE + DUEL "+result);
            code=result=="\"PASS\""?0:3;
            Close();
        }catch(Exception ex){code=Bootstrap.Fail(ex);Close();}
    }
}
