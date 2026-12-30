"""Terbang Pagi. Original score in D major, 40 bars, 100 BPM."""
import numpy as np
import soundfile as sf
from scipy.signal import butter,sosfilt
import subprocess
from pathlib import Path
sr=32000
beat=0.60
bars=40
samples=int(sr*beat*4*bars)
song=np.zeros((samples,2),np.float32)
rng=np.random.default_rng(783)
def place(at,signal,amt,pan=0):
    a=round(at*sr*beat)%samples
    stereo=np.array([np.sqrt(1-pan),np.sqrt(1+pan)])*amt
    b=min(samples-a,len(signal))
    song[a:a+b]+=signal[:b,None]*stereo
    if b<len(signal):song[:len(signal)-b]+=signal[b:,None]*stereo
def env(t,attack,decay):
    return np.minimum(t/attack,1)**1.35*np.exp(-t/decay)*np.minimum((t[-1]-t)/.055,1)
def inst(at,m,kind,v,pan=0,hold=1):
    f=440*2**((m-69)/12)
    t=np.arange(int(sr*hold*(1.85 if kind in ['chime','bambu','pad'] else .97)))/sr
    x=t*2*np.pi*f
    if kind=='bambu':
        sig=(.58*np.sin(x)+.32*np.sin(x*1.006)+.14*np.sin(x*1.995)*np.exp(-t*7)+.13*np.sin(3.002*x)*np.exp(-t*11)+.16*np.sin(x*.5))*env(t,.012,.245*hold)
        sig+=.08*np.sin(4.012*x)*env(t,.002,.04)
    elif kind=='chime':
        sig=(.9*np.sin(x)+.1*np.sin(2.008*x)+.16*np.sin(3.97*x)*np.exp(-t*13))*env(t,.004,.36*hold)
    elif kind=='bass':
        sig=(np.sin(x)+.36*np.sin(2*x)+.18*np.sin(3*x)*np.exp(-8*t))*env(t,.012,.3*hold)
    elif kind=='pluck':
        sig=(.84*np.sin(x)+.33*np.sin(2*x)+.19*np.sin(3.001*x))*env(t,.006,.125*hold)
    elif kind=='pad':
        sig=(.42*np.sin(x*.997)+.42*np.sin(x*1.004)+.12*np.sin(2*x))*env(t,.26,.57*hold)
    place(at,sig,v,pan)
def drum(at,kind,amt):
    t=np.arange(int(.45*sr))/sr;cl=np.pi*2
    if kind=='dum':
        sig=np.sin(cl*(88*t+2.8*(1-np.exp(-30*t))))*env(t,.003,.083)
    if kind=='tak':
        sig=(.73*np.sin(cl*218*t)+.28*np.sin(cl*358*t)+rng.normal(0,.17,len(t)))*env(t,.002,.043)
    if kind=='shh':
        sig=sosfilt(butter(2,5800,fs=sr,btype="highpass",output='sos'),rng.normal(size=len(t)))*env(t,.009,.029)
    place(at,sig,amt,.22 if kind=='shh' else -.09)
# Lead phrases. A dash is a breath. Each character takes an eighth note.
melodies=[
 ['2-4-5-42','1-2-4---','5-6-542-','1--0-1--','2-4-5-46','7-6-54--','2--1-4-1','0-------'],
 ['-4-5-6-5','4-2--1--','-2-4-5-4','1-0--1--','-4-5-6-7','6-5--4--','2--4-1--','0-----1-'],
 ['2---4-5-','6--5-4--','2---1-0-','1-------','-2-4---5','6--7-6--','54--2-1-','0-------'],
 ['5--4-2--','1-2--4--','6--5-4--','2--1-0--','5--4-2-4','6-7--6--','5--4-1-2','0-----1-'],
 ['2-4-5-42','1-2-4---','5-6-542-','1--0-1--','2-4-5-46','7--6-5--','4-2--1--','0-------']]
major=[62,64,66,67,69,71,74,76]
chords={'D':(38,50,54,57,64),'G':(43,50,55,59,62),'A':(45,52,57,61,64),'B':(35,50,54,59,64),'E':(40,52,55,59,62)}
progressions=['DAGADGAD','BGDABGAD','GBEAGGAD','DABGDGAD','DAGADGAD']
for bar in range(bars):
    section,j=divmod(bar,8); base=bar*4
    notes=melodies[section][j]
    root,*chord=chords[progressions[section][j]]
    for idx,note in enumerate(notes):
        if note=='-':continue
        when=base+idx*.5+(idx%2)*.023
        duration=1.45 if idx<7 and notes[idx+1]=='-' else .88
        inst(when,major[int(note)],'chime' if section==2 else 'bambu',.209 if section!=2 else .145,-.07,duration)
        if section in [1,4] and idx in [0,4]:inst(when+.014,major[int(note)]-12,'pluck',.087,.30,1.6)
    for p in (0,2):
        inst(base+p,root+(7 if p and j%2==0 else 0),'bass',.13,-.02,1.12)
    if section!=2 and j not in [3,7]:inst(base+3.53,root+12,'bass',.073,.08,.5)
    for i,n in enumerate(chord[:3]):
        inst(base+.028*i,n,'pad',.063,(-.53,.43,-.3)[i],1.41)
    for i,p in enumerate([.5,1,1.5,2.5,3,3.5]):
        if section==2 and i%2==0:continue
        inst(base+p+.02*(i%2==0),chord[[1,3,2,0,3,2][i]],'pluck',.066 if i%3 else .084,.49 if i%2 else -.49)
    if j%2==1:
        inst(base+2.52,chord[1]+12,'chime',.059,.5)
        inst(base+3.01,chord[0]+12,'chime',.066,-.47)
    if section!=2 or j>=4:
        drum(base,'dum',.135)
        if j!=7:drum(base+2.52,'dum',.103)
        for p in [1,3]:drum(base+p,'tak',.054)
        if j in [3,7]:
            for p in [3.27,3.52]:drum(base+p,'tak',.043)
        for i in range(8):drum(base+i*.5+(i%2)*.02,'shh',.015 if i%2==0 else .035)
for delay,vol in [(.115,.082),(.224,.06),(.373,.039)]:
    song+=vol*np.roll(song[:,::-1],int(delay*sr),axis=0)
song=np.tanh(song*1.68)
song*=.81/np.max(np.abs(song))
print('Duration',len(song)/sr,'RMS',np.sqrt(np.mean(song**2)),'peak',float(abs(song).max()))
if Path('Terbang-Pagi-raw.mp3').exists():raise FileExistsError()
sf.write('Terbang-Pagi.wav',song,sr,subtype='PCM_16')
subprocess.run(['ffmpeg','-v','error','-n','-i','Terbang-Pagi.wav','-map_metadata','-1','-c:a','libmp3lame','-b:a','96k','-id3v2_version','0','Terbang-Pagi-raw.mp3'],check=True)

