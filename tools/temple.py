"""Generate the Wat Saphan compound, plaza and handcart."""
from math import sin,cos,pi
from random import Random
from geometry import foliage,lamp,box,face,lathe,save,save_with_cutaway,gold,dark,wood,rim

rng=Random(40)
ivory='f3dfb8'
stone='ceb190'
red='953328'
jade='237364'
brass='c38325'
shadow='492722'

def spire(x,y,z,k):
    for c,profile in [
        (brass,[(0,1.05),(.25,1.05),(.32,.88)]),
        (gold,[(.32,.88),(.44,.99),(.56,.97),(.65,.74),(1.24,.61),(1.71,.33)]),
        (brass,[(1.7,.39),(1.88,.39)]),
        ('ffce56',[(1.88,.31),(2.55,.15),(3.34,.012)])]:
        lathe(c,x,y,z,[(h*k,r*k) for h,r in profile],12)
    for i in range(5):
        lathe(gold,x,y+(1.89+.15*i)*k,z,[(0,(.38-i*.05)*k),(.087*k,(.38-i*.05)*k)],12)

def roof(width, length, base, z, color):
    # Each pitched plane has a jade border and gilded bargeboards.
    run=width/2
    peak=base+run*.79
    for s in [-1,1]:
        for i in range(11):
            w=run/11
            x=(i+.5)*w
            tint=jade if i>=9 else color[i%len(color)]
            box(tint,s*x,peak-x*.79,z,w*1.29,.16,length,-s*.669)
        for t in [-1,1]:
            end=z+t*length*.5
            if s==1: face(red,(0,peak,end),(-t*run,base,end),(t*run,base,end))
            for dy,c in [(0.,brass),(.13,gold),(-.28,gold)]:
                box(c,s*run*.5,peak-run*.395+dy,end+t*.08,run*1.28,.11,.16,-s*.669)
            for i in range(4):
                box(gold,s*(run+.09*i),base+.065*i*i,end,.17,.27+.09*i,.17,-s*(.62-.16*i))
            for i in range(1,5):
                height=run*(.66-.106*i)
                box(gold,run*.13*i*s,base+.1+height/2,end+t*.09,.11,height,.1)
                box(brass,run*.13*i*s,base+.1+height*.52,end+t*.16,.28,.28,.075,pi/4)
            if s==1:
                box(gold,0,base+.08,end+t*.11,run*2,.17,.16)
                box(gold,0,base+run*.36,end+t*.19,run*.21,run*.21,.11,pi/4)
                box(jade,0,base+run*.36,end+t*.26,run*.13,run*.13,.1,pi/4)
        box(gold,run*s,base,z,.16,.16,length)
        box(jade,run*s,base-.2,z,.2,.22,length)
        box(gold,run*s,base-.37,z,.21,.11,length)
        box(gold,.15*s,peak+.39,z,.15,1.12,.16,-s*.34)
        spire(0,peak-.04,z+s*length*.5,.42)
    box(brass,0,peak+.06,z,.31,.29,length+.3)

# The footprint of the hall fits the original seven metre collision radius.
for y,w,d,c in [(.13,9.6,9.8,stone),(.38,9.27,9.4,ivory),(.64,9.,9.,stone),(.82,9.4,9.2,ivory)]:
    box(c,0,y,0,w,.26,d)
for i in range(6):
    box([stone,ivory][i%2],0,.08+i*.15,6.26-i*.31,3.1,.16,.34)
box(ivory,0,3.,-.6,6.95,4.2,6.65)
for s in [-1,1]:
    for z in [-3.9,-1.35,1.2,3.85]:
        x=4.12*s
        box(ivory,x,2.91,z,.41,4.,.41)
        for y,w,h,c in [(.99,.68,.24,stone),(1.25,.56,.27,red),(1.42,.59,.1,gold),(4.31,.53,.13,gold),(4.53,.65,.29,red),(4.78,.78,.2,gold)]:
            box(c,x,y,z,w,h,w)
    for z in [-2.82,-.6,1.62]:
        for x,c,h,d in [(3.5,gold,2.65,1.45),(3.56,red,2.42,1.25),(3.63,shadow,2.15,1.02)]:
            box(c,x*s,2.9,z,.11,h,d)
        for dz in [-.31,0,.31]:
            box(brass,s*3.7,2.9,z+dz,.09,2.14,.055)
    for x in [1.74,3.12]:
        box(ivory,x*s,2.96,3.86,.45,4.02,.45)
        for y in [1.16,4.46]:
            box(red,x*s,y,3.86,.57,.47,.57)
            for dy in [-.24,.24]:
                box(gold,x*s,y+dy,3.86,.62,.09,.62)
    lathe(brass,s*2.43,3.6,4.3,[(0,.025),(1.43,.025)])
    lamp(s*2.43,3.29,4.3,.93)
    for z in [4.35,5.04,5.7]:
        spire(s*1.85,.12, z, .47 if z==4.35 else .35)
