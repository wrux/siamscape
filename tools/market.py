"""Rebuild stall models with python3 tools/market.py."""
from math import sin, cos, pi
from geometry import face, box, lathe, save, save_with_cutaway, wood, dark, rim, gold

def awning(cloth,trim):
    # Canvas under tension, a scalloped valance, braid and dangling tassels.
    for i in range(13):
        x=(i-6)*.46
        color=trim if i%3==1 else cloth
        def sample(u,t):
            p=x+.46*(u-.5)
            fold=sin(pi*u)
            sag=.135*(1-(p/3)**2)
            if t<=1:
                height=4.405-1.22*t-.117*sin(pi*t)-sag*t
                return (p,height+.036*fold,2.18*t)
            return (p,3.185-sag+.036*fold-(.256+.145*fold)*(t-1),
                    2.18+.051*fold*(t-1))
        profile=[0,.22,.5,.78,1,1.11,1.19,1.78,1.88,2]
        for j in range(4):
            u,v=j/4,(j+1)/4
            for a,b in zip(profile,profile[1:]):
                col=gold if a in (1.11,1.78) else color
                patch=[sample(u,a),sample(u,b),sample(v,b),sample(v,a)]
                face(col,*patch)
                face('884a2b',*reversed(patch))
        if i%3==1:
            _,h,z=sample(.5,2)
            lathe(gold,x,h,z,[(-.165,.046),(-.052,.012),(-.034,.035),(.014,.02)],7)
    # The back slope is plain striped fabric.
    for i in range(13):
        box(trim if i%3==1 else cloth,(i-6)*.46,3.765,-1.09,.46,.08,2.51,pitch=-.5)

def stall(name,cloth,trim,goods,silk=False):
    # Local +Z faces the lane. Tied posts, split bamboo wall and stepped plinth.
    for s in [-1,1]:
        for z in [-1.35,1.35]:
            x=s*2.55
            box(dark,x,1.61,z,.18,3.4,.18)
            box(wood,x,1.63,z,.2,3.1,.2)
            for y in [.22,2.82,2.94,3.15]:
                box(gold,x,y,z,.235,.065,.235)
            box(rim,s*2.24,2.82,z,.11,1,.13,-s*.78)
        box(dark,0,3.18,s*1.35,5.8,.19,.19)
        box(wood,s*2.55,3.12,0,.18,.17,4.3)
        for side in [-1,1]:
            box(rim,2.58*s,3.71,side*1.04,.18,.15,2.47,pitch=side*.5)
        box(gold,s*3.07,4.45,0,.75,.1,.14,s*.64)
    for i in range(25):
        box([rim,wood,'935839'][i%3],(i-12)*.21,1.44,-1.37,.201,2.95,.09)
    for y in [.24,1.4,2.84]:
        box(dark,0,y,-1.38,5.34,.13,.18)
    box(dark,0,4.32,0,6.24,.19,.21)
    awning(cloth,trim)
    box(dark,0,.55,1.23,4.93,1.14,1.12)
    for i in range(16):
        box([wood,rim,'9f6339'][i%3],(i-7.5)*.30,.56,1.805,.285,.96,.07)
    for y in [.14,1.03]:
        box(dark,0,y,1.85,4.95,.085,.1)
    box(rim,0,1.15,1.25,5.08,.13,1.36)
    for i in range(9):
        x=(i-4)*.51
        box('69341f',x,.594,1.86,.306,.306,.025,pi/4)
        box('c28343',x,.594,1.882,.229,.229,.023,pi/4)
        box('683923',x,.594,1.897,.09,.09,.024,pi/4)
    for i,col in enumerate(goods):
        x=(i-2)*.93
        if silk:
            box(col,x,2.22,-.96,.79,1.55,.11)
            for y in [1.57,1.66,2.87]:
                box(gold,x,y,-.89,.8,.04,.04)
        else:
            lathe('b37839',x,1.21,1.35,[(0,.31),(.23,.45),(.27,.44)])
            for y,r in [(.08,.37),(.24,.46)]:
                lathe('edd080',x,1.21+y,1.35,[(0,r),(.033,r)])
            for j in range(16):
                a=j*pi/8
                lathe('e4ab61',x+.435*cos(a),1.422,1.35+.435*sin(a),[(0,.018),(.071,.019)],5)
    for x in [-2.52,2.52]:
        box(dark,x,2.81,1.91,.036,.56,.036)
        lathe('cf3921' if not silk else 'f78526',x,2.40,1.91,[(-.31,.14),(-.15,.262),(.15,.262),(.31,.14)])
        for y in [2.09,2.71]:
            lathe(gold,x,y,1.91,[(-.05,.155),(.05,.155)])
        box(gold,x,1.94,1.91,.048,.27,.048)
    # Terracotta jars with broad, folded tropical leaves.
    for sign in [-1,1]:
        x,z=sign*3.05,1.18
        lathe('ac5630',x,0,z,[(0,.29),(.19,.43),(.59,.47),(.80,.32),(.86,.37)])
        lathe('703926',x,.85,z,[(0,.39),(.07,.39)])
        for j in range(11):
            angle=j*2.4
            length=.74+.21*(j%4)
            def leaf(t,side):
                reach=length*t*(.76 if j<7 else .35)
                width=sin(pi*t)*.16*side
                return (x+reach*cos(angle)-width*sin(angle),
                        .9+length*(t*(1.95 if j<7 else 2.25)-t*t*(1.4 if j<7 else .85))-.06*abs(side),
                        z+reach*sin(angle)+width*cos(angle))
            for side,col in [(-1,'58782d'),(1,'83a342')]:
                for k in range(4):
                    t,u=k/4,(k+1)/4
                    tri=[leaf(t,0),leaf(u,0),leaf(u,side),leaf(t,side)]
                    face(col,*tri)
                    face(col,*reversed(tri))
    save_with_cutaway(name, 1.88)

    # Independent of the roof and counter so either view can show a restock.
    for i,col in enumerate(goods):
        x=(i-2)*.93
        if silk:
            for j in range(4):
                box(goods[(i+j)%5],x,1.28+j*.136,1.31,.82,.13,.92)
                box(gold,x-.21,1.28+j*.136,1.31,.04,.14,.94)
                box(gold,x+.28,1.28+j*.136,1.31,.018,.14,.94)
        elif name=='herbs' and i%2==0:
            # Folded leaves radiate from the basket in two tiers.
            for j in range(19):
                angle=j*2.4
                reach=.45 if j<11 else .26
                h=1.72+.06*(j%3)+.12*(j>=11)
                def point(r,y,w):
                    return (x+r*cos(angle)-w*sin(angle),y,1.35+r*sin(angle)+w*cos(angle))
                for sign,tint in [(-1,'397632'),(1,col)]:
                    blade=[point(0,1.44,0),point(.6*reach,h-.07,sign*.105),
                           point(reach,h,0),point(.57*reach,h-.025,0)]
                    face(tint,*blade)
                    face(tint,*reversed(blade))
        else:
            for j in range(12):
                a=j*pi/3.5
                radius=.29 if j<7 else (.14 if j<11 else 0)
                lathe(col,x+radius*cos(a),1.48+(.16 if j>=7 else 0)+(.15 if j==11 else 0),1.35+radius*sin(a),
                      [(-.09,.08),(0,.14),(.10,.09),(.125,.04)],8)
                if j>=7:
                    box('657b2a',x+radius*cos(a)+.038,1.77+.15*(j==11),1.35+radius*sin(a),.14,.024,.067,.43)
    save(name+'-stock')

