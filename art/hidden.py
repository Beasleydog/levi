# python art/hidden.py card live pages ... : runs those tests side by side, each on a hidden Windows desktop with a folder of its own.
# There's nothing to photograph there, so a test that stops at its own screenshots still counts; run it plainly for the pictures.
# Nothing shows on the real screen, the real mouse is never touched, and there's no sound. AT=3 of them at a time.
import ctypes as C,ctypes.wintypes as W,os,shutil,sys,time
u=C.WinDLL('user32',use_last_error=True); k=C.WinDLL('kernel32',use_last_error=True); u.CreateDesktopW.restype=C.c_void_p; R=os.getcwd()
class SI(C.Structure): _fields_=[('cb',W.DWORD),('r',W.LPWSTR),('desk',W.LPWSTR),('title',W.LPWSTR)]+[(x,W.DWORD) for x in 'x y xs ys xc yc fill flags'.split()]+[('show',W.WORD),('n',W.WORD),('p',C.c_void_p),('i',W.HANDLE),('o',W.HANDLE),('e',W.HANDLE)]
class PI(C.Structure): _fields_=[('p',W.HANDLE),('t',W.HANDLE),('pid',W.DWORD),('tid',W.DWORD)]
def start(n):
    n,*args=n.split(':'); d=f'{R}/art/out/q/{n}'; shutil.rmtree(d,ignore_errors=True); os.makedirs(d+'/art/out/run/card'); os.makedirs(d+'/target/fast')
    for f in os.listdir('art'):
        if f.endswith('.py'): shutil.copy('art/'+f,d+'/art')
    for f in ('save.json','hair.dat'): shutil.copy('art/out/run/'+f,d+'/art/out/run')
    for s,t in (('art/out/run/photos','art/out/run/photos'),('assets','assets')): shutil.copytree(s,d+'/'+t)
    for t in ('art/out/run/Levi_test.exe','target/fast/Levi.exe'): shutil.copy('target/fast/Levi.exe',d+'/'+t)
    if n=='hide' and os.path.exists('art/out/run/card/save.json'): shutil.copy('art/out/run/card/save.json',d+'/art/out/run/card')
    if n=='update': [shutil.copytree(t,d+'/'+t,ignore=shutil.ignore_patterns('node_modules')) for t in ('server','site')]
    desk='levi_'+n; h=u.CreateDesktopW(desk,None,None,0,0x10000000,None); assert h,C.get_last_error()
    s=SI(cb=C.sizeof(SI),desk='winsta0\\'+desk,flags=0x101,show=0); p=PI(); log=d+'/log.txt'
    cmd=C.create_unicode_buffer(f'cmd /c ""{sys.executable}" art/{n}.py {" ".join(args)} > "{log}" 2>&1"'.replace('/','\\') if 0 else f'cmd /c ""{sys.executable}" art/{n}.py {" ".join(args)} > "{os.path.normpath(log)}" 2>&1"')
    if not k.CreateProcessW(None,cmd,None,None,False,0x08000000,None,os.path.normpath(d),C.byref(s),C.byref(p)): raise C.WinError(C.get_last_error())
    return n,p,h,log,time.time()
os.environ.update(LEVI_QUIET='1',PYTHONUTF8='1',PYTHONUNBUFFERED='1'); todo=sys.argv[1:]; on=[]; bad=0
while todo or on:
    while todo and len(on)<int(os.environ.get('AT','3')): on.append(start(todo.pop(0)))
    time.sleep(.3)
    for x in on[:]:
        n,p,h,log,t=x
        if k.WaitForSingleObject(p.p,0)==0:
            c=W.DWORD(); k.GetExitCodeProcess(p.p,C.byref(c)); s=open(log,errors='replace').read(); f=[l for l in s.splitlines() if l.startswith('FAIL')]; pic='png' in s[-600:] or 'mkv' in s[-600:]; bad+=len(f)+(c.value!=0 and not pic)
            print(f'{n}: {s.count("ok   ")} ok, {len(f)} failed, {time.time()-t:.0f} s',*f,*(s.splitlines()[-4:] if c.value and not f and not pic else []),sep='\n   ',flush=True); u.CloseDesktop(C.c_void_p(h)); on.remove(x)
print('all good' if not bad else 'something failed'); sys.exit(bad>0)
