# python art/measure.py <seconds> <label>: Levi's share of the whole computer's CPU, and memory
import psutil,sys,time
ps=[p for p in psutil.process_iter(['name']) if p.info['name'] in('Levi.exe','Levi_test.exe')]
s=float(sys.argv[1])
for p in ps:
    a=sum(p.cpu_times()[:2]); t=time.perf_counter(); time.sleep(s); b=sum(p.cpu_times()[:2]); m=p.memory_info()
    print(f"{sys.argv[2]:12} cpu {(b-a)/(time.perf_counter()-t)/psutil.cpu_count()*100:.2f}%  working {m.rss/2**20:.0f} MB  private {m.private/2**20:.0f} MB")
