# sh art/run_app.sh start|stop|send '<json>'|shot name [w h]  -- dev copy with its own data
export LEVI_DATA="$(cygpath -w "$PWD/art/out/run")" LEVI_PHOTOS="$(cygpath -w "$PWD/art/out/run/photos")"
L=${LEVI_EXE:-target/fast/Levi.exe}
case $1 in
 start) ($L > art/out/run/log.txt 2>&1; echo "exit $?" >> art/out/run/log.txt) & ;;
 stop) $L --quit ;;
 send) $L --send "$2" ;;
 shot) $L --send '{"Dev":"x"}'; python - "$2" ${3:-560} ${4:-420} <<'P'
import json,sys,subprocess,math
s=json.load(open('art/out/run/save.json')); x,z=s['pos']; k=s['settings']['size']
w,h=int(sys.argv[2]),int(sys.argv[3])
X=int(min(max(x*k-w/2,0),1920-w)); Y=int(min(max(z*k*math.sin(.5)-60-h/2,0),1080-h))
print(s['doing'],'at',round(x*k),round(z*k*math.sin(.5)),'coins',s['coins'])
subprocess.run(['ffmpeg','-loglevel','error','-y','-f','gdigrab','-offset_x',str(X),'-offset_y',str(Y),'-video_size',f'{w}x{h}','-i','desktop','-frames:v','1',f'art/out/run/{sys.argv[1]}.png'])
P
 ;;
esac
