function appreciation(records){
 const n=records.length,right=records.filter(o=>o.hit).length;
 const rate=n?right/n:0;
 const rush=n>=10&&rate<.30&&records.filter(o=>o.elapsed<1500).length>=.8*n;
 const title=!n?'Ayo mulai!':rate>=.90?'Jenius!':rate>=.75?'Bintang Kelas!':rate>=.60?'Penjelajah Hebat!':rush?'Tukang Ngasal!':rate>=.40?'Pejuang Ilmu!':'Pantang Menyerah!';
 const tip=!n?'Pilih jawaban untuk mengumpulkan poin.':rush?'Yuk, baca dulu dan pakai Petunjuk kalau bingung.':rate===1?'Semuanya benar!':rate>=.9?'Hebat, kamu teliti!':'Coba baca lagi soal yang sulit.';
 return {n,right,rate,title,tip,accuracy:n?Math.floor(100*right/n)+'%':'—'}
}
