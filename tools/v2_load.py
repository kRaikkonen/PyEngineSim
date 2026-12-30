"""Load against lift, per layer: dB(A)/dB at the ear for idle and 35/65/95 % of
redline at pedal 1 and 0.
    python tools/v2_load.py aven,a3 [chase|cabin|bay]
$V2_RENDER names another render.exe (default v2/target/release).  About 10 s a
car on 12 threads; $V2_JOBS changes that."""
import subprocess,sys,json,os,tempfile,numpy as np
from concurrent.futures import ThreadPoolExecutor
import scipy.io.wavfile as W
H=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R=os.path.abspath(os.environ.get('V2_RENDER',H+'/v2/target/release/render.exe')); out=tempfile.mkdtemp(prefix='v2load')
fl=json.load(open(H+'/docs/presets.json',encoding='utf-8'))
def aw(x,sr):
    X=np.fft.rfft(x*np.hanning(len(x))); f=np.fft.rfftfreq(len(x),1/sr); f2=f*f+1e-9
    A=12194**2*f2**2/((f2+20.6**2)*np.sqrt((f2+107.7**2)*(f2+737.9**2))*(f2+12194**2))*1.2589
    p=np.abs(X)**2/len(x)**2*2/0.375
    return 10*np.log10((p*A*A).sum()/4e-10+1e-9),10*np.log10(p[f>20].sum()/4e-10+1e-9)
def one(k,frac,ped,view='chase'):
    rpm=fl[k]['redline_rpm']*frac if frac>0 else fl[k]['idle_rpm']; o=f'{out}/{k}_{int(frac*100)}_{int(ped*100)}_{view}.wav'
    r=subprocess.run([R,k,'--mode','steady','--rpm',str(rpm),'--pedal',str(ped),'--secs','4','--stems','--pascal','--view',view,'--out',o],capture_output=True,text=True)
    if r.returncode: return r.stderr
    d={}
    for s in('','_exhaust','_intake','_metal','_boost'):
        sr,x=W.read(o[:-4]+s+'.wav'); x=x.astype(float); x=x[int(2.2*sr):].mean(1) if x.ndim>1 else x[int(2.2*sr):]
        d[s or 'all']=aw(x,sr)
    import csv
    L=list(csv.reader(open(o[:-4]+'.csv'))); d['log']=dict(zip(L[0],L[-1]))
    for s in('','_exhaust','_intake','_metal','_boost'): os.remove(o[:-4]+s+'.wav')
    return d
if __name__=='__main__':
    cars=sys.argv[1].split(','); view=sys.argv[2] if len(sys.argv)>2 else 'chase'
    pts=[(0,0),(.35,1),(.35,0),(.65,1),(.65,0),(.95,1),(.95,0)]
    jobs=[(k,f,p,view) for k in cars for f,p in pts]
    with ThreadPoolExecutor(int(os.environ.get('V2_JOBS','12'))) as ex: res=list(ex.map(lambda j:one(*j),jobs))
    for j,d in zip(jobs,res):
        if isinstance(d,str): print(j,d);continue
        print(f'{j[0]:7s} {j[1]:.2f} ped{j[2]} | '+' '.join(f'{n[:5]}:{d[n][0]:5.0f}A/{d[n][1]:4.0f}' for n in('all','_exhaust','_intake','_metal','_boost')),'|',{a:b for a,b in d['log'].items() if a not in('t','rpm','pedal','gear','speed','part')})