def closed_counter(baskets):
    y=1.525 if baskets else 1.22
    if baskets:
        for i in range(5):
            x=(i-2)*.93
            lathe('b78145',x,1.49,1.35,[(0,.46),(.034,.43)])
    # Cinnabar runner with gilt borders and a hanging hourglass panel.
    box('a12e25',0,y+.015,1.32,4.84,.03,1.21)
    for z in [.79,1.85]:
        box(gold,0,y+.036,z,4.82,.012,.042)
    for i in range(-4,5):
        x=i*.5
        box('edab51',x,y+.037,1.32,.23,.012,.23,0,0)
        box('72211b',x,y+.047,1.32,.13,.012,.13)
    box('79201b',0,(y+.32)/2,1.96,1.04,y-.25,.08)
    for x in [-.46,.46]:
        box(gold,x,(y+.32)/2,2.01,.035,y-.28,.03)
    mid=(y+.32)/2
    for sign in [-1,1]:
        box(gold,0,mid+.31*sign,2.02,.66,.06,.04)
        tri=[(-.27,mid+.26*sign,2.03),(.27,mid+.26*sign,2.03),(0,mid,2.03)]
        face('ffe497',*tri)
        face('ffe497',*reversed(tri))
    save('closed-baskets' if baskets else 'closed-cloth')

closed_counter(True)
closed_counter(False)

stall('orchard','b83b28','ffdf9b',['ec9222','99bf35','c52423','f1c337','733758'])
stall('herbs','2c7661','d3c883',['7a9c31','e4a52d','589c3c','b34920','afd348'])
stall('indigo','284465','598293',['783450','206d73','d49b45','9d3337','3d5293'],True)
stall('saffron','cd7426','ffd076',['32566b','13765d','b12931','843862','cb7342'],True)

# Exchange counter with a brass balance, ledger, coin stacks and jade pennants.
for s in [-1,1]:
    box(wood,1.48*s,1.64,0,.16,3.28,.16)
    for y in [.2,1.19,2.02,3.14]:
        box(gold,1.48*s,y,0,.22,.1,.22)
    lathe(gold,1.48*s,3.26,0,[(0,.18),(.42,.01)],8)
    box('147065',1.48*s,2.49,.16,.56,.99,.06)
    box(gold,1.48*s,2.48,.2,.31,.31,.04,pi/4)
box(dark,0,.61,0,2.94,1.09,1.33)
for i in range(12):
    box([rim,wood][i%2],(i-5.5)*.236,.62,.69,.228,.99,.075)
for y in [.16,1.15]:
    box('64331e',0,y,0,3.26,.18,1.62)
    box(gold,0,y,.83,3.14,.045,.05)
box('166455',0,.62,.76,.56,.56,.04,pi/4)
box(gold,0,.62,.79,.33,.33,.04,pi/4)
box(wood,0,3.09,0,3.52,.18,.23)
for s in [-1,1]:
    for i in range(10):
        box(['2b8271','248275','e9a955'][i%3],(i-4.5)*.36,3.31,.37*s,.359,.09,.92,pitch=s*.48)
    box(gold,0,3.09,.78*s,3.68,.085,.09)
    x=.55*s
    for t in [-1,1]:
        box(gold,x+.135*t,1.81,.08,.025,.72,.026,-.4*t)
    lathe(gold,x,1.46,.08,[(0,.11),(.12,.36),(.16,.36)])
box(gold,0,1.83,0,.09,1.25,.085)
box(gold,0,2.19,.08,1.75,.075,.09)
lathe(gold,0,2.41,0,[(0,.13),(.19,0)])
box('fcdda2',-.8,1.275,.47,.57,.06,.49)
for i in range(4):
    box('764834',-.81,1.313,.32+.09*i,.42,.01,.022)
for i in range(3):
    for j in range(i+2):
        lathe('e9ae36',.63+.235*i,1.24+.055*j,.46,[(0,.11),(.05,.11)],8)
save_with_cutaway('exchange', 1.42)
