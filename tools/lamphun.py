"""Hariphunchai. Coordinates relative to the festival court, east is +X."""
from math import pi, sin, cos
from random import Random
from geometry import box, face, lathe, gold, dark, lamp, foliage, lower
from terrain import slab
from river_town import channels

X,Z = -256,-384
# Hold the west bank fixed beside the two silver barb jetties. The old moat
# rejoins the Kuang above and below the festival grounds.
OUTER = [(-45,-5),(-41,-14),(-31,-23),(-14,-29),(-6,-31),(-4,-34),(4,-34),
         (10,-29),(17,-24),(21,-24),(25,-21),(25,-32),(28,-46),(25,-55),(28,-61),
         (31,-61),(35,-55),(37,-46),(33,-32),(35,-12),(33,-5),(33,5),
         (38,19),(36,34),(31,47),(32,58),(30,63),(26,63),(23,56),(23,45),
         (13,50),(5,53),(-5,53),(-19,47),(-31,35),(-40,20),(-45,5)]
INNER = [(-37,-5),(-33,-12),(-24,-20),(-13,-25),(-4,-26),(4,-26),
         (13,-23),(17,-19),(21,-19),(23,-17),(25,-5),(25,5),(30,19),(28,32),(19,40),
         (5,45),(-5,45),(-15,41),(-26,30),(-34,16),(-37,5)]
EDGES = [(a,b) for ring in (OUTER,INNER) for a,b in zip(ring,ring[1:]+ring[:1])]


def chart(draw,xy,wide=False):
    for ring,color in [(OUTER,'#337e87'),(INNER,'#ddc48d' if wide else '#758c44')]:
        pts=[xy(X+x,Z+z) for x,z in ring]
        draw.polygon(pts,color,'#476259')
        draw.line(pts+[pts[0]],'#b7c892',2)


def covered_market(register):
    # The deck and carved railings use the standard 8-unit crossing.
    # Keep the roof independently removable when the camera enters the hall.
    for s in (-1,1):
        for x in (-3.9,-1.3,1.3,3.9):
            z=s*2.54
            box('773623',x,1.96,z,.23,3.94,.23)
            for y in (.38,1.23,3.24,3.62):
                box(gold,x,y,z,.29,.09,.29)
            box(dark,x,3.77,0,.17,.2,5.9)
            box('ad5733',x,3.25,s*2.02,.13,1.48,.13,pitch=-s*.8)
        # Three shaded bays of folded cotton. Counter tops sit outside the lane.
        for j,x in enumerate((-2.6,0,2.6)):
            box('733a25',x,.72,s*2.52,2.34,.85,.71)
            box('c38750',x,1.19,s*2.52,2.4,.12,.83)
            for i in range(4):
                c=['199791','bd4332','eaa83f','454a8b'][(i+j+int(s))%4]
                u=x+(i-1.5)*.54
                box(c,u,1.37,s*2.52,.51,.24,.72)
                for d in (-.12,.12):
                    box('f6dd9b',u+d,1.494,s*2.52,.042,.013,.73)
            lamp(x,3.05,s*2.19,.76)
        # Two courses of clay tile with a shadow gap and flared ridge ends.
        for y,z,width,angle,span in [(4.15,2.1,2.77,.38,9.74),(5.06,.91,2.34,.61,9.13)]:
            box(dark,0,y-.13,s*z,span,.19,width,pitch=s*angle)
            box('9e4124',0,y,s*z,span,.15,width,pitch=s*angle)
            for j in range(32):
                box('d37039',(j-15.5)*span/32,y+.09,s*z,.065,.062,width,pitch=s*angle)
            for sign in (-1,1):
                box(gold,sign*span/2,y+.09,s*z,.12,.2,width+.1,pitch=s*angle)
        box(gold,s*4.77,6.04,0,.17,1.28,.18,roll=-s*.63)
        face('983624',(s*4.48,3.78,-2.65*s),(s*4.48,5.76,0),(s*4.48,3.78,2.65*s))
        box(gold,s*4.51,3.86,0,.14,.13,5.51)
        for j in range(-4,5):
            box('d08639',s*4.52,4.07,j*.46,.11,.33,.14)
        for size,c in [(.92,gold),(.64,'167f77'),(.31,'ffcf62')]:
            box(c,s*(4.68-size*.12),4.67,0,.124,size,size,pitch=pi/4)
    box('e5a33b',0,5.82,0,9.37,.17,.2)
    lights=','.join(f'(kind: Paper, position: (0.,3.,{s*2.1}), size: 0.75, lumens: 34000.)'
                    for s in (-1,1))
    lower('cotton-bridge',1.58,'(0.,3.5,0.,9.6,2.4,6.6)',register,f'lamps: [{lights}], ')


