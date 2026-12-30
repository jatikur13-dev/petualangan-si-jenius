package id.petualangan.sijenius.duel;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Bitmap;
import android.util.Base64;
import android.webkit.JavascriptInterface;
import android.webkit.WebView;
import com.google.zxing.BarcodeFormat;
import com.google.zxing.common.BitMatrix;
import com.google.zxing.qrcode.QRCodeWriter;
import java.net.*;
import java.io.*;
import java.security.SecureRandom;
import java.util.*;
import java.util.concurrent.*;
import org.json.JSONArray;

final class Lokal {
    static final int SCAN=71,PORT=42581;
    private final Activity ctx;
    private final WebView web;
    private volatile Session active;
    private volatile boolean destroyed;
    private final ScheduledExecutorService writer=Executors.newSingleThreadScheduledExecutor();
    Lokal(Activity a,WebView w){ctx=a;web=w;}
    private void event(Session owner,String type,Object... items){
        JSONArray arr=new JSONArray().put(type);
        for(Object item:items)arr.put(item);
        ctx.runOnUiThread(()->{
            if(!destroyed&&(owner==null||active==owner))
                web.evaluateJavascript("window.lanEvent.apply(null,"+arr.toString()+")",null);
        });
    }
    static boolean local(String ip){
        if(ip==null||!ip.matches("[0-9]{1,3}(\\.[0-9]{1,3}){3}"))return false;
        String[] fields=ip.split("\\.");
        for(String field:fields)if(Integer.parseInt(field)>255||!Integer.toString(Integer.parseInt(field)).equals(field))return false;
        int a=Integer.parseInt(fields[0]),b=Integer.parseInt(fields[1]);
        return a==10||a==192&&b==168||a==172&&b>=16&&b<=31;
    }
    private static List<InterfaceAddress> addresses()throws IOException {
        List<InterfaceAddress> all=new ArrayList<>();
        for(NetworkInterface n:Collections.list(NetworkInterface.getNetworkInterfaces())){
            String name=n.getName().toLowerCase(Locale.US);
            if(!name.matches("(wlan|wifi|ap|swlan|softap|eth|br|bt-pan|bnep|bridge|p2p|rndis|wl|sap).*"))continue;
            for(InterfaceAddress i:n.getInterfaceAddresses()){
                if(i.getAddress() instanceof Inet4Address&&local(i.getAddress().getHostAddress())&&i.getNetworkPrefixLength()>0)all.add(i);
            }
        }
        all.sort(Comparator.comparingInt(a->a.getAddress().getHostAddress().startsWith("192.168.")?0:1));
        return all;
    }
    static boolean sameNet(InterfaceAddress i,InetAddress a){
        byte[] x=i.getAddress().getAddress(),y=a.getAddress();
        if(x.length!=4||y.length!=4||Arrays.equals(x,y))return false;
        for(int b=0;b<i.getNetworkPrefixLength();b++)if(((x[b/8]^y[b/8])&(128>>(b%8)))!=0)return false;
        return true;
    }
    static String qr(String code)throws Exception{
        BitMatrix b=new QRCodeWriter().encode(code,BarcodeFormat.QR_CODE,410,410);
        Bitmap img=Bitmap.createBitmap(410,410,Bitmap.Config.ARGB_8888);
        int[] pixels=new int[410*410];
        for(int y=0;y<410;y++)for(int x=0;x<410;x++)pixels[410*y+x]=b.get(x,y)?0xff0a2342:0xffffffff;
        img.setPixels(pixels,0,410,0,0,410,410);
        ByteArrayOutputStream bytes=new ByteArrayOutputStream();
        img.compress(Bitmap.CompressFormat.PNG,100,bytes);img.recycle();
        return Base64.encodeToString(bytes.toByteArray(),Base64.NO_WRAP);
    }
    @JavascriptInterface public void scan(){ctx.runOnUiThread(()->ctx.startActivityForResult(new Intent(ctx,Pindai.class),SCAN));}
    void scanned(String code){
        String[] a=code==null?new String[0]:code.split("\\|");
        if(a.length==3&&"SJ41".equals(a[0])&&local(a[1])&&a[2].matches("[0-9]{6}"))event(null,"scanned",a[1],a[2]);
        else event(null,"scanFail");
    }
    @JavascriptInterface public synchronized void end(){
        Session prev=active;active=null;
        if(prev!=null)writer.execute(prev::stop);
    }
    @JavascriptInterface public synchronized void host(int which){begin(null,null,which);}
    @JavascriptInterface public synchronized void join(String ip,String pin){begin(ip,pin,-1);}
    private void begin(String ip,String pin,int which){
        end();Session s=new Session();active=s;
        writer.execute(()->{if(active==s)new Thread(()->s.run(ip,pin,which),"DuelLokal").start();});
    }
    @JavascriptInterface public void send(String line){
        Session s=active;
        if(s!=null&&line!=null&&line.matches("[a-zA-Z0-9|]{1,64}"))writer.execute(()->s.write(line));
    }
    synchronized void destroy(){destroyed=true;end();writer.shutdown();}
    private static void close(Closeable c){try{if(c!=null)c.close();}catch(IOException ignored){}}
    private static String read(InputStream in)throws IOException{
        StringBuilder b=new StringBuilder();
        for(int i=0;i<=64;i++){
            int ch=in.read();
            if(ch==10)return b.toString();
            if(ch<32||ch>126)throw new IOException();
            b.append((char)ch);
        }
        throw new IOException();
    }
    private static void line(Socket c,String text)throws IOException{
        OutputStream o=c.getOutputStream();
        o.write((text+"\n").getBytes("US-ASCII"));o.flush();
    }
    private final class Session {
        volatile Socket peer;
        volatile ServerSocket server;
        volatile ScheduledFuture<?> beat;
        void stop(){if(beat!=null)beat.cancel(false);close(server);close(peer);}
        void write(String text){try{if(peer!=null)line(peer,text);}catch(IOException problem){close(peer);}}
        void run(String ip,String code,int which){
            try{
                List<InterfaceAddress> choices=addresses();
                if(which>=0){
                    InterfaceAddress addr=choices.get(which%choices.size());
                    String localIP=addr.getAddress().getHostAddress();
                    String pin=Integer.toString(100000+new SecureRandom().nextInt(900000));
                    server=new ServerSocket();server.setReuseAddress(true);
                    server.bind(new InetSocketAddress(addr.getAddress(),PORT),2);
                    server.setSoTimeout(360000);
                    event(this,"open",localIP,pin,qr("SJ41|"+localIP+"|"+pin),choices.size());
                    for(int attempt=0;attempt<10&&active==this;attempt++){
                        Socket c=server.accept();
                        try{
                            c.setSoTimeout(3000);
                            if(sameNet(addr,c.getInetAddress())&&("SJ41|"+pin).equals(read(c.getInputStream()))){
                                peer=c;line(peer,"OK41");break;
                            }
                        }catch(IOException ignored){}
                        close(c);
                    }
                    close(server);
                    if(peer==null||active!=this)return;
                }else{
                    if(!local(ip)||code==null||!code.matches("[0-9]{6}"))throw new IOException();
                    InetAddress dest=InetAddress.getByName(ip);InterfaceAddress addr=null;
                    for(InterfaceAddress i:choices)if(sameNet(i,dest)){addr=i;break;}
                    if(addr==null)throw new IOException();
                    peer=new Socket();peer.bind(new InetSocketAddress(addr.getAddress(),0));
                    peer.connect(new InetSocketAddress(dest,PORT),4800);peer.setSoTimeout(4000);
                    line(peer,"SJ41|"+code);
                    if(!"OK41".equals(read(peer.getInputStream())))throw new IOException();
                }
                if(active!=this)return;
                peer.setTcpNoDelay(true);peer.setSoTimeout(13000);
                beat=writer.scheduleAtFixedRate(()->write("beat"),3,3,TimeUnit.SECONDS);
                event(this,"peer");
                InputStream in=new BufferedInputStream(peer.getInputStream());
                long then=System.nanoTime();int count=0;
                while(active==this){
                    String msg=read(in);
                    if(System.nanoTime()-then>1000000000L){then=System.nanoTime();count=0;}
                    if(++count>24||!msg.matches("[a-zA-Z0-9|]{1,64}"))throw new IOException();
                    if(!msg.equals("beat"))event(this,"data",msg);
                }
            }catch(Exception ignored){}finally{stop();event(this,"error");}
        }
    }
}

