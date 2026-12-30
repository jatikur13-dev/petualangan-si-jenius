param([string]$Html="test.html",[string]$Output="SiJenius-test.exe")
$ErrorActionPreference='Stop'
if(Test-Path -LiteralPath $Output){throw "Keluaran sudah ada"}
if(-not (Test-Path -LiteralPath $Html)){throw "HTML tidak ada"}
$fx='C:\Windows\Microsoft.NET\Framework64\v4.0.30319'
$metadata=Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\UnionMetadata' -Directory | Where-Object { $_.Name -match '^10\.0\.\d+\.\d+$' -and (Test-Path (Join-Path $_.FullName 'Windows.winmd')) } | Sort-Object {[version]$_.Name} -Descending | Select-Object -First 1
$facade=Join-Path $env:WINDIR 'Microsoft.NET\assembly\GAC_MSIL\System.Runtime\v4.0_4.0.0.0__b03f5f7f11d50a3a\System.Runtime.dll'
if(!$metadata -or !(Test-Path -LiteralPath $facade)){throw 'Dibutuhkan Windows SDK 10 dan .NET Framework'}
$items=@('Microsoft.Web.WebView2.Core.dll','Microsoft.Web.WebView2.WinForms.dll','WebView2Loader.dll')
$options=@('/nologo','/target:winexe','/platform:x64','/optimize+','/codepage:65001','/win32icon:game.ico','/r:System.Windows.Forms.dll','/r:System.Drawing.dll','/r:System.Core.dll',"/out:$Output","/resource:$Html,game.html")
$options+=@("/r:$($metadata.FullName)\Windows.winmd","/r:$facade","/r:$fx\System.Runtime.WindowsRuntime.dll",'/r:System.Web.Extensions.dll')
$options+='/resource:data\SDL3.dll,SDL3.dll'
$options+='/resource:data\SDL3-LICENSE.txt,SDL3-LICENSE.txt'
foreach($item in $items){
  $options+="/resource:data\$item,$item"
  if($item -ne 'WebView2Loader.dll'){$options+="/r:data\$item"}
}
& 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe' @options Nusantara.cs EngineStik.cs WindowsPads.cs Stik.cs
if($LASTEXITCODE -ne 0){throw 'Kompilasi gagal'}
Get-Item -LiteralPath $Output | Select-Object Name,Length
