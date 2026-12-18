"""Sukhothai. Local plan centred at the crossroads. North is negative Z."""
from math import cos, sin, pi, hypot
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, box, face, gold, wood, dark, lamp, lathe, lower, painted_face
from bagan import loft
from terrain import blades, slab

X, Z = -128, -256
# Main pools, west island, connecting paths and three stepped bank courses.
POOLS = [(-31,-21,-13,-5), (20,-21,31,-6),
         (-28,12,-7.5,24), (7.5,12,28,24)]
ISLAND = (-27,-18,-17,-10)
BRIDGE = (-23.45,-10,-20.55,-5)
WALL = (-34,-24,34,30)
GAP = 2.55


def landmark(register):
    """Lotus-bud finial with four stepped corner shrines and four axial towers."""
    rng = Random(1324)
    for i in range(4):
        width = 9.8-i*.4
        box('803f2c',0,.16+.32*i,0,width,.31,width)
        for j in range(16):
            t = (j-7.5)*width/16
            for s in (-1,1):
                c = rng.choice(['93503a','bc7452','a4583b','a46145','ab583b'])
                box(c,t,.15+.32*i,s*width/2,width/16-.016,.272,.08)
                box(c,s*width/2,.15+.32*i,t,.08,.272,width/16-.016)
    # Successive inset cruciform courses around the tall brick shaft.
    for i,(y,h,w,c) in enumerate([
        (1.28,.3,5.8,'d58f5d'),(1.58,.72,5.1,'994c31'),(2.3,.25,5.6,'d08755'),
        (2.55,.82,4.9,'a25235'),(3.37,.36,5.1,'e4a875'),(3.73,3.4,3.84,'a95d40'),
        (7.13,.45,4.1,'d18a56'),(7.58,.4,3.75,'a05231'),(7.98,.23,3.62,'e7b07c'),
        (8.21,.48,3.15,'bc7852'),(8.69,.16,3.34,'e8a868')]):
        for a,b in [(w,w*.72),(w*.72,w)]:
            box(c,0,y+h*.5,0,a,h,b)
        if i==5:
            for s in [-1,1]:
                for j in range(10):
                    d = 1.94+.04*sin(j)
                    for a,b in [(1.92,.07),(.07,1.92)]:
                        box('92492f',0 if a>b else s*d,y+.32*j,0 if a<b else s*d,a,.045,b)
                for t in (-1,1):
                    box('d5a274',s*1.12,5.46,t*1.92,.27,3.45,.29)
                    box('d5a274',t*1.92,5.46,s*1.12,.29,3.45,.27)
    for sx in [-1,0,1]:
        for sz in [-1,0,1]:
            if sx==sz==0: continue
            x,z=sx*3.36,sz*3.36
            if sx*sz:
                lathe('c89970',x,1.22,z,[(0,1.02),(.34,.9),(.53,1),(.68,.75),
                      (1.14,.61),(1.45,.32),(1.57,.45),(2.01,.23),(3.04,.035)],10)
            else:
                for j in range(6):
                    w=1.63-j*.218
                    box('b6623a' if j%2 else 'ca8961',x,1.5+j*.46,z,w,.49,w)
                lathe('d69663',x,4,z,[(0,.38),(.28,.29),(1.06,.03)],8)
    lathe('c07c51',0,8.83,0,[(0,1.47),(.38,1.34),(.66,1.1),(.87,1.24),
          (1.19,.96),(1.41,1.06),(1.78,.73)],16)
    lathe('dda366',0,10.5,0,[(0,.7),(.45,.96),(1,.9),(1.72,.62),(2.45,.21),(2.9,.08)],20)
    for j in range(12):
        a=j*pi/6
        loft('f5c681' if j%2 else 'bd7740',
             [(cos(a)*d,y,sin(a)*d,w,w) for y,d,w in [
                 (10.52,.51,.13),(11.07,.8,.24),(11.72,.76,.19),(12.68,.36,.015)]],6)
    lathe(gold,0,13.1,0,[(0,.21),(.26,.26),(.52,.1),(1.92,.015)],10)
    lower('lotus-spire',1.28,'(0.,0.,0.,9.7,3.,9.7),(0.,3.,0.,4.5,6.,4.5),(0.,9.,0.,2.5,5.,2.5)',register)


