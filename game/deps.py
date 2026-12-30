"""Siapkan dependensi Windows atau Android. Jalankan dari direktori game."""
import argparse
import hashlib
import io
from pathlib import Path
from urllib.request import urlopen
from zipfile import ZipFile

PACKAGES = {
    'sdl': (
        'https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/SDL3-3.4.22-win32-x64.zip',
        '274a51d063f1e66dc4a529af80e52e5f9de382be3f045b84f0560d76b277f417',
    ),
    'windows': (
        'https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.4402.50/microsoft.web.webview2.1.0.4402.50.nupkg',
        'ce932a5fc2e49a050839434eec3d31f8ff0b7cb8e2ffcc79cb541b256f4b1f2b',
    ),
    'android': (
        'https://repo.maven.apache.org/maven2/com/google/zxing/core/3.5.3/core-3.5.3.jar',
        '8d8064c1636fdaef7189dd9055c7d59950a8940a12f2293956446ec3c109fd82',
    ),
}

def install(dest, data):
    if dest.exists():
        if dest.read_bytes() != data:
            raise FileExistsError(f'Berkas yang berbeda sudah ada di {dest}')
        print('Sudah tersedia', dest)
    else:
        with dest.open('xb') as stream:
            stream.write(data)
        print('Siap', dest)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('platform', choices=PACKAGES)
    parser.add_argument('--file', type=Path, help='Gunakan paket yang sudah diunduh')
    args = parser.parse_args()
    url, expected = PACKAGES[args.platform]
    if args.file:
        data = args.file.read_bytes()
    else:
        with urlopen(url, timeout=60) as response:
            data = response.read(15_000_000)
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError('SHA-256 paket tidak cocok dengan versi yang diharapkan.')
    if args.platform == 'android':
        install(Path('zxing-3.5.3.jar'), data)
        return
    with ZipFile(io.BytesIO(data)) as archive:
        if args.platform == 'sdl':
            install(Path('data/SDL3.dll'), archive.read('SDL3.dll'))
            install(Path('data/SDL3-LICENSE.txt'), archive.read('LICENSE.txt'))
            return
        for part in (
            'lib/net462/Microsoft.Web.WebView2.Core.dll',
            'lib/net462/Microsoft.Web.WebView2.WinForms.dll',
            'runtimes/win-x64/native/WebView2Loader.dll',
        ):
            install(Path('data') / Path(part).name, archive.read(part))

if __name__ == '__main__':
    main()
