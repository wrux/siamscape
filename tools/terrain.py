"""Regional ground colours, paving and waterside vegetation in local coordinates."""
from math import pi, cos, sin
from random import Random
from geometry import face, painted_face, lathe, box


def slab(c,x,z,w,d,h):
    face(c,(x,h,z),(x,h,z+d),(x+w,h,z+d),(x+w,h,z))


def pasture(base):
    # A common border keeps different grass palettes continuous at chunk seams.
    rgb=bytes.fromhex(base)
    def tint(x,z):
        k=min(1,(64-max(abs(x),abs(z)))/12)
        wave=sin(.43*x+cos(z*.62))+cos(.51*z+sin(x*.21))+sin((x+z)*.17)
        return tuple(round((1-k)*v+k*(c+11+wave*i))
                     for v,c,i in zip((99,128,71),rgb,(8,8,4)))
    for x in range(-64,64,4):
        for z in range(-64,64,4):
            painted_face(tint,(x,-.068,z),(x,-.068,z+4),(x+4,-.068,z+4),(x+4,-.068,z))


def courtyard():
    rng=Random(6404)
    earth=('bf9765','c29d71','caa672','ba976e')
    brick=('a46441','b97044','a95f39','b36e4a')
    stone=('c8ac85','d2b48b','c3a783','c8a57e')
    slab('8c6a48',-27,-26,54,52,-.018)
    # Staggered pavers with an inset terracotta trim on the four approaches.
    for i in range(-26,26):
        x=-27
        while x<27:
            w=1 if (i%2 and x==-27) or x==26 else 2
            lane=abs(i+.5)<3 or abs(x+w/2)<3
            colors=stone if lane else earth
            slab(rng.choice(colors),x+.014,i+.014,w-.028,.972,-.014)
            x+=w
    for s in [-1,1]:
        for j in range(-26,26):
            if abs(j+.5)<3: continue
            slab(rng.choice(brick),j,s*3-.19,.974,.38,-.009)
            slab(rng.choice(brick),s*3-.19,j,.38,.974,-.009)
            if j%4==0:
                slab('f4c87c',j,s*3-.14,.28,.28,-.006)
                slab('f4c87c',s*3-.14,j,.28,.28,-.006)
    for n,c in [(2.88,'a35936'),(2.63,'edbf72'),(2.4,'865032'),(2.24,'bea477')]:
        h=-.004+(3-n)*.005
        for j in range(8):
            a=j*pi/4
            face(c,(0,h,0),(n*cos(a+pi/4),h,n*sin(a+pi/4)),(n*cos(a),h,n*sin(a)))
    for j in range(16):
        a=j*pi/8
        r=2.08 if j%2 else 1.54
        def petal(d,t=0):return (d*cos(a+t),.002,d*sin(a+t))
        face('f0cd8d' if j%2 else '964b32',petal(.26),petal(1,.18),petal(r),petal(1,-.18))


def trail(length,rng):
    noise=Random(length)
    widths=[(rng.uniform(2.26,2.59),rng.uniform(2.26,2.59)) for _ in range(length)]
    widths.append(widths[0])
    for j in range(length):
        def cross(i):
            t=i+j
            left,right=widths[t]
            a=.12*sin(t*.47)
            return [-left-.51,-left,-1.51+a,-1.32+a,1.32+a,1.51+a,right,right+.48]
        a,b=cross(0),cross(1)
        def shade(x,z):
            grain=round(6*sin(z*.83+x*.4)+4*cos(z*2.1-x))
            return tuple(k+grain for k in (205,165,112))
        for k in range(7):
            pts=[(a[k],-.032,j),(b[k],-.032,j+1),(b[k+1],-.032,j+1),(a[k+1],-.032,j)]
            if k in (0,6):face(noise.choice(['a8864e','ac8b56','a78b58']),*pts)
            elif k in (2,4):face(noise.choice(['b18b5c','b99560','c29a66']),*pts)
            else:painted_face(shade,*pts)
        for n in range(10):
            z=j+noise.random()
            x=noise.uniform(-2.77,2.77)
            w=noise.uniform(.018,.119)
            h=-.029+n*.0003
            face(noise.choice(['e2bc80','ac8352','d3aa72']),(x-w,h,z),(x,h,z+w*.61),(x+w,h,z),(x+w*.6,h,z-w*.44))