def gateway(register):
    """Earth rampart ends, dressed laterite jambs and a red timber lintel."""
    rng=Random(1279)
    for s in (-1,1):
        for j in range(11):
            for k in range(3):
                x=s*(2.85+.53*k+.07*(j%2))
                box(rng.choice(['944735','ba7251','a36042','c37d50']),x,.196+j*.39,0,.51,.367,2.08)
        for j in range(3):
            box('d29562',s*3.42,4.31+j*.23,0,2.15-j*.31,.23,2.34-j*.24)
        box('7d2d20',s*2.7,4.52,0,.31,1.23,2.62)
        for t in (-1,1):
            lamp(s*2.91,3.17,t*1.51,.81)
            box(dark,s*2.91,3.83,t*1.19,.17,.13,1.03)
        box(gold,s*4.19,6.32,0,.17,1.11,.16,roll=-s*.48)
    for t in (-1,1):
        box('a34c29',0,5.45,t*.81,8.68,.19,1.95,pitch=t*.49)
        for j in range(18):
            box('d48146',j*.49-4.19,5.59,t*.81,.076,.11,1.96,pitch=t*.49)
        box(gold,0,5.06,t*1.67,8.86,.11,.21)
    box('883622',0,4.66,0,8.4,.78,1.64)
    box(gold,0,4.28,0,8.6,.08,1.76)
    box('614129',0,5.99,0,8.9,.2,.22)
    lights=','.join(f'(kind: Paper, position: ({s*2.91},3.17,{t*1.51}), size: 0.81, lumens: 32000.)'
                    for s in (-1,1) for t in (-1,1))
    lower('laterite-gate',1.2,'(0.,4.2,0.,8.8,2.,3.4),(-3.4,0.,0.,1.75,4.3,2.),(3.4,0.,0.,1.75,4.3,2.)',
          register,f'lamps: [{lights}], ')


def pool_mesh(rng, bounds, island=None):
    l,t,r,b=bounds
    def tint(x,z):
        d=min(x-l,r-x,z-t,b-z)
        if island:
            a,u,c,v=island
            d=min(d,hypot(max(a-x,0,x-c),max(u-z,0,z-v)))
        k=min(1,d/2.45)**.59
        shift=round(3*sin(x*2+z)+5*cos(z-x*.7))
        return tuple(round(a+(b-a)*k)+shift for a,b in zip((184,174,106),(47,127,123)))
    # Half units preserve the two owl banks at 7.5 and leave a dry island.
    for i in range(int(l*2),int(r*2)):
        x=i/2
        for z in range(t,b):
            if island and island[0]<=x<island[2] and island[1]<=z<island[3]: continue
            painted_face(tint,(x,.008,z),(x,.008,z+1),(x+.5,.008,z+1),(x+.5,.008,z))
            if rng.random()<.16:
                slab(rng.choice(['8cbda9','6fb1a8','b6d5b8']),x,z+rng.uniform(.13,.87),.38,.035,.02)


def causeway(register):
    for i in range(17):
        box('a7673b' if i%3 else 'c08048',0,.052,(i-8)*.315,3.07,.135,.305)
    for s in (-1,1):
        box(wood,s*1.48,.77,0,.117,.13,5.45)
        for i in range(5):
            z=(i-2)*1.27
            box(dark,s*1.48,.43,z,.155,1.13,.155)
            lathe(gold,s*1.48,1,z,[(0,.163),(.12,.13),(.3,.01)],8)
    register('pond-walk')


