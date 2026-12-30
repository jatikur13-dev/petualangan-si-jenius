from pathlib import Path
import json,base64,math,sys
read=lambda s: Path(s).read_text(encoding='utf8')
def data(s,mime):
    return "data:"+mime+";base64,"+base64.b64encode(Path(s).read_bytes()).decode()
def js(s):return json.dumps(s,ensure_ascii=False).replace('</','<\\/')
def geography():
    features=json.loads(read('data/indonesia.geojson'))['features']
    polygons=next(f['geometry']['coordinates'] for f in features if f['properties']['ADM0_A3']=='IDN')
    return ''.join('M'+' '.join('%0.1f,%0.1f'%((lon-91)*20,210-lat*20) for lon,lat in poly[0])+'Z' for poly in polygons)
def canopy(k):
    s=f'<svg viewBox="0 0 340 230"><defs><linearGradient id="leaf{k}" x2=".6" y2="1"><stop stop-color="#013f4c"/><stop offset=".48" stop-color="#007a64"/><stop offset="1" stop-color="#59b43b"/></linearGradient></defs>'
    for j,(a,dx,dy,scale) in enumerate([(-21,-34,14,1.07),(12,-22,-18,.94),(45,-8,-20,.77)]):
        s+=f'<g transform="translate({dx} {dy}) rotate({a}) scale({scale})" fill="url(#leaf{k})">'
        for i in range(12):
            x=21+i*22;y=5+.00138*x*x
            w=39+25*math.sin(math.pi*i/12)
            for side in [1,-1]:
                length=(75+25*math.cos(i*.26))*(1-i*.043)*side
                s+=f'<path d="M{x} {y}q{w*.8} {length*.35} {w} {length} q-19 {-length*.55} -{w+19} {-length+1}Z" />'
        s+='<path d="M0 0Q170 3 327 145Q177 31 0 13Z" fill="#06584e"/></g>'
    return s+'</svg>'
pin='<svg viewBox="0 0 100 122"><path d="M50 117Q6 81 6 51A44 44 0 1 1 94 51Q94 80 50 117Z" fill="#fa4439" stroke="#123b5f" stroke-width="6"/><path d="M13 53Q55 84 89 43Q96 68 50 112Q14 76 13 53" fill="#d82638"/><path d="M17 43 Q21 20 43 17" stroke="#ffaf7c" fill="none" stroke-width="6" stroke-linecap="round"/><circle cx="50" cy="49" r="19" fill="#fff8db" stroke="#143757" stroke-width="5"/></svg>'
fonts=''
for name,f,w in [('Lilita','LilitaOne',400),('Nunito','Nunito',800)]:
    fonts+="@font-face{font-family:"+name+";font-weight:"+str(w)+";src:url("+data('data/'+f+'0.ttf','font/ttf')+") format('truetype')}\n"
