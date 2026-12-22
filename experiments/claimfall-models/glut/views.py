"""Compare successive exports with the same level, light and focal length."""
from math import sin,cos,radians
from pathlib import Path
from subprocess import run
import os
import sys

engine = Path(os.getenv("DAS_ENGINE_ROOT","."))
root = Path("target/glut").resolve()
folder = root/"nipper"/sys.argv[1]
folder.mkdir(parents=True,exist_ok=True)
os.environ.update(LP_NUM_THREADS="8",CARGO_BUILD_JOBS="8",OMP_NUM_THREADS="8")
stride = ("upper.l:23,0,-5;fore.l:-13,0,0;wrist.l:18,0,0;upper.r:-27,0,7;fore.r:-12,0,0;"
          "wrist.r:32,0,0;femur.l:-25,0,0;tibia.l:-15,0,0;heel.l:7,0,0;femur.r:16,0,3;"
          "tibia.r:-19,0,0;heel.r:22,0,0;lift.l:4,-9,0;lift.r:5,7,0;hook.l:23,0,0;"
          "hook.r:18,0,0;head:4,7,0;jaw.r:-6,-7,0;jaw.l:-6,7,0;tail1:-9,20,0;tail2:9,14,0;")


def shot(label,angle,el,distance,aim,size='960x720',sun=34):
    if sys.argv[2:] and label not in sys.argv[2:]:
        return
    if os.getenv('SMALL'):
        size = 'x'.join(str(int(int(v)*.67)) for v in size.split('x'))
    az = 82
    yaw = az-180+angle
    c,s = cos(radians(yaw)),sin(radians(yaw))
    x,y,z = aim
    target = x*c+z*s,y+.0448,z*c-x*s
    a,e = radians(az),radians(el)
    camera = tuple(t+distance*v for t,v in zip(target,(sin(a)*cos(e),sin(e),cos(a)*cos(e))))
    pose = (stride if label=="run" else "")+f"base:0,{yaw},0;base:180,0,0;stage:180,0,0"
    def vec(p):
        return ','.join(f'{v:.7f}' for v in p)
    args = ['taskset','-c','16-23','cargo','das','shot',f'pack={root}/nipper.pack','shape=nipper',
            'level=0','at='+vec(camera),'to='+vec(target),'size='+size,f'sun={sun}',
            'look=faded','bend='+pose,'name=glut-'+label]
    print(label,flush=True)
    run(args,cwd=engine,check=True)
    src = engine/Path(f'target/reports/glut-{label}.png')
    dest = folder/(label+'.png')
    if label=='40m':
        run(['convert',src,'-gravity','center','-crop','160x110+0+0','+repage',dest],check=True)
    else:
        src.replace(dest)


shot('front',34,14,2.01,(.03,.505,.10))
shot('side',90,9,1.94,(.045,.552,.193),'1064x720')
shot('back',141,16,2.12,(.06,.488,.212))
shot('head',24,1,.5,(.04,.368,-.631),'832x624',18)
shot('scythe',62,8,.5,(.451,.868,-.501),'832x680')
shot('foot',-48,14,.5,(-.28,.132,-.45),'776x600',23)
shot('spine',138,69,.5,(0,.751,-.068),'832x624')
shot('run',65,11,2.36,(.03,.644,.142),'1120x768')
shot('40m',51,19,40,(0,.524,.144),'256x1440')