def kiln(register):
    """Low vaulted kiln with fired clay ribs, firebox and vent at the rear."""
    for i in range(10):
        z=-2.7+i*.56
        r=1.57-.16*cos(i*.69)
        for j in range(12):
            a=pi*(j+.5)/12
            x,y=r*cos(a),.12+r*sin(a)
            box(['a14e2e','a75e3c','bd6940','96422d'][(i*7+j)%4],x,y,z,.43,.34,.549,roll=a-pi/2)
    for s in (-1,1):
        box('9d5435',s*1.21,.58,2.76,.84,1.3,.37)
        box('e09554',s*1.19,1.2,2.76,1,.154,.42)
    box('6e382b',0,1.48,2.68,2.2,.43,.46)
    box('2b2122',0,.72,2.48,1.7,1.52,.13)
    for i in range(7):
        r=.96-i*.077
        lathe('90402b' if i%2 else 'ba6540',0,1.06+i*.46,-2.05,[(0,r),(.436,r-.05)],10)
    for i in range(8):
        lathe('ffb62d' if i%2 else 'f16722',(i-3.5)*.17,.04,2.72,
              [(0,.21),(.29,.165),(.56+.19*cos(i*4),.012)],6)
    register('potters-kiln','pick_size: Some((3.5,2.,5.8)), lamps: [(kind: Flame, position: (0.,0.51,3.03), size: 0.69, lumens: 69000.)], ')
    for x in [-1.67,1.67]:
        for z in [-.51,.51]:
            box(dark,x,1.1,z,.13,2.29,.13)
    for j in range(3):
        y=.29+.71*j
        box(wood,0,y,0,3.56,.125,1.27)
        for i in range(4):
            x=(i-1.5)*.8
            c=['71b19b','55978e','adceb4','6ea18d'][(j+i)%4]
            lathe(c,x,y+.07,0,[(0,.17),(.08,.17),(.13,.23),(.26,.33),(.36,.36),
                  (.38,.32),(.22,.23),(.17,.1)],14)
            lathe('2e6058',x,y+.38,0,[(0,.355),(.032,.358)],14)
    register('celadon-shelf')


def bowl_icon():
    im=Image.new('RGBA',(48,48))
    d=ImageDraw.Draw(im)
    d.rounded_rectangle((15,34,33,40),3,'#58917b','#201e23',2)
    d.pieslice((3,2,45,38),0,180,'#6bb69f','#261e22',2)
    d.arc((8,9,40,33),15,143,'#397467',3)
    d.ellipse((2,8,45,29),'#bcf1ce','#201e23',2)
    d.ellipse((6,12,41,26),'#8ac6ad','#438374',2)
    d.polygon([(12,17),(19,20),(12,23)],'#23534b')
    d.ellipse((17,16,31,22),'#2b665f')
    d.point((28,18),'#cef7bc')
    d.arc((7,8,41,26),208,295,'#ffffff',2)
    im.save(OUT.parent/'ui'/'celadon-bowl.png')


def banks(rng, block, rect, put):
    """A low laterite bank and two grass-covered berms with four open gates."""
    left,north,right,south=WALL
    for side,vertical in [(left,True),(right,True),(north,False),(south,False)]:
        def point(u,d):
            return (side+d,u) if vertical else (u,side+d)
        start,end=(north,south) if vertical else (left-1,right+1)
        for a,b in [(start,-GAP),(GAP,end)]:
            bounds=(*point(a,-1.14),*point(b,1.14))
            block(*bounds)
            rect(*bounds,'923926')
            for i in range(int(a) if a<0 else 4,int(b) if b>0 else -4):
                x,z=point(i+.5,0)
                h=rng.uniform(1.12,1.43)
                box('975633',x,h*.5,z,1.2 if vertical else 1,h,1 if vertical else 1.2)
                for s in [-1,1]:
                    for j in range(3):
                        w=.79-j*.19
                        u,v=point(i+.5,s*(.61+w*.5))
                        box(['776d37','76883c','77974a'][j],u,.18+j*.35,v,
                            w if vertical else 1,.37,1 if vertical else w)
                    u,v=point(i+.5,s*.47)
                    if i%3==0: blades(rng,u,h-.09,v,.37,['8c9c3c','acc65d','496738'])
                box('98a753',x,h,z,1.21 if vertical else 1,.12,1 if vertical else 1.21)
        put('laterite-gate',*point(0,0),0,pi/2 if vertical else 0)


