"""Champa-lined ascents and the summit of Phousi, Luang Prabang."""
from math import atan, cos, hypot, pi, sin
from random import Random
from forest import leaflet, limb, tint
from geometry import box, face, gold, lathe, lower, painted_face, save
from terrain import slab

X,Z=128,-523
SUN='ffd566'
CREAM='efdcb0'
OCHRE='b6782c'


def flower(p,angle,k):
    x,y,z=p
    for i in range(5):
        a=angle+2*pi*i/5
        def point(r,w,h):
            return (x+k*(r*cos(a)-w*sin(a)), y+k*h, z+k*(r*sin(a)+w*cos(a)))
        pts=[p,point(.098,.044,.043),point(.164,.017,.043),
             point(.186,-.046,.031),point(.133,-.089,.03),point(.062,-.058,.012)]
        face('fffbe4',*pts)
        face('eadfbc',*pts[::-1])
    lathe('ffba34',x,y,z,[(0,.042*k),(.038*k,.033*k)],6)


def champa_roots(bark):
    limb((0,-.65,0),(-.09,.6,.03),.41,.28,bark,9)
    limb((-.09,.6,.03),(.11,1.23,.04),.29,.235,bark,9)
    for j in range(7):
        a=j*2*pi/7
        limb((0,.31,0),(.71*cos(a),-.51,.71*sin(a)),.19,.063,'6f5742')


