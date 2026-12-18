"""Build Bangkok's raised houses and coconut palms with python3 tools/ward.py."""
from math import pi
from random import Random
from canopy import palm
from forest import leaflet,tint
from geometry import box,face,lathe,save,verts,dark,wood,rim,gold


def planter(x,z):
    lathe('a04e30',x,1.12,z,[(0,.17),(.23,.29),(.35,.22),(.43,.26)],9)
    lathe('efad65',x,1.43,z,[(0,.25),(.043,.24)],9)
    lathe('442920',x,1.55,z,[(0,.212),(.013,.215)],9)
    for j in range(13):
        leaflet((x,1.56,z),2.4*j,.48-j*.021,.06+j*.051,.106,
                ['48813d','799f38','8ead45'][j%3])


def platform(name):
    for x in [-3,0,3]:
        for z in [-2.5,1.5,3]:
            if x==0 and z==3:
                continue  # open way to the front steps
            box('b8a582',x,.14,z,.36,.5,.36)
            box(dark,x,.71,z,.23,.72,.23)
        box(dark,x,.88,.25,.25,.21,5.96)
    for i in range(21):
        box([wood,rim][i%2],(i-10)*.3,1.03,.25,.295,.17,5.88)
    for s in (-1,1):
        box(dark,3*s,1.05,.23,.22,.19,5.99)
        box(dark,0,1.05,2.75*s+.28,6.42,.24,.22)
        # Plinths remain visible after the upper walls and rails cut away.
        box('623721',s*3,1.195,-.5,.18,.15,4.21)
        box('623721',s*1.96,1.195,1.5,2.16,.15,.18)
        box('623721',s*2,1.195,3,2.11,.15,.17)
        box('623721',s*3,1.195,2.26,.17,.15,1.43)
    box('623721',0,1.195,-2.5,6.12,.15,.18)
    for i in range(6):
        box(wood,0,.115+.17*i,4.75-.29*i,1.9,.145,.33)
        box(dark,0,.16+.17*i,4.91-.29*i,1.91,.05,.035)
    # Leave complete structural elements when the camera crosses the roof.
    # The mat is visible only in the open house.
    mat_start=len(verts)
    # A woven floor mat gives the open cutaway a centre and an orientation.
    edge='315d59' if name=='teak' else '8a3929'
    box(edge,0,1.125,-.46,3.79,.018,2.48)
    box('d5a55c',0,1.14,-.46,3.57,.014,2.28)
    for s in (-1,1):
        for k in range(3):
            box([edge,'ffdc90',edge][k],s*(1.59-.093*k),1.152,-.46,.059,.009,2.27)
    low=verts.copy()
    del verts[mat_start:]
    for s in (-1,1):
        for z in (-2.5,1.5,3):
            # The outer pair support the sloping porch roof below the gable.
            top=4.17 if z==3 else 4.48
            box(dark,s*3,(1.05+top)/2,z,.23,top-1.05,.23)
        box(dark,s*1.98,2.04,3,2.13,.13,.16)
        box(dark,s*3,2.04,2.26,.15,.13,1.55)
        for i in range(7):
            box(wood,s*(1.18+i*.27),1.62,3,.086,.81,.086)
        for i in range(4):
            box(wood,s*3,1.62,1.82+.27*i,.086,.81,.086)
        box(dark,s*.97,1.64,3,.14,1.25,.14)
        box(dark,s*.96,.73,3.89,.12,.13,2.21,pitch=.54)
        planter(s*2.54,2.45)
    return low


def side_window(s,centre,accent):
    def panel(c,y,z,w,h,d):
        box(c,s*(3.08+d/2),y,centre+z,d,h,w)
    panel(dark,2.77,0,1.18,1.65,.08)
    panel('241f1c',2.77,0,1.,1.46,.096)
    for z in [-.27,0,.27]:
        panel(rim,2.77,z,.058,1.5,.13)
    panel(rim,2.56,0,1.,.068,.14)
    for sign in [-1,1]:
        panel(accent,2.77,.76*sign,.37,1.48,.098)
        for j in range(3):
            panel(dark,2.17+.57*j,.76*sign,.38,.075,.12)
    panel(dark,1.94,0,1.96,.134,.28)
    panel(dark,3.65,0,2.01,.104,.23)