for z,c,w,h in [(2.8,brass,2.78,3.81),(2.9,red,2.52,3.57),(3.,gold,2.3,3.4),(3.1,shadow,2.05,3.26)]:
    box(c,0,.94+h/2,z,w,h,.12)
for x in [-.53,.53]:
    box('733022',x,2.5,3.2,.94,3.1,.08)
    for y in [1.67,2.51,3.35]:
        box(gold,x,y,3.26,.47,.47,.09,pi/4)
roof(11.,9.6,5.,0.,['bf4826','d65b2b','b23f21'])
roof(9.3,7.8,6.66,-.32,['d15326','b63f1d'])
roof(7.8,6.1,8.,-.61,['bc461e','ce5521'])
spire(0,10.98,-.6,1.06)
save_with_cutaway('wat-saphan',1.01)

# Paving uses a single mesh with narrow darker joints, warm borders and inset diamonds.
box('826049',0,-.027,0,16.4,.13,56.2)
for i in range(16):
    for j in range(56):
        x,z=i-7.5,j-27.5
        edge=i in (0,15) or j in (0,55)
        band=i in (1,14) or j in (1,54)
        tint=rng.choice(['c5ab89','cdb28e','c3a887','cab08e','bfa482'])
        if edge: tint=rng.choice(['b36b48','9e5336','ad6743'])
        elif band: tint='daa867'
        face(tint,(x-.487,.043,z-.487),(x-.487,.043,z+.487),(x+.487,.043,z+.487),(x+.487,.043,z-.487))
        if band and (i+j)%3==0:
            face('853e2a',(x-.32,.046,z),(x,.046,z+.32),(x+.32,.046,z),(x,.046,z-.32))
for s in [-1,1]:
    for i in range(28):
        box(stone,s*8.21,.019,i*2-27,.28,.14,1.97)
    box('743f2f',s*6,.049,0,.085,.009,54)
save('wat-plaza')

# Two spoked wheels with iron tyres, teak shafts, baskets and earthenware.
for s in [-1,1]:
    for i in range(16):
        a=2*pi*i/16
        for r,c in [(.77,rim),(.84,'44342c')]:
            box(c,r*cos(a),.89+r*sin(a),s*1.04,.1,r*.41,.14,a)
        if i%2==0:
            box(wood,.39*cos(a),.89+.39*sin(a),s*1.04,.77,.072,.08,a)
    box(brass,0,.89,s*1.04,.3,.3,.25)
    box(wood,.53,1.,s*.63,3.98,.13,.14)
    for x in [-1.3,0,1.3]:
        box(dark,x,1.46,.85*s,.1,.88,.1)
    for y in [1.29,1.66]:
        box(rim,0,y,s*.84,2.7,.16,.08)
        box(wood,s*1.29,y,0,.1,.18,1.74)
    box(dark,-1.16,.55,s*.58,.12,1.08,.11)
for i in range(9):
    box([wood,rim][i%2],0,1.12,(i-4)*.19,2.6,.1,.18)
for i in range(3):
    for s in [-1,1]:
        x,z=(i-1)*.8,s*.4
        lathe('be8649',x,1.17,z,[(0,.26),(.59,.38),(.64,.38)])
        for y in [1.52,1.76]:
            lathe('ecc678',x,y,z,[(0,.39),(.034,.39)])
        for j in range(7):
            a=j*pi/3
            r=.22 if j!=6 else 0
            lathe(['e59e32','8eab3c','c03b23'][i],x+r*cos(a),1.85+.09*(j==6),z+r*sin(a),[(-.08,.08),(0,.12),(.1,.05)],6)
save('fruit-cart')

# Bell-shaped gilded monuments surrounding the spirit courtyard.
for i,c in enumerate([stone,ivory,stone,ivory,brass]):
    w=4.55-.21*i
    box(c,0,.15+.27*i,0,w,.28,w)
for s in [-1,1]:
    for t in [-1,1]:
        spire(s*1.67,1.15,t*1.67,.54)
spire(0,1.3,0,1.88)
save_with_cutaway('chedi',1.4)