def champa(register):
    # Thick, repeatedly forked branches carry rosettes at their tips.
    rng=Random(918)
    bark='937859'
    champa_roots(bark)
    for j in range(6):
        a=j*2.4
        elbow=(.78*cos(a),1.83+.19*j,.78*sin(a))
        limb((.11,1.17,.04),elbow,.2,.138,bark)
        for s in (-1,1):
            b=a+s*.51
            r=rng.uniform(1.35,1.92)
            y=2.93+.267*j+rng.uniform(-.32,.29)
            fork=(r*cos(b),y-.65,r*sin(b))
            limb(elbow,fork,.146,.093,tint(bark,1.05))
            for m in (-1,1):
                c=b+.32*m
                tip=((r+.24)*cos(c),y+.161*m,(r+.24)*sin(c))
                limb(fork,tip,.095,.049,tint(bark,1.16))
                for i in range(11):
                    leaflet(tip,i*2.4+b,rng.uniform(.59,.99),.058*i-.18,.167,
                            ['245436','448142','82a94a'][i//4])
                bud=(tip[0],tip[1]+.47,tip[2])
                limb(tip,bud,.037,.024,'879331',4)
                for i in range(4):
                    d=i*2.4+b
                    p=(bud[0]+.181*cos(d),bud[1]+.05*i,bud[2]+.181*sin(d))
                    limb(bud,p,.019,.012,'bb9742',4)
                    flower(p,d,1.08)
    register('champa','sight_boxes: [(0.,0.,0.,2.2,1.72,2.2),(0.,1.7,0.,6.5,4.2,6.5)], '
             'cutaway_model: Some("models/champa-low.glb"), ')
    # Identical root flare with a leafy shoot in the shortened view.
    champa_roots(bark)
    for j in range(9):
        leaflet((.11,1.19,.04),j*2.4,.69,.044*j-.11,.14,'568341')
    flower((.11,1.36,.04),0,1.1)
    save('champa-low')


def summit(register):
    # Limewashed plinth and a faceted lotus bud above three gilt mouldings.
    for y,w,h,c in [(.12,4.33,.33,'a97655'),(.35,4.21,.15,CREAM),(.74,3.87,.65,'f9e8bf'),
                    (1.11,4.09,.17,'d9b67f'),(1.25,3.87,.14,CREAM),
                    (1.46,3.47,.32,'ffedc5'),(1.66,3.62,.14,CREAM),
                    (1.8,3.37,.15,OCHRE),(1.96,3.18,.18,SUN)]:
        box(c,0,y,0,w,h,w)
    for i in range(3):
        r=1.53-.15*i
        lathe(gold,0,2.03+.32*i,0,[(0,r),(.09,r+.042),(.27,r-.095),(.34,r)],12)
    lathe(gold,0,2.99,0,[(0,1.15),(.36,.99),(1.01,.77),(1.47,.64),
                           (1.68,.66),(1.86,.77),(2.04,.76),(2.57,.44),(3.02,.27)],12)
    for i in range(12):
        a=pi*i/6
        limb((1.16*cos(a),3.01,1.16*sin(a)),(.66*cos(a),4.48,.66*sin(a)),.051,.027,SUN,4)
    for i in range(9):
        r=.454-.039*i
        lathe(SUN if i%2 else gold,0,5.81+i*.26,0,[(0,r),(.074,r),(.29,r-.065)],10)
    lathe(SUN,0,8.12,0,[(0,.098),(.38,.077),(.49,.14),(.64,.104),(1.16,.003)],10)
    for s in (-1,1):
        for t in (-1,1):
            x,z=1.83*s,1.83*t
            lathe(OCHRE,x,.38,z,[(0,.08),(2.62,.046)],6)
            for i in range(3):
                lathe(SUN,x,2.8+.21*i,z,[(0,.41-i*.09),(.18,.15-i*.06),(.41,.017)],10)
        for j in range(-6,7):
            for x,z in [(s*2.086,j*.295),(j*.295,s*2.086)]:
                lathe(gold,x,.36,z,[(0,.042),(.67,.031),(.72,.066),(.84,.006)],5)
        box(gold,s*2.086,.96,0,.068,.066,4.22)
        box(gold,0,.96,s*2.086,4.22,.066,.068)
    lower('phousi-spire',1.23,'(0.,0.,0.,4.45,2.1,4.45),(0.,2.,0.,3.2,1.3,3.2),'
          '(0.,3.2,0.,2.2,2.8,2.2),(0.,6.,0.,1.,3.35,1.)',register)


def slope(rng):
    # Same four planes and edges as WorldDefinition.height. The original
    # patch samples still advance the regional RNG in the same order.
    def colour(x,z):
        moss=.34*sin(x*.48+z*.23)+.29*cos(z*.73-x*.14)+.16*sin(x*1.82+z*1.4)
        rim=abs(max(abs(x),abs(z))-14)
        return (86+41*moss+2*rim,116+27*moss+rim,54+9*moss)
    for side in (-1,1):
        for d in range(8):
            for k in range(16):
                for turn in (False,True):
                    shade=rng.choice([.97,1.,1.03])
                    def pt(r,t):
                        x,z=side*r*(t/8-1),side*r
                        if turn: x,z=z,-x
                        return x,(22-r)*.625,z
                    def paint(x,z):
                        return tuple(v*shade for v in colour(x,z))
                    for a in (22-2*d,21-2*d):
                        for j in (k,k+.5):
                            painted_face(paint,pt(a,j),pt(a,j+.5),pt(a-1,j+.5),pt(a-1,j))


def steps():
    rng=Random(718)
    for s in (-1,1):
        for j in range(40):
            y,z=10-j*.25,s*(6.2+j*.4)
            box('9c6445',0,y-.14,z,3.4,.29,.402)
            for k in range(4):
                box(rng.choice(['cdad84','cfa67b','dbba8c']),.85*(k-1.5),y+.012,z,.839,.034,.397)
            if j%5==4:
                box('e9c290',0,y-.093,z+.204*s,3.37,.069,.014)
        for x in (-1.82,1.82):
            for y,w,h,c in [(5.23,.32,1.16,'963a27'),(5.61,.36,.18,'107064'),
                            (5.84,.39,.09,gold)]:
                box(c,x,y,s*14,w,h,hypot(16,10),pitch=s*atan(.625))
            for d in range(0,17,4):
                lathe(gold,x,10.78-d*.625,s*(6+d),[(0,.2),(.14,.24),(.32,.11),(.54,0)],8)
            for i in range(20):
                d=i*.8+.4
                lathe('fada83',x,10.9-d*.625,s*(6+d),[(0,.062),(.101,.087),(.205,.01)],5)
    slab('aa7953',-6,-6,12,12,10)
    for i in range(-6,6):
        for j in range(-6,6):
            c='b55c37' if max(abs(i+.5),abs(j+.5))==4.5 else rng.choice(['d4b27f','cd9d67','deb980'])
            slab(c,i+.016,j+.016,.968,.968,10.008)


def bank(register):
    # Local +Z runs downhill. Embed the lower half of each rock in the slope.
    rng=Random(364)
    for i in range(7):
        x,z=rng.uniform(-1.56,1.56),rng.uniform(-.63,.63)
        r=rng.uniform(.24,.69)
        lathe(rng.choice(['766c57','817c64','948668']),x,-.625*z,z,
              [(-r,r*.7),(.05,r),(.45*r,.81*r),(.56*r,.33*r)],6)
    for i in range(21):
        x,z=rng.uniform(-1.7,1.7),rng.uniform(-.95,.95)
        for j in range(6):
            a=j*2.4+i
            length=rng.uniform(.26,.65)
            leaflet((x,-.625*z-.044,z),a,length,rng.uniform(.18,.54)-.625*length*sin(a),
                    .088,rng.choice(['446623','648834','96a636','375f31']))
    register('phousi-bank')


def build(register,rng):
    champa(register)
    summit(register)
    bank(register)
    slope(rng)
    steps()
    register('phousi')


def plant(place,detail):
    for s in (-1,1):
        for side in (-1,1):
            for r in (9.5,18.8):
                x,z=side*(4.43+.26*s),s*r
                place('champa',X+x,Z+z,.57,x*z,(22-r)*.625,name='Champa')
            for x,z in [(4.55,13.7),(8.42,19.8),(9.42,12.3),(12.3,15.1),
                        (5.71,7.98),(13.58,19.6)]:
                place('phousi-bank',X+side*x,Z+s*z,0,0 if s>0 else pi,(22-z)*.625)
            for x,z in [(9.9,1.1),(13.8,5.2),(17.4,8.4),(19.6,2.4),(20.2,13.6)]:
                place('phousi-bank',X+side*x,Z+s*z,0,side*pi/2,(22-x)*.625)
    detail.rect(X-6,Z-6,X+6,Z+6,'d6a265')
    detail.rect(X-1.7,Z-22,X+1.7,Z+22,'c9a57a')
