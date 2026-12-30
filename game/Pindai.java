package id.petualangan.sijenius.duel;

import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.ImageFormat;
import android.hardware.Camera;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import com.google.zxing.*;
import com.google.zxing.common.HybridBinarizer;
import com.google.zxing.qrcode.QRCodeReader;

@SuppressWarnings("deprecation")
public final class Pindai extends Activity implements SurfaceHolder.Callback,Camera.PreviewCallback {
    private Camera cam;
    private SurfaceView preview;
    private TextView note;
    private boolean ready,active,returned;
    private long last;
    @Override public void onCreate(Bundle b){
        super.onCreate(b);
        LinearLayout box=new LinearLayout(this);box.setOrientation(LinearLayout.VERTICAL);
        box.setGravity(Gravity.CENTER);box.setBackgroundColor(0xff10385c);box.setPadding(28,74,28,74);
        note=new TextView(this);note.setText("Pindai QR ruang duel\nArahkan kamera ke layar temanmu.");
        note.setGravity(Gravity.CENTER);note.setTextSize(20);note.setTextColor(0xffffffff);
        box.addView(note,-1,-2);
        preview=new SurfaceView(this);preview.getHolder().addCallback(this);
        box.addView(preview,new LinearLayout.LayoutParams(-1,0,1));
        Button back=new Button(this);back.setText("Kembali dan ketik PIN");back.setOnClickListener(v->finish());
        box.addView(back,-1,-2);setContentView(box);
        if(!allowed())requestPermissions(new String[]{android.Manifest.permission.CAMERA},9);
    }
    private boolean allowed(){return checkSelfPermission(android.Manifest.permission.CAMERA)==PackageManager.PERMISSION_GRANTED;}
    @Override public void onRequestPermissionsResult(int r,String[] p,int[] g){if(allowed())open();else finish();}
    @Override public void onResume(){super.onResume();active=true;open();}
    @Override public void onPause(){active=false;stop();super.onPause();}
    public void surfaceCreated(SurfaceHolder h){ready=true;open();}
    public void surfaceChanged(SurfaceHolder h,int f,int w,int t){}
    public void surfaceDestroyed(SurfaceHolder h){ready=false;stop();}
    private void stop(){if(cam!=null){cam.setPreviewCallback(null);cam.stopPreview();cam.release();cam=null;}}
    private void open(){
        if(!active||!ready||!allowed()||cam!=null||returned)return;
        try{
            Camera.CameraInfo info=new Camera.CameraInfo();int id=0;
            for(int n=0;n<Camera.getNumberOfCameras();n++){
                Camera.getCameraInfo(n,info);if(info.facing==Camera.CameraInfo.CAMERA_FACING_BACK){id=n;break;}
            }
            Camera.getCameraInfo(id,info);
            cam=Camera.open(id);Camera.Parameters p=cam.getParameters();p.setPreviewFormat(ImageFormat.NV21);
            Camera.Size best=null;
            for(Camera.Size s:p.getSupportedPreviewSizes()){
                if(best==null||Math.abs(s.width-960)<Math.abs(best.width-960))best=s;
            }
            if(best!=null)p.setPreviewSize(best.width,best.height);
            if(p.getSupportedFocusModes().contains(Camera.Parameters.FOCUS_MODE_CONTINUOUS_PICTURE))p.setFocusMode(Camera.Parameters.FOCUS_MODE_CONTINUOUS_PICTURE);
            cam.setParameters(p);int angle=(info.orientation-getWindowManager().getDefaultDisplay().getRotation()*90+360)%360;
            cam.setDisplayOrientation(angle);
            cam.setPreviewDisplay(preview.getHolder());cam.setPreviewCallback(this);cam.startPreview();
        }catch(Exception e){stop();finish();}
    }
    static String decode(byte[] data,int w,int h){
        try{
            PlanarYUVLuminanceSource src=new PlanarYUVLuminanceSource(data,w,h,0,0,w,h,false);
            return new QRCodeReader().decode(new BinaryBitmap(new HybridBinarizer(src))).getText();
        }catch(Exception e){return null;}
    }
    public void onPreviewFrame(byte[] data,Camera c){
        long now=android.os.SystemClock.elapsedRealtime();
        if(returned||cam!=c||now-last<250)return;
        last=now;Camera.Size s=cam.getParameters().getPreviewSize();
        String msg=decode(data,s.width,s.height);
        if(msg==null)return;
        if(!msg.matches("SJ41\\|[0-9.]{7,15}\\|[0-9]{6}")){note.setText("Gunakan QR dari menu Buat ruang.");return;}
        returned=true;setResult(RESULT_OK,new Intent().putExtra("ruang",msg));finish();
    }
}

