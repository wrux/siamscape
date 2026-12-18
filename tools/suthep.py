"""Scaled Lanna reliquary and tiled summit terrace above the west road."""
from math import cos, pi, sin
from random import Random
from geometry import box, face, gold, lamp, lathe, lower
from terrain import slab

SUN='ffdb72'
BRASS='af6220'
RED='9e3922'
TEAL='24766b'


def parasol(x,z):
    lathe(BRASS,x,0,z,[(.35,.18),(.84,.15),(.97,.06),(3.93,.053)],10)
    for y in (1.,1.85,2.8,3.4):
        lathe(SUN,x,y,z,[(0,.065),(.06,.098),(.12,.065)],8)
    for j in range(3):
        y=3.61+.33*j
        r=.82-.19*j
        lathe(gold,x,y,z,[(0,r),(.12,r*.93),(.21,r*.5),(.4,.067)],16)
        lathe(SUN,x,y,z,[(-.035,r),(.05,r+.024)],16)
        for i in range(16):
            a=i*pi/8
            u,v=x+r*cos(a),z+r*sin(a)
            lathe(SUN if i%2 else BRASS,u,y,v,
                  [(-.22 if j==0 else -.14,.008),(-.08,.056),(0,.034)],5)
    lathe(SUN,x,4.66,z,[(0,.06),(.13,.12),(.48,.004)],8)


def chedi(register):
    # The square plinth fits the existing round obstruction at the summit.
    for y,w,h,c in [(.13,4.35,.36,RED),(.35,4.32,.09,SUN),(.48,4.04,.19,BRASS),
                    (.63,4.1,.12,gold),(.78,3.75,.19,RED),(.9,3.85,.08,SUN)]:
        box(c,0,y,0,w,h,w)
    lights=[]
    for side in [-1,1]:
        for i in range(-6,7):
            box(SUN,i*.256,.782,side*1.88,.102,.102,.022,pi/4)
            box(SUN,side*1.88,.782,i*.256,.022,.102,.102,pitch=pi/4)
        for other in [-1,1]:
            x,z=side*1.96,other*1.96
            parasol(x,z)
            lamp(x,2.32,z,.65)
            lights.append(f'(kind: Paper, position: ({x},2.32,{z}), size: 0.65, lumens: 54000.)')
    for i in range(4):
        y=.94+i*.42
        r=1.86-i*.115
        lathe(gold,0,y,0,[(0,r),(.12,r),(.24,r-.16),(.38,r-.16),(.42,r-.1)],8)
        lathe(SUN,0,y,0,[(.08,r+.016),(.15,r+.016)],8)
        lathe(BRASS,0,y,0,[(.31,r-.15),(.39,r-.15)],8)
    # Bell, lotus collar, and receding rings of the spire.
    lathe('f2ae28',0,2.62,0,[(0,1.38),(.23,1.53),(.31,1.49),(.53,1.24),
          (.98,1.08),(1.48,.96),(1.8,.77),(2.06,.48),(2.18,.42)],24)
    for j in range(24):
        def petal(angle,r,y):
            a=(j+angle)*pi/12
            return (r*cos(a),y,r*sin(a))
        for s in [-1,1]:
            pts=[petal(0,1.51,2.92),petal(.45*s,1.34,3.16),petal(0,1.15,3.6)]
            face(SUN if s==1 else gold,*(pts if s<0 else pts[::-1]))
    for i in range(14):
        r=.69-.04*i
        lathe(SUN if i%3==0 else gold,0,4.79+i*.147,0,
              [(0,r*.86),(.07,r),(.147,r*.84)],16)
    lathe(BRASS,0,6.84,0,[(0,.108),(1.76,.045)],10)
    for j in range(7):
        r=.45-j*.05
        lathe(SUN,0,7.04+j*.207,0,[(0,r),(.061,r),(.18,.05)],12)
    lathe(gold,0,8.47,0,[(0,.05),(.15,.124),(.59,.003)],10)
    lower('suthep-chedi',.95,'(0.,0.,0.,4.35,4.,4.35),(0.,4.,0.,1.8,2.8,1.8),'
          '(0.,6.8,0.,.9,2.3,.9)',register,'lamps: ['+', '.join(lights)+'], ')


