package id.petualangan.sijenius.duel;

import android.app.Activity;
import android.os.Bundle;
import android.os.Build;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.webkit.WebSettings;
import android.media.AudioManager;
import java.io.ByteArrayInputStream;
import java.io.IOException;

public final class MainActivity extends Activity {
    private static final String HOME="https://jelajah.invalid/";
    private WebView game;
    private Lokal lokal;
    @Override protected void onActivityResult(int req,int result,android.content.Intent data){
        super.onActivityResult(req,result,data);
        if(req==Lokal.SCAN&&lokal!=null)lokal.scanned(result==RESULT_OK&&data!=null?data.getStringExtra("ruang"):null);
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        getWindow().setStatusBarColor(0xff10385c);
        getWindow().setNavigationBarColor(0xff10385c);
        FrameLayout outer=new FrameLayout(this);
        outer.setBackgroundColor(0xff10385c);
        game=new WebView(this);
        outer.addView(game,new FrameLayout.LayoutParams(-1,-1));
        if(Build.VERSION.SDK_INT>=30) {
            getWindow().setDecorFitsSystemWindows(false);
            outer.setOnApplyWindowInsetsListener((view,insets)->{
                android.graphics.Insets r=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
                view.setPadding(r.left,r.top,r.right,r.bottom);
                return WindowInsets.CONSUMED;
            });
        }
        setContentView(outer);
        game.setBackgroundColor(0xff23b7de);
        game.setOverScrollMode(View.OVER_SCROLL_NEVER);
        game.setVerticalScrollBarEnabled(false);
        game.setHorizontalScrollBarEnabled(false);
        WebSettings s=game.getSettings();
        s.setJavaScriptEnabled(true);
        s.setTextZoom(100);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        s.setBlockNetworkLoads(true);
        s.setCacheMode(WebSettings.LOAD_NO_CACHE);
        s.setDomStorageEnabled(false);
        s.setSupportZoom(false);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        game.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView w,WebResourceRequest r){return true;}
            @Override public WebResourceResponse shouldInterceptRequest(WebView w, WebResourceRequest r){
                if(r.isForMainFrame()&&HOME.equals(r.getUrl().toString())){
                    try{return new WebResourceResponse("text/html","utf-8",getAssets().open("index.html"));}
                    catch(IOException ignored){}
                }
                return new WebResourceResponse("text/plain","utf-8",new ByteArrayInputStream(new byte[0]));
            }
        });
        if(Build.VERSION.SDK_INT>=33) getOnBackInvokedDispatcher().registerOnBackInvokedCallback(0,this::handleBack);
        lokal=new Lokal(this,game);
        game.addJavascriptInterface(lokal,"Lokal");
        game.loadUrl(HOME);
    }
    private void handleBack(){
        game.evaluateJavascript("typeof backInGame==='function' && backInGame()",handled->{
            if(!"true".equals(handled))finish();
        });
    }
    @Override public void onBackPressed(){handleBack();}
    @Override protected void onResume(){
        super.onResume();
        if(game!=null){game.onResume();game.evaluateJavascript("window.gameVisible?.(true)",null);}
    }
    @Override protected void onPause(){
        if(game!=null){game.evaluateJavascript("window.gameVisible?.(false)",null);game.onPause();}
        super.onPause();
    }
    @Override protected void onDestroy(){
        if(lokal!=null)lokal.destroy();
        if(game!=null){((FrameLayout)game.getParent()).removeView(game);game.destroy();game=null;}
        super.onDestroy();
    }
}