def gable(side,accent):
    z=1.61 if side==1 else -2.63
    points=[(-3,4.37,z),(3,4.37,z),(0,7.39,z)]
    face(wood,*(points if side==1 else points[::-1]))
    for i in range(8):
        box(rim,0,4.5+i*.34,z+.04*side,5.77-.68*i,.055,.065)
    for sign in (-1,1):
        box(dark,sign*1.44,5.79,z+.07*side,.19,4.09,.15,sign*pi/4)
        box(gold,sign*1.44,5.79,z+.14*side,.046,4.09,.036,sign*pi/4)
    box(accent,0,5.61,z+.11*side,1.03,1.03,.12,pi/4)
    box(gold,0,5.61,z+.184*side,.71,.71,.048,pi/4)
    box(dark,0,5.61,z+.22*side,.44,.44,.044,pi/4)


def tiles(s,roof,seed):
    # One continuous backing under staggered rows. Only the exposed tops
    # and lips need triangles, even on the roof facing away from the camera.
    rng=Random(seed)
    box('542e24',s*1.9,5.65,-.45,5.39,.126,5.59,-s*pi/4)
    for row in range(10):
        x=row*.38
        cuts=[-3.23]+[-3.23+.463*(i-.5*(row%2)) for i in range(1,12+row%2)]+[2.33]
        for back,front in zip(cuts,cuts[1:]):
            back+=.009
            front-=.009
            a=(s*x,7.65-x,back)
            b=(s*x,7.65-x,front)
            c=(s*(x+.38),7.335-x,front)
            d=(s*(x+.38),7.335-x,back)
            color=tint(rng.choice(roof),rng.uniform(.94,1.09))
            points=(a,b,c,d)
            face(color,*(points if s>0 else points[::-1]))
            lip=(d,c,(c[0],c[1]-.065,front),(d[0],d[1]-.065,back))
            face(tint(color,.69),*(lip if s>0 else lip[::-1]))


def house(name,roof,paint):
    accent='34635b' if name=='teak' else '8e412c'
    low=platform(name)
    for i in range(21):
        x=(i-10)*.3
        for z in [-2.5,1.5]:
            box([paint,'9a6740',paint,'ac7444'][i%4],x,2.75,z,.294,3.31,.14)
    for s in [-1,1]:
        for i in range(14):
            box([paint,rim,wood][i%3],s*3,2.75,-2.45+i*.3,.16,3.3,.296)
        for y in [1.45,3.93,4.33]:
            box(dark,3*s,y,-.49,.25,.124,4.21)
            box(dark,0,y,2*s-.5,6.28,.124,.24)
        box(dark,s*3,2.75,-.5,.23,3.15,.126)
        for z in [-1.49,.49]:
            side_window(s,z,accent)
        box(dark,3*s,4.35,-.56,.22,.19,4.41)
        box(dark,0,4.07 if s>0 else 4.35,2.75*s+.28,6.42,.19,.22)
        for side in (-1,1):
            # Front panes keep the original luminous window anchors.
            z=1.61 if side==1 else -2.61
            box(dark,s*1.95,2.82,z,1.43,1.73,.15)
            box('281f21',s*1.95,2.82,z+.1*side,1.15,1.47,.09)
            for dx in [-.3,0,.3]:
                box(rim,s*1.95+dx,2.82,z+.16*side,.05,1.5,.05)
            box(rim,s*1.95,1.96,z+.15*side,1.61,.105,.3)
            for dx in (-.79,.79):
                box(accent,s*1.95+dx,2.82,z+.15*side,.41,1.47,.092)
                for y in (2.23,2.82,3.41):
                    box(dark,s*1.95+dx,y,z+.21*side,.41,.065,.05)
        gable(s,accent)
        tiles(s,roof,name+str(s))
        box(dark,s*2.65,3.83,3,.94,.128,.145,s*pi/4)
        box(accent,s*1.88,4.055,3.15,2.11,.1,.04)
        for z in [-3.28,2.38]:
            box(dark,1.87*s,5.76,z,5.54,.21,.22,-s*pi/4)
            box(gold,1.87*s,5.81,z,5.54,.074,.245,-s*pi/4)
            box(dark,s*3.84,4.02,z,.19,.68,.2,-s*.39)
    box(dark,0,7.63,-.45,.24,.25,6.18)
    box(dark,0,2.37,1.61,1.66,2.64,.19)
    for s in [-1,1]:
        box(accent,.382*s,2.35,1.73,.73,2.32,.095)
        for y in (1.48,2.52,3.27):
            box(rim,.382*s,y,1.79,.73,.087,.068)
        box(gold,s*.12,2.26,1.83,.078,.21,.095)
    for i in range(13):
        box(roof[i%3],(i-6)*.54,4.43,2.59,.533,.13,2.18,pitch=.36)
    save(name)
    verts.extend(low)
    save(name+'-low')


if __name__=='__main__':
    house('teak',['9d3f28','b65130','a94629'],'885434')
    house('river',['66462e','774d2f','855833'],'b7804b')
    palm('coconut',7.7)
    palm('young-palm',5.3)