sources=[
["Sejarah • Sumpah Pemuda, Kemendikbud","https://emodul.kemdikbud.go.id/C-Sejarah-7/C-Sejarah-7.pdf#page=11"],
["Sejarah • Proklamasi, Kemendikbud","https://emodul.kemdikbud.go.id/C-SejarahPeminatan-10/C-SejarahPeminatan-10.pdf#page=14"],
["Peninggalan budaya, Kemendikbud","https://static.buku.kemdikbud.go.id/content/media/pdf/BSIPS10HAL141.pdf"],

["Matematika SD • Panduan Matematika Kemendikdasmen, Fase B dan C","https://repositori.kemendikdasmen.go.id/33608/1/5.%20Final%20Panduan%20Mata%20Pelajaran%20Matematika_12_09_2025_Revisi%203.pdf"],
["Panduan IPAS Fase B dan C • Kemendikdasmen","https://kurikulum.kemendikdasmen.go.id/file/panduan/dokumen/7.%20Final%20Panduan%20Mata%20Pelajaran%20IPAS_03_10_2025_Revisi%204.pdf"],
["Daftar 38 provinsi • Indonesiabaik","https://indonesiabaik.id/infografis/daftar-38-provinsi-di-indonesia"],
["Tanda Waktu Nasional • BMKG","https://www.bmkg.go.id/tanda-waktu"],
["Garis pantai • Natural Earth, 1:50m. Peta disederhanakan, pin menunjukkan posisi perkiraan.","https://www.naturalearthdata.com/about/terms-of-use/"],
["Nama dan letak daerah • GeoNames","https://www.geonames.org/countries/ID/indonesia.html"],
["Destinasi • Wonderful Indonesia","https://www.indonesia.travel/id/id/travel-ideas/adventure/38-destinations-in-indonesia"],
["Candi Borobudur • UNESCO","https://whc.unesco.org/en/list/592/"],
["Taman Nasional Komodo • UNESCO","https://whc.unesco.org/en/list/609/"],
["Monumen Nasional • Dinas Kebudayaan Jakarta","https://dinaskebudayaan.jakarta.go.id/cagar-budaya/bangunan/monumen-nasional/"]]
fonts+="@font-face{font-family:Carakan;font-style:normal;font-weight:100 900;unicode-range:U+A980-A9DF;src:url("+data('data/NotoSansJavanese.ttf','font/ttf')+") format('truetype')}\n"
sources+=[
["Baboning Pepak Basa Jawa • Budi Anwari","https://www.gramedia.com/products/baboning-pepak-basa-jawa-ed-lengkap"],
["Pedoman aksara Jawa • Kulon Progo","https://jdih.kulonprogokab.go.id/peraturan/2053/SALINAN%2BPB-69-2021_compressed.pdf#page=77"],
["Bahasa Jawa dan unggah-ungguh • Museum Sonobudoyo","https://sonobudoyo.jogjaprov.go.id/id/tulisan/read/bahasa-jawa-dan-unggah-ungguh-sopan-santun-yang-masih-hidup-di-jogja"],
["Wayang Purwa • Museum Ranggawarsita","https://museum.kemenbud.go.id/koleksi/profile/wayang%2Bkulit%2Bpurwo%2Babimanyu_89676"]]
credit=json.loads(read('credits.json'))
photos={k:data('data/'+k+'.jpg','image/jpeg') for k in credit}
legal='\n\n'.join(read('data/'+k+'.txt') for k in ['LilitaOne','Nunito','LICENSE','NotoSansJavanese-OFL'])
legal+='\n\nZXing Core 3.5.3 • Copyright ZXing authors • https://github.com/zxing/zxing\n'+read('data/Apache-2.0.txt')
params=dict(FONTS=fonts,LOGO=read('judul.svg'),CSS=read('ui.css'),PLANE=read('plane.svg'),PIN=pin,FRONDS=''.join(canopy(i) for i in range(4)),MAP=geography(),CITIES=js(read('wilayah.txt')),NATURE=js(read('alam.txt')),STORY=js(read('foto.txt')),PHOTOS=js(photos),CREDITS=js(credit),LICENSES=js(legal),BANK=read('bank.js'),GAME='const sources='+js(sources)+';\n'+read('game.js'))
params['CSS']+='\n'+read('touch.css')+'\n'+read('kelas.css')+'\n'+read('hasil.css')+'\n'+read('ronde.css')
params['BANK']+='\n'+read('matematika.js')+'\n'+read('gambar.js')+'\n'+read('hasil.js')+'\n'+read('nilai.js')+'\n'+read('alur.js')
params['GAME']="const songData='"+data('Terbang-Pagi.mp3','audio/mpeg').split(',')[1]+"';\n"+params['GAME'].replace('// MUSIK','\n'.join(read(k+'.js') for k in ['irama','langit','lagu']))
params['CSS']+='\n'+read('jenius.css')+'\n'+read('stik.css')+'\n'+read('langit.css')+'\n'+read('jawa.css')
params['BANK']+='\n'+'\n'.join(read(k+'.js') for k in ['materi','tema','paket','terapan','aksara','pepak','pustaka','teman','menu','main','rapor','duahp'])
params['GAME']=params['GAME'].replace('// KONTROL',read('stik.js')+'\n'+read('kontrol.js'))
s=read('page.html')
for k,v in params.items():s=s.replace('%%'+k+'%%',v)
assert '%%' not in s
target=Path(sys.argv[1] if len(sys.argv)>1 else 'test.html')
if target.exists(): raise FileExistsError(target)
target.write_bytes(s.replace('\n','\r\n').encode('utf8'))
print(target,target.stat().st_size)