lathe('70432d',0,0,0,[(0,.76),(.56,.49),(1.19,.42),(2.9,.34),(4.4,.22)],9)
for i in range(7):
    a=i*2*pi/7
    dx,dz=cos(a),sin(a)
    for j in range(6):
        t=j/6
        lathe('825239',dx*t,.02,dz*t,[(0,.45-.3*t),(.89-.82*t,.12)],6)
        lathe('764932',dx*t*1.64,2.5+t*1.72,dz*t*1.64,[(0,.26),(.44,.23)],7)
    x,z=dx*2.41,dz*2.41
    h=4.43+rng.uniform(0,.74)
    foliage(rng,x,h,z,1.84,rng.choice(['639040','70973b','41743a','5e8437']))
    foliage(rng,x*.75,h+1.32,z*.75,1.58,rng.choice(['84a13c','759c40','9eaf48']))
    for j in range(7):
        spread=rng.uniform(-.73,.73)
        ox=x+1.55*dx+spread*dz
        oz=z+1.55*dz-spread*dx
        foliage(rng,ox,h+rng.uniform(.08,.67),oz,.22,rng.choice(['ffd3a2','fc958a','faafa0']))
foliage(rng,0,6.99,0,1.93,'91ad4b')
save_with_cutaway('blossom-tree',1.22)

# Ceramic planters for the edges of the tiled walk.
lathe('217273',0,.04,0,[(0,.38),(.32,.64),(.79,.59),(.86,.7)],12)
for y in [.16,.68,.82]:
    lathe(gold,0,y,0,[(0,.65),(.07,.66)],12)
for i in range(13):
    a=i*2.4
    dx,dz=cos(a),sin(a)
    length=rng.uniform(.47,1.03)
    height=rng.uniform(.42,1.02)
    def leaf(t,s):
        w=sin(t*pi)*s*.18
        return (dx*t*length+w*dz,.9+height*(t*2.7-t*t*2.04)-abs(w)*.51,dz*t*length-w*dx)
    for j in range(5):
        for side,c in [(-1,'42723b'),(1,'88a83f')]:
            t=j/5
            points=[leaf(t,0),leaf(t+.2,0),leaf(t+.2,side),leaf(t,side)]
            face(c,*points)
            face(c,*reversed(points))
for i in range(7):
    x,z=.29*cos(i*2.4),.29*sin(i*2.4)
    h=1.64+rng.uniform(.03,.46)
    lathe('629037',x,.88,z,[(0,.026),(h-.88,.021)],5)
    lathe('ef805b',x,h,z,[(0,.06),(.19,.156),(.3,.08)],7)
    lathe('ffca48',x,h+.29,z,[(0,.082),(.09,.04)],7)
save('flower-pot')

# Open bell pavilion. The low model leaves the plaque and plinth accessible.
for y,w,h,c in [(.09,3.55,.18,stone),(.24,3.36,.14,ivory),(.37,3.23,.13,brass),(.48,3.3,.12,red)]:
    box(c,0,y,0,w,h,w*.72)
for s in (-1,1):
    for t in (-1,1):
        x,z=s*1.29,t*.76
        lathe(red,x,.52,z,[(0,.183),(2.75,.145)],12)
        for y in (.54,.82,2.95):
            lathe(gold,x,y,z,[(0,.214),(.085,.22),(.13,.178)],12)
        box(red,s*.99,2.89,z,.17,1.05,.18,-s*.84)
    box(dark,0,3.18,s*.76,3.35,.22,.29)
    lathe(brass,s*1.27,2.94,1.17,[(0,.025),(.37,.025)])
    lamp(s*1.27,2.7,1.17,.64)
box(dark,0,3.19,0,.29,.29,2.44)
roof(3.91,2.67,3.41,0,['aa4122','bf5128','a83722'])
lathe(brass,0,2.62,0,[(0,.14),(.19,.214),(.28,.094),(.51,.094)],12)
lathe('836043',0,1.05,0,[(0,.80),(.1,.79),(.25,.64),(1.23,.52),(1.45,.46),(1.61,.23)],24)
for y,r in [(1.04,.81),(1.22,.737),(1.38,.66),(2.16,.57),(2.29,.556),(2.47,.51)]:
    lathe(gold,0,y,0,[(0,r),(.043,r)],24)
for k in range(16):
    a=k*pi/8
    lathe(brass,.59*cos(a),1.65,.59*sin(a),[(0,.04),(.145,.079),(.32,.028)],7)
for x in [-.85,-.46,0,.46,.85]:
    lathe(red,x,2.77,1.16,[(0,.017),(.46,.017)])
    lathe('cc7742',x,2.5,1.16,[(0,.16),(.08,.121),(.227,.096),(.29,.028)])
    lathe(gold,x,2.48,1.16,[(0,.167),(.04,.167)])
    box(gold,x,2.36,1.16,.154,.154,.026,pi/4)
box(dark,0,.82,1.02,1.19,.65,.14)
box(gold,0,.82,1.105,1.06,.52,.045)
box(red,0,.82,1.132,.986,.452,.027)
for i in range(3):
    box(ivory,0,.706+i*.11,1.15,.52+.13*i,.032,.012)
save_with_cutaway('bell-pavilion',1.18)
