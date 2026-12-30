import sys,os,subprocess,zipfile,hashlib,shutil
from pathlib import Path
jdk=Path('C:/Program Files/Android/Android Studio/jbr')
sdk=Path.home()/'AppData/Local/Android/Sdk'
tools=sdk/'build-tools/36.0.0'
jar=sdk/'platforms/android-35/android.jar'
java=jdk/'bin/java.exe'
javac=jdk/'bin/javac.exe'
os.environ['JAVA_HOME']=str(jdk)
def run(*args,**kw):
    return subprocess.run(list(map(str,args)),check=True,**kw)
stage=Path(sys.argv[2])
page=Path(sys.argv[1])
apk=stage/'Petualangan-Si-Jenius-4.1.apk'
stage.mkdir()
for d in ['classes','dex','assets']:(stage/d).mkdir()
shutil.copyfile(page,stage/'assets/index.html')
run(tools/'aapt2.exe','compile','--dir','res','-o',stage/'res.zip')
run(tools/'aapt2.exe','link','-I',jar,'--manifest','AndroidManifest.xml','-A',stage/'assets','-o',stage/'res.apk',stage/'res.zip')
qr='zxing-3.5.3.jar'
assert hashlib.sha256(Path(qr).read_bytes()).hexdigest()=='8d8064c1636fdaef7189dd9055c7d59950a8940a12f2293956446ec3c109fd82'
run(javac,'-encoding','utf-8','--release','8','-Xlint:-options','-classpath',str(jar)+';'+qr,'-d',stage/'classes','MainActivity.java','Lokal.java','Pindai.java')
run(java,'-Xmx512m','-cp',tools/'lib/d8.jar','com.android.tools.r8.D8','--release','--min-api','26','--lib',jar,'--output',stage/'dex',qr,*list((stage/'classes').rglob('*.class')))
with zipfile.ZipFile(stage/'res.apk','a') as z:z.write(stage/'dex/classes.dex','classes.dex',compress_type=zipfile.ZIP_DEFLATED)
run(tools/'zipalign.exe','-p','4',stage/'res.apk',stage/'aligned.apk')
switches=['--add-exports','java.base/sun.security.tools.keytool=ALL-UNNAMED','--add-exports','java.base/sun.security.x509=ALL-UNNAMED','-cp',str(tools/'lib/apksigner.jar')+';'+str(stage)]
run(javac,*switches,'-d',stage,'LocalPackage.java')
run(java,*switches,'LocalPackage',stage/'aligned.apk',apk)
run(java,'-jar',tools/'lib/apksigner.jar','verify','--verbose',apk)
run(tools/'zipalign.exe','-c','4',apk)
data=run(tools/'aapt.exe','dump','badging',apk,stdout=subprocess.PIPE).stdout.decode('utf8')
print('\n'.join(t for t in data.splitlines() if t.startswith(('package:','sdkVersion:','targetSdkVersion:','uses-permission:','launchable-activity:'))))
assert {s.split("'")[1] for s in data.splitlines() if s.startswith('uses-permission:')}=={'android.permission.INTERNET','android.permission.CAMERA'}
with zipfile.ZipFile(apk) as z:
    assert z.testzip() is None and z.read('assets/index.html')==page.read_bytes()
    print(z.namelist())
print('apk bytes',apk.stat().st_size,'MD5',hashlib.md5(apk.read_bytes()).hexdigest(),'SHA256',hashlib.sha256(apk.read_bytes()).hexdigest())

