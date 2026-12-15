"""Ground cover and paving, independent of the navigation and collision grid."""
from math import cos, sin, pi
from random import Random
from geometry import face, painted_face, save

rng=Random(427)
def ground(col,x,z,y,w,d):
    face(col,(x,y,z),(x,y,z+d),(x+w,y,z+d),(x+w,y,z))

# The meadow continues underneath the raised hardscape. Slight shifts
# in hue keep the single continuous surface from looking like a grid.
def meadow(x,z):
    wave=sin(x*.31+cos(z*.37))+cos(z*.52+sin(.16*x))
    shade=round(9*wave)
    return (86+shade,117+shade,65+shade)
for x in range(-72,72,3):
    for z in range(-72,72,3):
        painted_face(meadow,(x,-.066,z),(x,-.066,z+3),(x+3,-.066,z+3),(x+3,-.066,z))
# Low clumps in the orchard and flower beds. Keep the main crossings clear.
for _ in range(1190):
    x,z=rng.uniform(-58,58),rng.uniform(-55,55)
    if abs(z)<2.8 or (abs(z)<29 and (-34<x<-18 or -10<x<10 or 12<x<34)) or (31<x<56 and abs(z)<46):
        continue
    for j in range(6):
        a=j*2.4
        h=rng.uniform(.16,.46)
        w=.062
        u,v=x+.112*cos(a),z+.112*sin(a)
        leaf=[(u-w*sin(a),-.07,v+w*cos(a)),(u+w*sin(a),-.07,v-w*cos(a)),
              (u+h*.56*cos(a),h-.07,v+h*.56*sin(a))]
        col=rng.choice(['6f923d','5b812d','8da941','486638'])
        # Keep the same random sequence in the rest of the ward.
        if (-11<x<7 and 38.7<z<50.9) or (-3.6<x<-.4 and 30<z<39):
            continue
        if (7<x<33 and abs(z-45.9+.104*(x-7.55))<1.1) or (31<x<33 and 37<z<43):
            continue
        face(col,*leaf)
        face(col,*reversed(leaf))
save('meadow')

# Buff paving along the west quay, with drainage strips and inset brick edging.
ground('73644d',12,-29,.128,19,58)
for i in range(13):
    x=12+1.46*i
    for j in range(58):
        z=j-29
        c=rng.choice(['ae9575','a79476','b59e79','ab947b','b29d85'])
        if i in (0,12):
            for k in range(3):
                ground(rng.choice(['914e35','995339','9e6344']),x+.486*k,z,.138,.46,.975)
        else:
            ground(c,x,z,.138,1.433,.972)
for i in range(58):
    ground('e4af63',29.37,i-29,.143,.105,1)
save('quay-paving')