def reservoirs(rng, block, rect, put):
    l,t,r,b=POOLS[0]
    x,u,y,v=ISLAND
    for row in [(l,t,r,u),(l,u,x,v),(y,u,r,v),(l,v,BRIDGE[0],b),(BRIDGE[2],v,r,b),*POOLS[1:]]:
        block(*row)
    for i,bounds in enumerate(POOLS):
        pool_mesh(rng,bounds,ISLAND if i==0 else None)
        rect(*bounds,'337e87')
        l,t,r,b=bounds
        for z in (t,b):
            for j in range(int(r-l)):
                x=l+j+.5
                if (i==0 and z==b and abs(x+22)<1.7) or (i==3 and z==t and abs(x-17)<2): continue
                box(rng.choice(['b89060','a58057','876b45']),x,.026,z,.978,.17,.35)
                if j%6==2 and z==b and x<r-1.65 and (i!=0 or abs(x+22)>3.2):
                    put('lotus',x,z-2.0,0,j*.73,.014)
        for x in (l,r):
            for z in range(t,b):
                box(rng.choice(['c79666','a58057','987453']),x,.02,z+.5,.34,.17,.976)
            if i<2: put('reed-bank',x,(b+t)/2,0,pi if x==l else 0)
    rect(*ISLAND,'7c903e')
    rect(*BRIDGE,'cd9848')
    put('pond-walk',-22,-7.5)
    put('chedi',-22,-14.7,2.91)
    for x in (-26,-18):
        for z in (-17,-11):
            put('court_lamp',x,z,.32,pi/2)
    for x,z in [(-29,-10),(-15,-13),(22,-10),(28,-19),(-24,15),(-14,20),(24,18)]:
        put('lotus',x,z,0,x*.42,.015)


def paving(rng, rect):
    for l,t,r,b in [(-37,-2,37,2),(-2,-28,2,-2),(-2,2,2,34),
                    (2,-15,17,-5),(-12,-18,-2,-5),(2,6,25,11),(-7,6,-2,26),
                    (2,12,7,26),(-24,-5,-20,-2),(32,-38,48,-34),(36,-34,39,0)]:
        rect(l,t,r,b,'bf9664')
        for x in range(l,r):
            for z in range(t,b):
                if abs(x)>=3 and abs(z)>=3 and rng.random()<.12: continue
                c=rng.choice(['ae784c','c29365','c59769','b88958'])
                slab(c,x,z,.987,.978,-.009 if t==-2 else -.019)
    for x,z in [(-30,-3),(-25,7),(-17,7),(-9,-6),(-7,-19),(4,-19),(12,-17),
                (15,-4),(18,-18),(24,-4),(27,7),(28,26),(32,3),(-28,26),(5,27),
                (-38,6),(41,4),(39,-22),(46,-25),(41,-49),(8,32)]:
        for _ in range(18):
            a,b=x+rng.uniform(-2,2),z+rng.uniform(-1.6,1.6)
            if min(abs(a),abs(b))<2.25: continue
            blades(rng,a,-.05,b,rng.uniform(.3,.69),['729631','90a635','adc955','526d32'])
            if rng.random()<.31:
                lathe('e7b13d',a,.26,b,[(0,.04),(.11,.096),(.16,.05)],6)