def relic_tower(register):
    # Gilded bell rising from stepped lacquer and white stucco terraces.
    for i in range(6):
        w=8.35-i*.44
        box(['dfc897','ae542d','ffde89'][i%3],0,.153+i*.32,0,w,.32,w)
    for i in range(3):
        r=3.18-i*.29
        lathe('d88b21',0,1.92+i*.49,0,[(0,r),(.24,r),(.39,r-.23),(.5,r-.23)],20)
        lathe('ffdc69',0,2.08+i*.49,0,[(0,r+.06),(.09,r+.06)],20)
    lathe('f3b12e',0,3.38,0,[(0,2.41),(.36,2.44),(.75,2.07),(1.6,1.78),
          (2.25,1.67),(2.58,1.49),(2.88,1.26),(3.2,.8)],24)
    for i in range(24):
        a=i*pi/12
        lathe('ffdf72',2.14*cos(a),4.01,2.14*sin(a),[(0,.12),(.32,.032)],5)
    for i in range(12):
        r=1.07-.072*i
        lathe('f8c339',0,6.5+i*.33,0,[(0,r),(.11,r+.06),(.25,r-.11),(.35,r-.1)],16)
    lathe(gold,0,10.4,0,[(0,.26),(.6,.09),(2.54,.036)],12)
    for i in range(4):
        r=.73-i*.128
        lathe('ffde69',0,11+i*.38,0,[(0,r),(.094,r),(.28,r*.45)],12)
    for s in (-1,1):
        for t in (-1,1):
            x,z=s*3.55,t*3.55
            box('f1d699',x,1.15,z,.59,1.69,.59)
            lathe(gold,x,1.9,z,[(0,.44),(.36,.24),(.42,.32),(1.48,.01)],8)
    lower('kuang-gold',1.29,'(0.,0.,0.,8.3,2.,8.3),(0.,2.,0.,4.5,4.5,4.5),(0.,6.5,0.,1.7,4.,1.7)',register)


def orchard(register):
    rng=Random(8123)
    lathe('764425',0,0,0,[(0,.5),(.44,.31),(1.95,.21),(3.3,.1)],8)
    for i in range(6):
        a=i*pi/3
        x,z=1.23*cos(a),1.23*sin(a)
        y=3.44+rng.random()*.57
        for j in range(4):
            t=j*.25
            lathe('814d31',x*t,1.55+t*1.69,z*t,[(0,.22),(.57,.18)],6)
        foliage(rng,x,y,z,1.51,['557b2e','486924','64882e'][i%3])
        for k in range(3):
            u,v=x*1.63+.42*cos(a+k*2),z*1.63+.42*sin(a+k*2)
            for j in range(5):
                lathe(['ba7d37','edb558','ce9146'][j%3],u+.14*sin(j*2),y-.92+.068*j,
                      v+.14*cos(j*2),[(0,.05),(.09,.12),(.18,.06)],6)
    foliage(rng,0,4.63,0,1.69,'759632')
    lower('longan',1.6,'(0.,1.6,0.,4.5,4.,4.5)',register)