def riverbed(x,z,length,width,vertical,bridge,rng):
    a,w=length/2,width/2
    def pos(u,v):
        return (x+u,z+v) if vertical else (x+v,z+u)
    def surface(u,v):
        px,pz=pos(u,v)
        return (px,.005+.003*sin(4.1*u+v)+.002*cos(1.7*u-v*2.6),pz)
    def tint(px,pz):
        u,v=(px-x,pz-z) if vertical else (pz-z,px-x)
        shore=(abs(u)/w)**3
        q=round(7*sin(v*.67+u)+6*cos(v*2.25-u*.43)+5*sin(3*u+.31*v))
        return (round(53+32*shore)+q,round(120+19*shore)+q,round(118-13*shore)+q)
    for i in range(width):
        for j in range(length):
            u,v=i-w,j-a
            pts=[surface(u,v),surface(u,v+1),surface(u+1,v+1),surface(u+1,v)]
            painted_face(tint,*pts if vertical else pts[::-1])
    for j in range(int(length*1.4)):
        u,v=rng.uniform(-w+.3,w-.3),rng.uniform(-a+.5,a-.5)
        def glint(d,t):
            px,pz=pos(u+d,v+t)
            return (px,.013,pz)
        points=[glint(-.035,-.07),glint(0,.23+.19*sin(j)),glint(.044,.06),glint(.01,-.36)]
        face(['76ada0','53978c','488286','9bc1af'][j%4],*points if vertical else points[::-1])
    for s in [-1,1]:
        for j in range(length):
            if bridge and abs(j-a+.5)<3: continue
            px,pz=pos(s*w,j-a+.5)
            c=['ad8358','b18d5e','98754f','b79365'][(j*7+j//5)%4]
            d=.52+.085*sin(j*1.7)
            # Leave the buried face and underside out of the stone edging.
            def corner(u,v,h):
                xx,zz=pos(s*w+d*u,j-a+v)
                return xx,h,zz
            for side in [-.5,.5]:
                pts=[corner(side,.01,-.065),corner(side,.01,.13),corner(side,.99,.13),corner(side,.99,-.065)]
                face(c,*pts if (side>0)==vertical else pts[::-1])
            slab(c,px-(d/2 if vertical else .49),pz-(.49 if vertical else d/2),d if vertical else .98,.98 if vertical else d,.13)


def blades(rng,x,y,z,s,colors):
    for j in range(9):
        a=j*2.4
        u,v=cos(a),sin(a)
        h=s*rng.uniform(.42,1.)
        w=s*rng.uniform(.035,.095)
        bend=s*rng.uniform(.21,.67)
        p=[(x-v*w,y,z+u*w),(x+v*w,y,z-u*w),(x+u*bend,y+h,z+v*bend)]
        c=rng.choice(colors)
        face(c,*p)
        face(c,*p[::-1])


def reed_bank():
    # Local +X points into the water. All banks share the same mesh.
    rng=Random(335)
    for i in range(29):
        z=rng.uniform(-3.2,3.2)
        x=rng.uniform(-.9,.47)
        blades(rng,x,-.056,z,rng.uniform(.39,1.21),['668539','94a648','778836','bcb85a'])
        if i%4==0:
            lathe('827768',x,.025,z,[(-.12,.3),(.14,.24),(.25,.1)],6)
        if i%5==0:
            lathe('757f31',x,0,z,[(0,.023),(1.17,.017)],5)
            lathe('b77131',x,1.,z,[(0,.055),(.25,.042)],6)


def roadside():
    rng=Random(802)
    for i in range(56):
        x,z=rng.uniform(-1.1,1.1),rng.uniform(-5.3,5.3)
        blades(rng,x,-.067,z,rng.uniform(.21,.85),['748d39','5c7937','a7ad46','879b41'])
        if i%6==0:
            lathe('85765d',x,-.04,z,[(0,.28),(.15,.235),(.23,.14)],6)
        if i%8==0:
            lathe('ffbe44' if i%3 else 'ed8e68',x,.26,z,[(0,.04),(.11,.134),(.18,.073)],7)


def banana():
    # Thick leaf stalks branch into two drooping halves around a pale midrib.
    for x,z,h in [(0,0,3.24),(.66,.5,1.74),(-.56,-.27,2.16)]:
        lathe('89863e',x,-.08,z,[(0,.24),(.36,.21),(h*.7,.135),(h,.17)],9)
        for i in range(11):
            a=i*2.4+h
            def pt(t,r):
                d=t*h*(.48+.044*(i%5))
                return (x+d*cos(a)-r*sin(a),h*(.84+.52*t-(.34+.062*(i%6))*t*t)-abs(r)*.47,z+d*sin(a)+r*cos(a))
            for j in range(6):
                t,u=j/6,(j+1)/6
                for s in [-1,1]:
                    w=s*h*(.125 if s<0 else .113)
                    p=[pt(t,0),pt(t,w*sin(pi*t)),pt(u,w*sin(pi*u)),pt(u,0)]
                    if s<0:p.reverse()
                    face(['649330','84a937','557e30','9caf41'][i%4],*p)
                    face('587436',*p[::-1])
                face('b8c957',pt(t,-.023),pt(t,.023),pt(u,.023),pt(u,-.023))
    for j in range(3):
        lathe('873847',.7,2.32+j*.16,.15,[(0,.05+j*.043),(.21,.13+j*.035)],7)