def build(objects,districts,place,register,detail,blocked_rect,tup,groups):
    rng=Random(1292)
    def rect(l,t,r,b,c):
        detail.rect(X+l,Z+t,X+r,Z+b,c)
    def block(l,t,r,b):
        blocked_rect(X+l,Z+t,X+r,Z+b)
    def put(kind,x,z,r=0,yaw=0,y=0):
        place(kind,X+x,Z+z,r,yaw,y)
        if kind in ('lotus-spire','chedi','brick-prang'):
            detail.dot(X+x,Z+z,4,'ffd36a')
        elif kind in ('tree','palm','small_palm','banana-clump'):
            detail.dot(X+x,Z+z,2.55,'385736')
        elif r>2:
            rect(x-r,z-r*.66,x+r,z+r*.66,'945a32')

    landmark(register)
    causeway(register)
    gateway(register)
    kiln(register)
    bowl_icon()
    banks(rng,block,rect,put)
    register('sukhothai-banks')
    put('sukhothai-banks',0,0)
    paving(rng,rect)
    register('sukhothai-paving')
    put('sukhothai-paving',0,0)
    reservoirs(rng,block,rect,put)
    register('traphang')
    put('traphang',0,0)
    put('lotus-spire',-7,-11)
    block(-11.95,-15.95,-2.05,-6.05)
    for z in (-14,-6):
        for x in (4,8,12,16):
            put('ruin-column',x,z,.79)
    for x,z in [(7,-18),(14,-18),(-25,8)]:
        put('broken-gallery',x,z)
        block(x-3.2,z-.46,x+3.2,z+.46)
        rect(x-3,z-.46,x+3,z+.46,'923926')
    for x,z,yaw in [(39,12,pi/2),(41,23,pi/2),(-41,12,-pi/2),
                    (-43,23,-pi/2),(-17,38,pi),(53,-31,-pi/2),(54,-43,-pi/2)]:
        put('weaver-veranda',x,z,2.94,yaw)
    for j,(x,z) in enumerate([(-29,5),(-18,6),(-14,9),(9,7),(27,6),(30,10),
                              (-18,27),(15,27),(-8,27),(30,26),(16,-20),(5,-20),
                              (18,-8),(-6,-20),(-31,18),(23,35),(-12,34),(-23,37),
                              (41,6),(39,17),(47,12),(47,21),(-39,7),(-40,18),(-49,23),
                              (51,-23),(45,-17),(40,-14),(49,-48),(38,-51),(34,-31)]):
        put(['tree','small_palm','banana-clump','palm'][j%4],x,z,.66,2.4*j)
    for x,z in [(-4,4),(4,4),(4,-4),(-4,-4),(38,-3),(38,3),(-5,-27),(5,-27),
                (34,-36),(49,-36)]:
        put('court_lamp',x,z,.39,pi/2)
    # Thuriang district. These are ordinary server-side resource and trade
    # interactions, so visibility, recovery, pathfinding and saves are shared.
    for key,name,kind,x,z,r,action,extra in [
        ('thuriang_west','West Clay Bed','clay_bed',36,-41,1.4,'dig_pottery_clay',''),
        ('thuriang_east','East Clay Bed','clay_bed',36,-46,1.4,'dig_pottery_clay',''),
        ('thuriang_kiln','Thuriang Kiln','potters-kiln',43,-42,2.86,'fire_celadon','alternatives: ["fire_jar"], '),
        ('thuriang_trader','Pim the Potter','merchant',46,-34,.55,'trade_celadon',''),
    ]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(X+x,0,Z+z)}, yaw: 0.0, collision_radius: {r}, {extra}interaction: Some("{action}")),')
    groups.append('["thuriang_west", "thuriang_east"],')
    rect(41,-45,45,-39,'945a32')
    put('celadon-shelf',46,-36,1.51)
    put('celadon-shelf',41,-47,1.5)
    for key,name,bounds,entry in [
        ('thuriang','Thuriang Kilns',(32,-51,56,-27),(40,-36)),
        ('sa_si','Lotus Island',(-31,-22,-13,-3),(-22,-4)),
        ('bud_court','Lotus Spire Court',(-12,-21,19,-3),(9,-10)),
    ]:
        l,t,r,b=bounds
        x,z=entry
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(X+l,Z+t,X+r,Z+b)}, entry: {tup(X+x,Z+z)}),')