def build(objects,districts,place,register,detail,blocked_rect,tup):
    def put(k,x,z,r=0,yaw=0):
        place(k,X+x,Z+z,r,yaw)
        if k in ('longan','banana-clump','tree'):
            detail.dot(X+x,Z+z,2.55,'45682d')
        elif k in ('kuang-gold','temple','bell_pavilion'):
            detail.dot(X+x,Z+z,4,'ffca4b')
        elif r>2:
            detail.rect(X+x-r,Z+z-2,X+x+r,Z+z+2,'9e5934')

    covered_market(register)
    relic_tower(register)
    orchard(register)
    rng=Random(184)
    chart(detail.draw,detail.xy)
    channels(EDGES,X,Z,blocked_rect,rng,footbridges=[(19,1.39,-24,-19)])
    register('kuang-river')
    put('kuang-river',0,0)
    for x,z in [(29,0),(-41,0),(0,-30),(0,49)]:
        put('crossing-8',x,z,0,pi/2 if x else 0)
        w,h=(4,2) if x else (2,4)
        detail.rect(X+x-w,Z+z-h,X+x+w,Z+z+h,'cc9352')
    put('pond-walk',19,-21.5)
    detail.rect(X+17.6,Z-24,X+20.4,Z-19,'cc9352')
    put('cotton-bridge',29,0)
    for side in (-1,1):
        z=Z+side*2.52
        blocked_rect(X+25,z-.4,X+33,z+.4)
    objects.append(f'(id: "kuang_weaver", name: "Dao the Weaver", prefab: "merchant", '
                   f'position: {tup(X+26.4,0,Z-1.48)}, yaw: 0., collision_radius: 0.48, '
                   'interaction: Some("trade_kuang"), examine: Some("Dao buys silver thread from the carvers west of the temple.")),')
    for x,z in [(-39,13),(-36,19),(-30,31),(-16,45),(12,46),(22,41),
                (31,19),(33,13),(27,-15),(32,-20),(30,-43),(34,-50),
                (-18,-25),(-26,-21),(-33,-17),(-40,-10)]:
        put('reed-bank',x,z,0,rng.random()*pi)
    for x,z in [(-41,10),(-28,32),(-21,40),(13,47),(32,27),(30,-12),(29,-38)]:
        place('lotus',X+x,Z+z,0,x,.018)
    for x,z in [(28,-61),(28,62)]:
        put('talus',x,z,2.1)
    put('fruit_canoe',28,9,0,.18)
    put('flower_canoe',27,-8,0,-.18)

    # Union the paved areas before tessellation to avoid coplanar junctions.
    paving=set()
    for l,t,r,b in [(-36,-2,25,2),(-2,-26,2,45),(-10,-14,21,0),(-10,2,10,15),
                    (-24,14,23,17),(17,-19,21,14),(-11,-18,-4,-14),
                    (2,28,18,31),(-15,28,-2,31),(33,-2,51,2),(39,-15,42,17)]:
        detail.rect(X+l,Z+t,X+r,Z+b,'c09764')
        paving.update((x,z) for x in range(l,r) for z in range(t,b))
    for x,z in sorted(paving):
        if min(abs(x),abs(z))>=2 and rng.random()<.055:
            slab('a68052',x,z,.984,.985,-.009)
            continue
        c=rng.choice(['b16c43','ce9260','bb7b50','b9764b'])
        slab(c,x,z,.984,.985,-.008)
    register('kuang-paving')
    put('kuang-paving',0,0)
    put('kuang-gold',9,-9)
    blocked_rect(X+4.8,Z-13.2,X+13.2,Z-4.8)
    put('temple',-8,-10,5.36)
    put('bell_pavilion',18,-10,2.69)
    for s in (-1,1):
        for x,z in [(4,-4),(10,5),(4,22),(4,27),(4,41)]:
            put('court_lamp',s*x,z,.4,-s*pi/2)
    for x in [22,36]:
        for z in [-3.6,3.6]:
            put('court_lamp',x,z,.38,pi if z>0 else 0)
    for x,z,yaw in [(-23,10,0),(-18,21,pi),(-8,21,pi),(9,21,pi),(19,21,pi),
                    (-9,36,pi),(9,36,pi),(-23,-14,0),(47,-8,-pi/2),(47,8,-pi/2)]:
        put('weaver-veranda',x,z,3,yaw)
    for x,z in [(16,7),(23,11),(23,17),(18,26),(22,30),(-26,18),(-21,27),
                (-15,34),(15,35),(-8,41),(37,-9),(37,-16),(44,17),(51,14)]:
        put('longan',x,z,.68,rng.random()*6)
    for x,z in [(-28,14),(-30,-10),(-15,-15),(-14,10),(-13,24),(6,-19),
                (13,-18),(16,12),(24,25),(35,6),(46,-16),(53,-9),(52,6)]:
        put('banana-clump',x,z,.59,rng.random()*6)
    for key,name,area,spawn in [
        ('kuang','Cotton Bridge',(21,-6,38,6),(29,0)),
        ('hariphunchai','Golden Court',(5,-17,21,11),(12,9)),
    ]:
        l,t,r,b=area
        x,z=spawn
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(X+l,Z+t,X+r,Z+b)}, entry: {tup(X+x,Z+z)}),')
