"""A second southern crossing and wayfinding for the five old city gates."""
from math import pi, sin, cos
from random import Random
from crossings import HALF_LANE
from geometry import box, dark, face, gold, lamp, lower, wood
from terrain import slab

X,Z=-256,-512
WEST=-15
WALL_CENTRE=-16.5
# Colour and motif are game wayfinding choices. The four main roads keep
# their original axes. Local +Z points out of the walled city.
GATES=[
    ('chang_phueak','Chang Phueak',0,-30,pi,'24564d'),
    ('suan_dok','Suan Dok',-30,0,-pi/2,'643774'),
    ('tha_phae','Tha Phae',30,0,pi/2,'226185'),
    ('chiang_mai_gate','Chiang Mai',0,30,0,'a73a28'),
    ('saen_pung','Saen Pung',WEST,30,0,'b56919'),
]


def wall(register):
    rng=Random(471)
    # The entire old southwest 27-unit section is replaced at its old origin.
    gap=WEST-WALL_CENTRE
    boxes=[]
    lamps=[]
    for side,limit in [(-1,-13.5),(1,13.5)]:
        edge=gap+side*HALF_LANE
        mid=(edge+limit)/2
        width=abs(limit-edge)
        boxes.append(f'({mid},0.,0.,{width},4.,1.6)')
        box('783e2d',mid,.39,0,width,.98,1.5)
        box('66382b',mid,1.99,0,width,2.28,1.29)
        # Staggered courses and a dark coping on the old red brick.
        for row in range(10):
            y=.18+.3*row
            n=round(width/1.14)
            breaks=[0]+[(k-.5*(row%2))*width/n for k in range(1,n+row%2)]+[width]
            for l,r in zip(breaks,breaks[1:]):
                box(rng.choice(['a65335','b4613d','954429','bc7149']),
                    edge+side*(l+r)/2,y,0,r-l-.028,.279,1.55 if row<3 else 1.36)
        box('c38454',mid,3.11,0,width,.16,1.47)
        for j in range(2,int(width/1.47)+1):
            x=edge+side*(j-.5)*1.47
            box('99432f',x,3.48,0,.94,.69,1.31)
            box('bd7041',x,3.85,0,1.02,.13,1.38)
        # Recessed teak door leaves folded back against the returns.
        x=edge+.83*side
        boxes.append(f'({x},0.,0.,1.66,5.4,3.45)')
        box('743523',x,.37,0,1.64,.93,3.18)
        for k in range(12):
            for j in range(3):
                box(rng.choice(['94422c','b36442','a14d31']),x,1.01+.27*k,
                    j-1,1.54,.25,.98)
        for k in range(7):
            box(wood,edge+.065*side,2.16,(k-3)*.36,.115,3.89,.346)
        for y in [.75,2.31,3.78]:
            box(dark,edge+.064*side,y,0,.128,.107,2.65)
        for y,w,h,c in [(4.22,1.64,.17,'d18755'),(4.44,1.45,.29,'89412e'),
                        (4.65,1.26,.16,'ba6d44'),(4.86,1,.29,'91462c')]:
            box(c,x,y,0,w,h,w+1.59)
        for front in (-1,1):
            box(dark,x,2.54,front*1.54,1.18,2.65,.16)
            for j in range(-2,3):
                box('783025',x+j*.21,2.54,front*1.642,.2,2.49,.07)
            box(wood,x,3.96,front*1.79,.13,.15,.99)
            box(gold,x,2.13,front*1.7,.5,.5,.08,pi/4)
            lamp(x,3.37,front*2.12,.92)
            lamps.append(f'(kind: Paper, position: ({x},3.37,{front*2.12}), size: 0.92, lumens: 86000.)')
    lower('lanna-saen-pung',.91,','.join(boxes),register,'lamps: ['+', '.join(lamps)+'], ')


def lane(register):
    rng=Random(518)
    # Local origin at the gateway, with a narrow continuation between homes.
    for i in range(-18,16):
        if 2<=i<12:
            continue
        width=1 if i<-7 else 2
        for j in range(-width,width):
            slab(rng.choice(['c99562','c08e55','d0a266','e0ae74']),
                 j+.014,i+.013,.972,.974,.021)
        for sign in (-1,1):
            slab('93522b',sign*width-.09,i,.18,.98,.027)
    register('lanna-saen-lane')


def banner(kind,c,register):
    # A folded hanging textile with alternating gold diamonds and split tails.
    for s in (-1,1):
        x=s*5.56
        box(dark,x,1.61,.08,.13,3.43,.13)
        box(dark,x,3.19,.32,.13,.14,.77)
        box(gold,x,3.12,.55,1.21,.078,.09)
        for j in range(8):
            h=3.1-j*.31
            z=.57+.07*sin(j*1.6)
            t=.57+.07*sin((j+1)*1.6)
            for a,b,col in [(-.45,-.39,gold),(-.39,.39,c),(.39,.45,gold)]:
                face(col,(x+a,h,z),(x+a,h-.31,t),(x+b,h-.31,t),(x+b,h,z))
        for j in range(3):
            y=2.68-j*.68
            box(gold,x,y,.67,.39,.39,.032,pi/4)
            box(c,x,y,.7,.236,.236,.034,pi/4)
            box('fff1bc',x,y,.73,.095,.095,.032,pi/4)
        for j in range(-2,3):
            length=.43-.067*abs(j)
            box(gold,x+j*.18,.63-length/2,.6,.065,length,.052)
    register('lanna-banner-'+kind)


def build(place,register,detail,districts,tup):
    wall(register)
    lane(register)
    place('lanna-saen-lane',X+WEST,Z+30)
    place('crossing-8',X+WEST,Z+37)
    detail.rect(X+WEST-1,Z+12,X+WEST+1,Z+23,'c99562')
    detail.rect(X+WEST-2,Z+23,X+WEST+2,Z+45,'c99562')
    detail.rect(X+WEST-2,Z+33,X+WEST+2,Z+41,'cd9848')
    for kind,name,x,z,yaw,c in GATES:
        banner(kind,c,register)
        u,v=sin(yaw),cos(yaw)
        place('lanna-banner-'+kind,X+x+.91*u,Z+z+.91*v,0,yaw)
        w,d=(5,6) if z==0 else (6,5)
        bounds=tup(X+x-w,Z+z-d,X+x+w,Z+z+d)
        entry=tup(X+x+3*u,Z+z+3*v)
        districts.insert(0,f'(id: "{kind}", name: "{name} Gate", bounds: {bounds}, entry: {entry}),')
