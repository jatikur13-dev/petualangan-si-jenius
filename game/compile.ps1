param([string]$Html="test.html",[string]$Output="SiJenius-test.exe")
$ErrorActionPreference='Stop'
if(Test-Path -LiteralPath $Output){throw "Keluaran sudah ada"}
if(-not (Test-Path -LiteralPath $Html)){throw "HTML tidak ada"}
$items=@('Microsoft.Web.WebView2.Core.dll','Microsoft.Web.WebView2.WinForms.dll','WebView2Loader.dll')
$options=@('/nologo','/target:winexe','/platform:x64','/optimize+','/codepage:65001','/win32icon:game.ico','/r:System.Windows.Forms.dll','/r:System.Drawing.dll','/r:System.Core.dll',"/out:$Output","/resource:$Html,game.html")
$options+='/resource:data\SDL3.dll,SDL3.dll'
$options+='/resource:data\SDL3-LICENSE.txt,SDL3-LICENSE.txt'
foreach($item in $items){
  $options+="/resource:data\$item,$item"
  if($item -ne 'WebView2Loader.dll'){$options+="/r:data\$item"}
}
& 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe' @options Nusantara.cs Stik.cs
if($LASTEXITCODE -ne 0){throw 'Kompilasi gagal'}
Get-Item -LiteralPath $Output | Select-Object Name,Length