def terrace(h):
    rng=Random(478)
    for i in range(-7,7):
        for j in range(-7,7):
            k=max(abs(i+.5),abs(j+.5))
            if k<2: continue
            palette=['bc7148','ae5d37','c2794a'] if k==4.5 else ['dbad79','d49a67','e3b683']
            slab(rng.choice(palette),i*.76+.01,j*.76+.01,.74,.74,h+.013)
            if k==4.5:
                x,z=(i+.5)*.76,(j+.5)*.76
                for r,y,c in [(.31,.02,'ffda81'),(.22,.027,TEAL)]:
                    face(c,(x-r,h+y,z),(x,h+y,z+r),(x+r,h+y,z),(x,h+y,z-r))


# Local offsets from the summit, on the south shoulder of the eastern stair.
PINES=[(9,4.8),(13,6.1),(17,5.3)]


def ground(u,v,r,top,h):
    return h*max(0,min(1,(r-max(abs(u),abs(v)))/(r-top)))


def grove(objects,groups,tup,hill):
    x,z,r,top,h=hill
    ids=[]
    for i,(u,v) in enumerate(PINES):
        key=f'suthep_pine_{i}'
        ids.append(f'"{key}"')
        pos=tup(x+u,ground(u,v,r,top,h),z+v)
        objects.append(f'(id: "{key}", name: "Khasi Pine", prefab: "wood-pine", position: {pos}, '
                       f'yaw: {i*2.1}, interaction: Some("cut_pine"), alternatives: ["borrow_hatchet"], '
                       'collision_radius: 0.9),')
    groups.append('['+', '.join(ids)+'],')


def shoulder(r,top,h):
    """Follow the eastern grade. Keep foliage below the sightline along the stair."""
    from forest import leaflet, limb
    from bagan import loft
    from terrain import blades
    rng=Random(9304)
    def level(u,v):
        return ground(u,v,r,top,h)
    # Retaining stones under the downhill side of the roots are permanent,
    # even when the client swaps to a stump or a low camera model.
    for u,v in PINES:
        y=level(u,v)
        for i in range(-3,4):
            a=i*.43
            x,z=u+.51*cos(a),v+.51*sin(a)
            loft('795537',[(x,level(x,z)-.27,z,.28,.23),(x,y-.084,z,.21,.21),
                           (x,y-.01,z,.14,.13),(x,y,.001+z,.001,.001)],6)
        for i in range(7):
            a=i*.9
            x,z=u+.76*cos(a),v+.76*sin(a)
            blades(rng,x,level(x,z)-.05,z,.35,['855b33','a0813d','728239'])

    for side in (-1,1):
        for j in range(46):
            u=rng.uniform(top+.6,r-.8)
            v=side*rng.uniform(2.86,min(u-.22,9.8))
            if any((u-x)**2+(v-z)**2<1.35 for x,z in PINES):
                continue
            y=level(u,v)
            if j%3==0:
                # Fractured stone ledges, laid in short, uneven runs.
                for k in range(3):
                    x=u+rng.uniform(-.21,.21)
                    z=v+side*.38*k
                    b=level(x,z)
                    w=rng.uniform(.24,.5)
                    loft(rng.choice(['766450','928168','665b51']),
                         [(x,b-.7,z,w,.41),(x,b+.15,z,w*.92,.35),
                          (x-.12,b+.35,z,w*.65,.27),(x-.16,b+.39,z,.001,.001)],6)
            for i in range(7):
                leaflet((u,y-.07,v),i*.9,rng.uniform(.34,.68),
                        rng.uniform(.31,.94),.123,rng.choice(['548237','96ad4c','346039']))
            if j%4==0:
                limb((u,y-.04,v),(u+.11,y+.79,v),.022,.012,'64913b',4)
                for k in range(4):
                    a=k*2.4
                    for i in range(5):
                        leaflet((u+.11+.05*cos(a),y+.79-.083*k,v+.05*sin(a)),
                                i*1.257,.103,.044,.055,'ffb658' if side>0 else 'f89f99')
        # Lower-growing fern banks near the landing, with occasional bare steps.
        for i in range(92):
            u=rng.uniform(top+.27,r-.42)
            v=side*rng.uniform(2.31,3.59)
            if sin(.92*u+side)<-.68: continue
            blades(rng,u,level(u,v)-.05,v,rng.uniform(.25,.63),
                   ['65913f','7c963c','b3b84c','557d3d'])
