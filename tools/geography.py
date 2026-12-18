"""Authored river basins, mountains, dry zone and Gulf littoral.
Coordinates in world units, +X east, +Z south. Keep this layer independent
of the legacy town RNG and of the ids of existing quest objects.
"""
from math import pi, sin, cos, hypot, atan2
from random import Random
import re
import sea_arch
import suthep
import islets
from chart_relief import project
from geometry import foliage, box, lathe, face, painted_face, verts, gold, wood, dark
from bagan import loft
from forest import limb, leaflet
from crossings import HALF_LANE, naga
from hinterland import GROVES
from quarries import SITES

# z, left bank, right bank. The Nam Khan joins the Mekong beyond the last roofs.
MEKONG=[(-620,82,85),(-614,75,93),(-590,86,107),(-568,121,141),(-562,119,138),
        (-552,98,115),(-541,88,106),(-526,84,101),(-516,85,101),
        (-508,85,101),(-492,86,103),(-480,85,101),(-464,85,101),
        (-450,90,106),(-427,112,129),(-408,114,132),(-401,121,125)]
KHAN=[(-568,130,141),(-564,137,146),(-561,143,150),(-552,155,163),(-530,161,169),
      (-516,158,166),(-508,158,166),(-490,159,168),(-470,175,184),
      (-449,179,188),(-424,165,174),(-418,163,166)]
PING=[(-604,-186,-183),(-600,-191,-182),(-580,-206,-196),(-553,-210,-200),(-537,-205,-195),
      (-518,-206,-198),(-506,-206,-198),(-474,-202,-192),(-447,-209,-199),
      (-421,-203,-193),(-405,-197,-188),(-399,-194,-191)]
IRRAWADDY=[(-738,-526,-522),(-731,-538,-519),(-706,-545,-525),(-692,-555,-534),(-675,-565,-545),
           (-654,-564,-546),(-644,-560,-548),(-636,-560,-548),
           (-622,-564,-548),(-606,-566,-548),(-580,-557,-536),(-558,-552,-532),(-551,-549,-546)]
RIVERS=[('mekong',MEKONG,-512,16),('khan',KHAN,-512,8),
        ('ping',PING,-512,8),('irrawaddy',IRRAWADDY,-640,12)]
# Pad the beach east of the existing piers, which start at z=472.
GULF=[(192,320,320),(229,205,320),(254,105,320),(275,22,320),(286,-52,320),(295,-88,320),
      (310,-107,320),(323,-110,320),(331,-102,320),(337,-94,320),
      (343,-96,320),(353,-109,320),(368,-111,320),(386,-101,320),
      (403,-105,320),(416,-113,320),(434,-109,320),(455,-91,320),
      (472,-85,320),(552,-85,320),(576,-69,320)]

def banks(path,z):
    for (a,l,r),(b,u,v) in zip(path,path[1:]):
        if a<=z<=b:
            k=(z-a)/(b-a)
            return l+(u-l)*k,r+(v-r)*k
    return None

def strand(z):
    return banks(GULF,z)[0]

# Gulf coast with the low-tide sandbar replacing the inner beach at Shell Bay.
# The three knots around the neck leave a continuous dry walk to the stack.
TIDELINE = [p[:2] for p in GULF if p[0]<=323] + [
    (329,-106), (333,-99), (336,-85), (337,-76), (339,-68),
    (342,-65), (345,-68), (347,-79), (348,-90), (351,-101),
] + [p[:2] for p in GULF if p[0]>=353]

def coast(z):
    if z<=295 or z>=472:
        return strand(z)
    # Monotone cubic interpolation keeps the bends inside the authored limits.
    def tangent(i):
        a,b=TIDELINE[i-1]
        c,d=TIDELINE[i]
        e,f=TIDELINE[i+1]
        p,q=(d-b)/(c-a),(f-d)/(e-c)
        return 2*p*q/(p+q) if p*q>0 else 0
    for i,((a,x),(b,u)) in enumerate(zip(TIDELINE,TIDELINE[1:])):
        if a<=z<=b:
            t=(z-a)/(b-a)
            return (x+(u-x)*t*t*(3-2*t)
                    +(b-a)*t*(1-t)*((1-t)*tangent(i)-t*tangent(i+1)))

def beach_row(z):
    """Shared vertices from the grass fringe out to the deep Gulf."""
    edge=coast(z)
    # Compensate for steep stretches where a unit of x spans very little beach.
    slope=(coast(min(576,z+1))-coast(max(192,z-1)))/2
    stretch=min(6,hypot(1,slope))
    width=3 if z>=472 else 7+1.7*sin(z*.27)
    back=min(strand(z)-width,edge-width)
    wet=min((edge-back)*.5,stretch*(1+.23*sin(z*1.75)))
    wash=stretch*(.17+.075*sin(2.18*z))
    shoal=1.3+.48*sin(.72*z)+.19*sin(z*1.81)
    rails=[
        (back-2,'939c55'), (back,'c6b774'), ((back+edge-wet)*.5,'edd197'),
        (edge-wet,'ffe7b8'), (edge-wet*.66,'d5b382'), (edge,'c1a880'),
        (edge,'fffde1'), (edge+wash,'cbf4da'), (edge+wash*2,'94d9c6'),
        (edge+shoal*stretch,'71cec2'), (edge+6+stretch,'44b7b6'),
        (edge+14+2*sin(z*.41),'278fa4'), (edge+24,'267d94')]
    row=[]
    for i,(x,c) in enumerate(rails):
        y=-.038 if i<6 else .01
        variation=0 if i==len(rails)-1 else 5*sin(2*x+.52*z)+4*sin(x*.59-z*.87)
        row.append(((x,y,z),tuple(min(255,n+variation) for n in bytes.fromhex(c))))
    return row

def surf(z):
    start,end=beach_row(z),beach_row(z+1)
    # From the piers southward the fisheries pass supplies its own water.
    for i in range(5 if 472<=z<552 else len(start)-1):
        if i==5: continue  # sand and sea meet at the same x
        quad=[start[i],end[i],end[i+1],start[i+1]]
        colors={(x,t):c for (x,_,t),c in quad}
        painted_face(lambda x,t:colors[x,t],*(p for p,_ in quad))

def strandline():
    """Fans of ribbed shells, flecks of coral and creeping beach morning glory."""
    rng=Random(34591)
    for z in range(320,367):
        for side in range(2):
            t=z+rng.random()
            edge=coast(z)+(coast(z+1)-coast(z))*(t-z)
            x=edge-rng.uniform(.65,2.8)*min(4,hypot(1,coast(z+1)-coast(z)))
            if side:
                x=strand(t)-rng.uniform(3.6,6.5)
                if z%3: continue
                for j in range(15):
                    a=j*2.4
                    u,v=x+j*.095*cos(a),t+j*.08*sin(a)
                    h=rng.uniform(.11,.31)
                    for k in range(5):
                        b=k*1.256+a
                        tip=(u+h*cos(b),h*.52,v+h*sin(b))
                        mid=(u+h*.55*cos(b),h*.75,v+h*.55*sin(b))
                        for sign in [-1,1]:
                            p=(mid[0]+sign*.09*sin(b),h*.45,mid[2]-sign*.09*cos(b))
                            face('6a993c' if sign==1 else '447538',(u,-.03,v),p,mid)
                            face('99b84c',mid,p,tip)
                    if j%5==0:
                        lathe('c76aaa',u,h*.56,v,[(0,.03),(.095,.12),(.06,0)],7)
                continue
            for j in range(6):
                u,v=x+rng.uniform(-.45,.45),t+rng.uniform(-.18,.18)
                if j>1:
                    lathe(rng.choice(['fff4cb','aa795d','f0baa4']),u,-.04,v,[(0,.055),(.038,.022),(.04,0)],5)
                    continue
                angle=rng.random()*2*pi
                size=rng.uniform(.14,.32)
                for k in range(10):
                    def rim(i):
                        a=angle+i*.22
                        return u+size*cos(a),.025*(i%2),v+size*sin(a)
                    face(('fff6dd' if k%2 else 'e49075'),(u,.047,v),rim(k+1),rim(k))

def strip(c,x,z,u,t,y):
    face(c,(x,y,z),(x,y,t),(u,y,t),(u,y,z))

def wedge(c,l,r,a,b,z,t,y):
    face(c,(l,y,z),(a,y,t),(b,y,t),(r,y,z))

def emit(name,x,z,register,place):
    for i,p in enumerate(verts):
        verts[i]=(p[0]-x,p[1],p[2]-z,*p[3:])
    register(name)
    place(name,x,z)

def confluence_bank(key,z,x,u):
    """A low shingle bar and clumps of river grass on the outer bank."""
    if not (key=='mekong' and -583<=z<-568 or key=='khan' and -568<=z<-542):
        return
    rng=Random(2061+z)
    def point(t,offset,y):
        return (x+(u-x)*t+offset,y,z+t)
    def margin(t):
        return .62+.29*sin((z+t)*.83)+.18*cos((z+t)*2.12)
    for t in (0,.5):
        def edge(k):
            return point(k,-margin(k),.028)
        face('c1ac7d',edge(t),edge(t+.5),point(t+.5,.04,.036),point(t,.04,.036))
    for i in range(8):
        t=rng.random()
        a,_,b=point(t,rng.uniform(-margin(t),.3),0)
        r=rng.uniform(.06,.21)
        loft(rng.choice(['978879','70695b','bda992','cbb38c']),
             [(a,.012,b,r,r*.67),(a,.06+r*.28,b,r*.75,r*.49),
              (a+.02,.065+r*.44,b,.001,.001)],6)
    if sin(z*1.12)>.49:
        return
    for j in range(3):
        a,_,b=point(rng.random(),rng.uniform(.08,.57),0)
        for i in range(7):
            leaflet((a,.024,b),i*.898,rng.uniform(.18,.52),rng.uniform(.32,.88),
                    .056,rng.choice(['93ac45','688337','b9bb57','476d39']))
    if z%4==0:
        for i in range(5):
            a,_,b=point(rng.random(),rng.uniform(.84,1.57),0)
            foliage(rng,a,.31,b,rng.uniform(.47,.93),['4b7536','698e38','92ac44'][i%3],6)


def khan_fork():
    # Both banks are linear between consecutive integer rows.
    for z in range(KHAN[0][0],KHAN[-1][0]):
        gap=banks(MEKONG,z)[1]-banks(KHAN,z)[0]
        ahead=banks(MEKONG,z+1)[1]-banks(KHAN,z+1)[0]
        if gap>=0 and ahead<0:
            return z+gap/(gap-ahead)
    raise ValueError('Khan and Mekong banks must meet')


def chart_water(detail,path,coastal=False,western_start=None):
    points=[detail.xy(l,z) for z,l,r in path]+[detail.xy(r,z) for z,l,r in reversed(path)]
    detail.draw.polygon(points,fill='#347f8d',outline='#406457' if western_start is None else None)
    west=path
    if western_start is not None:
        west=[(western_start,*banks(path,western_start))]+[p for p in path if p[0]>western_start]
    for i,col in [(12,'#74b4a9'),(8,'#a2c7ac'),(4,'#ecdb9d')]:
        for side in [1] if coastal else [1,2]:
            detail.draw.line([detail.xy(row[side],row[0]) for row in (west if side==1 else path)],col,i if coastal else max(1,i//4))

def water(detail,place,register,blocked_rect):
    rng=Random(812)
    for key,path,bridge,width in RIVERS:
        # The Khan's west bank emerges from the Mekong between -564 and -563.
        chart_water(detail,path,western_start=khan_fork() if key=='khan' else None)
        # Separate reaches at chunk boundaries so both banks stream together.
        first=path[0][0]
        for z in range(first,path[-1][0]):
            l,r=banks(path,z); a,b=banks(path,z+1)
            low,high=bridge-HALF_LANE,bridge+HALF_LANE
            for i,j in [(z,min(z+1,low)),(max(z,high),z+1)]:
                if j>i:
                    blocked_rect((l+a)/2,i,(r+b)/2,j)
            palette=['9d976a','728d71','467c79','3f7979','437d7d','478380','72987a','989663']
            if key=='khan': palette=['ab9f70','85ae87','5c9f8f','549994','589e94','62a08d','8ab48a','b2ab79']
            if key=='mekong' and -573<=z<-562:
                palette[5:]=['437d7d','467e7b','498481']
            if key=='khan' and z<-561:
                palette=['477f7c','49817d','4c8681','4e8882','4e8983','508a85','699784','948d61']
            for i,c in enumerate(palette):
                def pt(x,u,k,d):
                    return (x+(u-x)*k/8,.009+(key=='khan')*.009+.004*sin(2*d+k),d)
                face(c,pt(l,r,i,z),pt(a,b,i,z+1),pt(a,b,i+1,z+1),pt(l,r,i+1,z))
            for j in range(3):
                x=rng.uniform(l+1,r-1)
                strip(rng.choice(['77a69c','689992','8fb7a3']),x,z+.4,x+.26+rng.random(),z+.46,.024)
            confluence_bank(key,z,r,b)
            if abs(z-bridge)>5 and z%9==0 and (key!='khan' or z>-562):
                place('reed-bank',l,z,0,pi)
                if z%2 and not (key=='mekong' and -575<z<-561): place('reed-bank',r,z)
            if (z+1)%128==64 or z+1==path[-1][0]:
                mid=(first+z+1)/2
                emit(f'reach-{key}-{abs(z)}',round(sum(banks(path,mid))/2),mid,register,place)
                first=z+1
        # River reaches disappear between boulders at the edge of each basin.
        for z,l,r in (path[0],path[-1]):
            if key=="khan" and z==-568: continue
            place('talus',(l+r)/2,z,1.95,rng.uniform(-.3,.3))
            for sign in [-1,1]:
                place('coral-skerry',(l+r)/2+sign*6,z,4,rng.random()*6)
        x=sum(banks(path,bridge))/2
        place('crossing-'+str(width),x,bridge,0,pi/2)
        detail.rect(x-width/2,bridge-2,x+width/2,bridge+2,'cd9848')
    # Broad offshore water in 128-unit sections, with finer geometry at the beach.
    chart_water(detail,[(z,coast(z),320) for z in range(192,577)],True)
    # Use the same curved beach, wet sand and shoal boundaries as the mesh.
    for z in range(192,576):
        a,b = beach_row(z),beach_row(z+1)
        for l,r,color in [(1,3,'#e9cb88'),(3,5,'#f9dfa4'),(5,9,'#9ed8be'),
                          (9,10,'#64b9af'),(10,11,'#429b9f')]:
            detail.draw.polygon([detail.xy(row[i][0][0],row[i][0][2])
                                 for row,i in [(a,l),(b,l),(b,r),(a,r)]],color)
    for start,end in [(192,320),(320,448),(448,576)]:
        for z in range(start,end):
            l,a=coast(z),coast(z+1)
            cuts=max(1,round(abs(l-a)*(4 if 320<=z<353 else 1)))
            for n in range(cuts):
                blocked_rect(l+(a-l)*(n+.5)/cuts,z+n/cuts,320,z+(n+1)/cuts)
            surf(z)
            if z==341:
                strandline()
            if not 472<=z<552:
                # A tapered reflection follows this segment of the waterline.
                # Keep both tips inside its row even around the narrowest bends.
                length=hypot(a-l,1)
                for _ in range(5):
                    f=rng.uniform(.24,.76)
                    x=l+f*(a-l)+rng.uniform(.45,22)
                    t=z+f
                    span=rng.uniform(.06,.23)/length
                    w=rng.uniform(.014,.046)
                    dx=(a-l)*span
                    face(rng.choice(['9edfd0','79d1c4','75c7c5']),
                         (x-w,.022,t),(x+dx,.022,t+span),
                         (x+w,.022,t),(x-dx,.022,t-span))
            if z+1==end or (start==192 and (z+1)%16==0):
                emit('gulf-sands-'+str(z),round(coast(z-7)),z-7 if start==192 else (start+end)/2,register,place)
        for X in [-128,0,128,256]:
            for z in range(start,end):
                l,a=coast(z)+24,coast(z+1)+24
                if min(l,a)>=X+64: continue
                wedge('267d94',max(X-64,min(l,X+64)),X+64,max(X-64,min(a,X+64)),X+64,z,z+1,.008)
                for i in range(3):
                    x=rng.uniform(X-64,X+64)
                    if x>max(l,a): strip('4c99a7',x,z+.4,x+1,z+.48,.016)
            if verts: emit(f'gulf-{X}-{start}',X,(start+end)/2,register,place)

def models(register):
    sea_arch.build(register)
    rng=Random(4803)
    islets.build(register,rng)
    # Masonry terraces, blind arches, corner stupas, a brick bell and gilded hti.
    for tier in range(5):
        w=10.8-tier*1.22
        y=tier*1.35
        for dy,d,c in [(0,0,'743927'),(.21,-.22,'c06339'),(.42,-.32,'a84d2c'),(1.06,-.12,'e18447'),(1.2,.08,'8e4127')]:
            box(c,0,y+dy,0,w+d,.68 if dy==.42 else .25,w+d)
        for s in [-1,1]:
            for t in [-1,1]:
                lathe('c77741',s*(w*.5-.41),y+1.25,t*(w*.5-.41),[(0,.39),(.3,.34),(.49,.28),(1.26,.02)],8)
    for s in [-1,1]:
        for i in range(-2,3):
            for j in range(2):
                def block(c,d,w,y,h,offset):
                    x,z=i*1.79,s*(5.26+offset)
                    if j: box(c,z,y,x,d,h,w)
                    else: box(c,x,y,z,w,h,d)
                block('d37846',.85,1.55,1.29,2.63,0)
                for k in range(5):
                    block('663128',.13,1.22-.22*k,2.6+.18*k,.19,.38)
                    block('f0a15e',.22,1.52-.22*k,2.72+.18*k,.1,.38)
                block('462224',.13,.97,1.28,2.48,.42)
                block('281b24',.15,.65,1.,1.98,.44)
    lathe('b85b36',0,6.7,0,[(0,2.74),(.55,2.31),(.72,2.46),(1.,2.2),(2.18,1.91),(3.15,1.16),(3.32,.84)],16)
    for i in range(9):
        w=1.32-.129*i
        lathe('f4b658' if i%2==0 else 'a95e30',0,10+i*.45,0,[(0,w),(.14,w+.05),(.46,w-.13)],12)
    lathe(gold,0,14,0,[(0,.23),(.85,.1),(1,.39),(1.12,.05),(1.92,.01)],12)
    register('sun-terraces','sight_boxes: [(0.,0.,0.,11.,4.,11.),(0.,4.,0.,7.,5.,7.),(0.,9.,0.,3.,6.,3.)], ')
    # Steep shingle roof with a swept finial, woven panels and a shaded gallery.
    for x in [-2.4,-.8,.8,2.4]:
        for z in [-1.8,.65,2.1]:
            box(dark,x,1.99,z,.2,4.25,.2)
            box('d19655',x,1.09,z,.26,.13,.26)
    for j in range(17):
        box(rng.choice(['ac7141','c48651','945434']),0,1.,-2+j*.258,5.3,.17,.246)
    for j in range(30):
        x=-2.33+j*.16
        for z in [-1.8,.65]:
            if z>0 and (abs(x)<.56 or (1.17<abs(x)<1.99)): continue
            box(rng.choice(['b76a39','b27341','9c512d']),x,2.42,z,.157,2.7,.1)
    for s in [-1,1]:
        for j in range(15):
            box('915433',s*2.38,2.4,-1.72+j*.16,.12,2.7,.154)
        box(wood,s*1.5,1.78,.74,1.9,.14,.14)
        box(wood,s*1.51,1.79,2.1,1.84,.12,.12)
        for j in range(8): box('a56739',s*(.69+j*.235),1.43,2.1,.07,.72,.07)
        for j in range(7):
            box(rng.choice(['613529','874431','773724']),0,5.65-j*.307,s*(j*.46+.22),6.31,.14,.66,pitch=s*.591)
        box('cf8647',0,3.76,s*3.16,6.45,.19,.22)
        for t in [-1,1]:
            box('cf8544',s*3.13,4.87,t*1.53,.17,.23,4.2,pitch=t*.591)
            box(gold,s*3.12,6.04,t*.16,.13,.1,1.12,pitch=t*.93)
    for j in range(5): box('9d5c32',0,.96-j*.21,2.38+j*.31,1.28,.17,.34)
    register('weaver-veranda','sight_boxes: [(0.,0.,0.,5.6,4.,4.4),(0.,4.,0.,6.3,2.,4.)], ')
    # Thorny acacia silhouettes dotted across the Bagan dry zone.
    for k in range(8):
        x=1.8*cos(k*2.4);z=1.8*sin(k*2.4)
        loft('603e2e',[(0,0,0,.21,.21),(.1,1.7,.1,.18,.18),(x,3,z,.065,.065)],6)
        for j in range(3):
            oval=rng.uniform(1.14,1.71)
            loft(['778142','919440','a6a348'][j],[(x,2.81+j*.2,z,.3,.3),(x,3.12+j*.2,z,oval,oval*.87),(x,3.43+j*.2,z,.01,.01)],8)
    register('dry-thorn')
    for i in range(9):
        x,z=rng.uniform(-2,2),rng.uniform(-1,1)
        r=rng.uniform(.6,1.7)
        loft(rng.choice(['827666','928271','695f5b','ad9982']),[(x,-.24,z,r,r),(x+.15,r*.82,z,.83*r,.72*r),(x-.1,r*1.3,z,.55*r,.4*r),(x,r*1.39,z,.02,.02)],6)
    register('talus')
    # Coarse golden grass in patches with open bare ground between.
    for j in range(220):
        x,z=rng.uniform(-6,6),rng.uniform(-4,4)
        for i in range(4):
            h=rng.uniform(.18,.75)
            p=[(x-.055,-.07,z),(x+.055,-.07,z+.074),(x+rng.uniform(-.38,.38),h,z+.18)]
            c=rng.choice(['b08e41','bf994b','d5b267','d4aa57'])
            face(c,*p);face(c,*reversed(p))
    register('steppe')
    # Blank pasture replaces tufted ground in wet chunks.
    import terrain
    terrain.pasture('668542')
    register('bank-grass')

def naga_stair():
    # The existing hundred-step flight rises 30 units over a run of 26.
    # Keep the walking lane clear between the tiled parapets.
    for s in (-1,1):
        z=s*1.91
        for i in range(50):
            def at(j,y=0,w=0):
                return (32-.52*j,.6*j+.76+.106*sin(.52*j)+y,z+w)
            limb(at(i),at(i+1),.247,.247,'277054' if i%2 else '23816a',8)
            limb(at(i,.375),at(i+1,.375),.076,.076,'edbb48',5)
            for side in (-1,1):
                t=.252*side
                face('ffcd59' if i%3 else 'e97a36',at(i+.1,0,t),at(i+.5,.216,t),
                     at(i+.9,0,t),at(i+.5,-.216,t))
                face('ffcd59' if i%3 else 'e97a36',at(i+.1,0,t),at(i+.5,-.216,t),
                     at(i+.9,0,t),at(i+.5,.216,t))
            # Red masonry plinth follows the stair under the green body.
            box('a44c32',31.74-.52*i,.6*i+.51,z,.81,.65,.41,roll=-atan2(.6,.52))
            if i%2==0:
                limb(at(i,.27),at(i+.32,.51),.093,.009,gold,5)
        box('a3482f',32.06,.17,z,1.29,.44,.85)
        box(gold,32.06,.43,z,1.33,.09,.9)
        # Turn the crossing carving from local +Z to the east-facing +X flight.
        lathe('19786b',32.32,.46,z,[(0,.33),(.49,.24),(.64,.32)],8)
        lathe(gold,32.32,.91,z,[(0,.33),(.11,.33)],8)
        start=len(verts)
        naga(0,1,0,'229671','15594e','dc4924')
        for j in range(start,len(verts)):
            u,v,w,nx,ny,nz,*colour=verts[j]
            verts[j]=(32.36+1.4*w,1.4*v,z-1.4*u,nz,ny,-nx,*colour)


def highland(hills,place,register,detail,tup):
    rng=Random(811)
    for x,z,r,top,h in RIDGE:
        hills.append(f'(center: {tup(x,z)}, radius: {float(r)}, summit: {float(top)}, height: {float(h)}),')
        for j in range(12):
            outer=r-(r-top)*j/12
            inner=r-(r-top)*(j+1)/12
            for k in range(24):
                for side in range(4):
                    def pt(d,t):
                        u,v=d*(t/12-1),d
                        for _ in range(side): u,v=v,-u
                        return (u,h*(r-d)/(r-top),v)
                    slope=['496d39','687e43','5a773e','708949'] if j<6 or side==0 else ['716f57','8b8061','667344','7e8156']
                    soil=bytes.fromhex(rng.choice(slope))
                    def tint(u,v):
                        t=(r-max(abs(u),abs(v)))/(r-top)
                        light=9*cos(.71*u+.21*v)+6*sin(.62*v-.13*u)
                        return [round(.21*c+.79*(base+(summit-base)*t)+light)
                                for c,base,summit in zip(soil,(103,130,71),(126,135,85))]
                    a,b=pt(outer,k),pt(outer,k+1)
                    painted_face(tint,a,b,pt(inner,k+1),pt(inner,k))
                    if j==0:
                        painted_face(tint,(a[0],-.09,a[2]),(b[0],-.09,b[2]),b,a)
        strip('aea26a',-top,-top,top,top,h)
        verge=Random('doi'+str(h))
        for i in range(r*6):
            u,v=verge.uniform(-r,r),verge.uniform(-r,r)
            d=max(abs(u),abs(v))
            if d<top+.85 or d>r-.75 or (u>0 and abs(v)<2.68): continue
            y=h*(r-d)/(r-top)
            for k in range(6):
                leaflet((u,y-.06,v),k*2.4,verge.uniform(.31,.77),verge.uniform(.19,.79),
                        .135,verge.choice(['5e813c','8ca247','417137']))
        if h==30:
            suthep.shoulder(r,top,h)
        model='doi-'+str(h)
        register(model)
        place(model,x,z)
        for i,c in enumerate(['456338','57773f','799149','a9a05d']):
            d=r-i*(r-top)/3
            detail.rect(x-d,z-d,x+d,z+d,c)
        for i in range(round(r*2.4)):
            u,v=rng.uniform(-r,r),rng.uniform(-r,r)
            d=max(abs(u),abs(v))
            if d<top+1 or (u>0 and abs(v)<3.6): continue
            y=h*(r-d)/(r-top)
            place('tree',x+u,z+v,.67,rng.random()*6,y-.34)
            detail.dot(x+u,z+v,2,'385736')
        if h==30:
            suthep.chedi(register)
            place('suthep-chedi',x,z,3.1,0,h,name='Suthep Chedi')
            suthep.terrace(h)
            detail.dot(x,z,4,'ffd36a')
            # The ascent is aligned with a single eastern slope.
            for j in range(100):
                box('d3aa72',r-(j+.5)*.26,j*.30+.12,0,.273,.34,3.34)
            naga_stair()
            # Border the summit court with an inset brick frieze and corner lamps.
            for s in [-1,1]:
                for i in range(-11,12):
                    box('984626',i*.5,h+.012,s*5.6,.48,.036,.38)
                    if s<0 or abs(i)>3:
                        box('984626',s*5.6,h+.012,i*.5,.38,.036,.48)
                for t in [-1,1]:
                    lathe('bb8355',s*5.5,h,t*5.5,[(0,.44),(.36,.34),(.5,.29),(1.26,.22),(1.4,.39)],8)
                    lathe(gold,s*5.5,h+1.4,t*5.5,[(0,.38),(.23,.29),(.82,.04)],8)
            register('doi-ascent')
            place('doi-ascent',x,z)

RIDGE=[(-339,-513,32,6,30),(-368,-551,23,4,21),(-333,-562,18,4,14),
       (-359,-466,23,4,18),(-318,-463,15,4,10)]
ISLANDS=[(-72,341),(-77,327),(-56,331),(-68,313),(-79,300),(-63,377),
         (-58,361),(-93,374),(-68,384),(-78,407),(-93,419),(-81,426),
         (-64,459),(-52,498),(-39,512),(-54,535),(-50,563)]
# District entry points double as the browser's ?start= destinations.
LANDMARKS=[
    ('tiger_hollow','Tiger Hollow',(-50,150,-12,205),(-27,180)),
    ('shell_bay','Shell Bay',(-125,319,-61,364),(-82,346)),
    ('suthep','Suthep Ascent',(-372,-544,-306,-482),(-334,-513)),
    ('khan_point','Khan Point',(116,-568,154,-546),(136,-559)),
    ('ping_wharf','Ping Wharf',(-216,-536,-182,-508),(-191,-512)),
    ('ochre_plain','Ochre Plain',(-503,-700,-444,-662),(-470,-665)),
    ('silk_fields','Silk Fields',(-225,-319,-159,-265),(-171,-288)),
    ('palm_grove','Palm Grove',(-186,322,-133,366),(-138,343)),
]
FARMS=[(-185,-273,-11),(-148,327,11)]
STANDS=[
    ('old_teak',-26,162),('mulberry',-15,198),('padauk',-46,181),
    ('agarwood',28,191),('rain',32,164),('padauk',-46,202),
    ('tamarind',-36,-186),('rain',30,-207),('mulberry',-69,-177),
    ('pine',-302,-534),('pine',-301,-492),('old_teak',-295,-447),
    ('mulberry',-169,-270),('rain',-187,-323),('old_teak',-113,-407),
    ('tamarind',-462,-598),('tamarind',-521,-596),
    ('mulberry',-170,364),('ironwood',-163,310),('agarwood',-143,414),
    ('padauk',-114,445),('rain',-115,396),
]
MINES=[('limestone',-303,-519),('blue_ore',-305,-550),('silver',-137,-433),
       ('gold',-453,-685),('iron_sand',-119,362),('coal',-102,457)]
VILLAS=[(-118,328,0),(-115,352,pi),(-138,332,pi/2),(-139,353,pi/2),
        (-170,-297,0),(-171,-281,pi),(-179,-308,0),(-197,-308,0),
        (-190,-521,0),(-188,-531,pi/2),(-213,-525,pi/2),(-214,-502,pi/2),
        (146,-549,-pi/2),(116,-545,pi),(154,-534,-pi/2),(155,-523,-pi/2)]
TEMPLES=[(-479,-687),(-538,-685),(-482,-609),(-448,-606)]
def fields(place,detail):
    for x,z,step in FARMS:
        for i in range(3):
            for j in range(3):
                u,v=x-i*13,z+j*step
                ripe=(i+2*j)%3!=1
                place('golden-paddy' if ripe else 'green-paddy',u,v)
                detail.rect(u-6,v-5,u+6,v+5,'d5b344' if ripe else '95af47')

def islands():
    for i,(x,z) in enumerate(ISLANDS):
        if (x,z)==(-58,361):
            yield 'sea-arch',x,z,0,-.56
        else:
            kind=islets.OFFSHORE.get(z,'coral-skerry' if i%3==1 else 'coral-stack')
            yield kind,x,z,5 if i==0 else 0,i*1.8

def atlas(draw,xy,peak):
    shore=[xy(coast(z),z) for z in range(202,535)]
    draw.polygon([(min(1166,x),y) for x,y in shore]+[(1166,1139),(1166,shore[0][1])],'#639f9c')
    draw.line(shore,'#ffe39a',4)
    for kind,x,z,_,yaw in islands():
        if z<=526:  # inside the paper chart border
            project(draw,xy,kind,x,z,yaw)
    for _,path,_,_ in RIVERS:
        draw.line([xy((l+r)/2,z) for z,l,r in path],'#448589',5)
    for x,z,r,_,h in RIDGE:
        peak(*xy(x,z),h)
    for _,_,_,entry in LANDMARKS:
        x,y=xy(*entry)
        draw.polygon([(x,y-7),(x+6,y),(x,y+7),(x-6,y)],'#ecaa43','#76382b',2)

def clear_land(x,z):
    if 192<=z<=576 and x>strand(z)-7: return True
    if -40<=x<=-6 and 170<z<191: return True
    for _,path,_,_ in RIVERS:
        pair=banks(path,z)
        if pair and pair[0]-1<x<pair[1]+1: return True
    if any(max(abs(x-u),abs(z-v))<r+1 for u,v,r,_,_ in RIDGE): return True
    if any(abs(x-u+13)<20 and abs(z-v-step)<17 for u,v,step in FARMS): return True
    if any(hypot(x-u,z-v)<6 for u,v,_ in VILLAS): return True
    if any(hypot(x-u,z-v)<10 for _,u,v in STANDS+MINES): return True
    return any(hypot(x-u,z-v)<3 for _,_,_,(u,v) in LANDMARKS)

def build(objects,districts,hills,place,register,detail,blocked_rect,tup,groups):
    rng=Random(7719)
    original=len(objects)
    kept=[]
    for line in objects:
        match=re.search(r'prefab: "(.*?)", position: \(([^,]+),[^,]+,([^)]+)\)',line)
        if match:
            k,x,z=match[1],float(match[2]),float(match[3])
            if (k.startswith('wild-verge') or k in ('tree','small_palm','palm','banana-clump')) and clear_land(x,z):
                continue
            if k.startswith('country-') and ((z>=256 and x>=-128) or any(
                    abs(t-z)<=64 and l-65<x<r+65 for _,path,_,_ in RIVERS for t,l,r in path)):
                line=line.replace('"'+k+'"','"bank-grass"')
        kept.append(line)
    models(register)
    water(detail,place,register,blocked_rect)
    highland(hills,place,register,detail,tup)
    # A wooded bank behind the confluence, with small breaks between crowns.
    forest=Random(336)
    for x,z in [(105,-581),(138,-585),(152,-577),(162,-569),(172,-556),(179,-536)]:
        for i in range(11):
            a,b=x+forest.uniform(-8,8),z+forest.uniform(-5,5)
            if a<banks(MEKONG,b)[1]+3 or (banks(KHAN,b) and a<banks(KHAN,b)[1]+3): continue
            kind=forest.choice(['banana-clump','tree','tree','small_palm'])
            place(kind,a,b,.69,forest.random()*6)
            detail.dot(a,b,2,'385736')
    place('flower_canoe',127,-565,0,1.17)
    place('fruit_canoe',142,-564,0,.87)
    for key,name,bounds,entry in LANDMARKS:
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(*bounds)}, entry: {tup(*entry)}),')
    for x,z,yaw in VILLAS:
        place('weaver-veranda',x,z,2.97,yaw)
        detail.rect(x-3,z-2,x+3,z+2,'9b5733')
        place('court_lamp',x+3.6*sin(yaw)+2*cos(yaw),z+3.6*cos(yaw)-2*sin(yaw),.34,yaw)
    for kind,x,z,r,yaw in islands():
        place(kind,x,z,r,yaw,name='Shell Bay Window' if kind=='sea-arch' else None)
    for z in range(295,469,4):
        x=strand(z)-rng.uniform(3.4,6)
        if 331<=z<=350 or any(hypot(x-u,z-v)<5 for u,v,_ in VILLAS) or not clear_of_stations(x,z): continue
        # Leave two paths from the Salt Road to the lift net handles.
        if z in (423,427,431,435):
            x,z={423:(-118,421.5),427:(-115.8,428),431:(-116.7,430),435:(-112.3,437)}[z]
        place(rng.choice(['small_palm','palm']),x,z,.59,rng.random()*6)
        detail.dot(x,z,2,'365741')
    # Align long boats with narrow channels and keep their bows clear of decks.
    boats = [(-89,328,0), (-91,355,.92), (-84,389,1.84), (-104,414,2.76),
             (-201,-522,3.68), (-202,-504,.15), (111,-554,5.52),
             (152,-557,.91), (94,-519,1.1), (-554,-627,8.28)]
    for i,(x,z,yaw) in enumerate(boats):
        place('fruit_canoe' if i%2 else 'flower_canoe',x,z,0,yaw)
    for x,z in TEMPLES:
        place('sun-terraces',x,z,6.25)
        detail.dot(x,z,5,'ffd36a')
    for i in range(105):
        x,z=rng.uniform(-535,-449),rng.uniform(-696,-590)
        if abs(z+640)<10 or (abs(x+512)<29 and abs(z+640)<28): continue
        place('steppe',x,z,0,rng.random()*pi)
    for x,z in [(-490,-681),(-468,-680),(-461,-693),(-504,-698),(-530,-673),
                (-473,-614),(-481,-600),(-456,-611),(-537,-607),(-512,-585)]:
        place('dry-thorn',x,z,.57,rng.random()*6)
        detail.dot(x,z,3,'778142')
    lanes(place,register,detail)
    resources(objects,place,detail,tup,groups,Random(7719))
    for n,z in enumerate((176,179,182)):
        objects.append(f'(id: "hollow_spirit_{n}", name: "Tiger Spirit", prefab: "tiger-spirit", position: {tup(-35,0,z)}, yaw: 1.57, collision_radius: 1.08, interaction: Some("challenge_tiger"), examine: Some("A gilded mask turns to watch the forest path.")),')
    groups.append('["hollow_spirit_0", "hollow_spirit_1", "hollow_spirit_2"],')
    objects[:original]=kept

def clear_of_stations(x,z):
    return all(hypot(x-u,z-v)>10 for _,u,v in STANDS+MINES)

def resources(objects,place,detail,tup,groups,rng):
    trees={key:name for key,name,*_ in GROVES}
    trees['mulberry']='Paper Mulberry'
    ores={key:name for key,name,*_ in SITES}
    for key,x,z in STANDS+MINES:
        mining=key in ores
        if mining:
            model,label,action,tool,r='seam-'+key,ores[key]+' Deposit','mine_'+key,'pickaxe',1.15
            place('talus',x,z-4,1.75)
            place('talus',x-2.6,z-6,1.7,.67)
        else:
            model='paper-mulberry' if key=='mulberry' else 'wood-'+key
            label,action,tool,r=trees[key],'cut_'+key,'hatchet',.9
        ids=[]
        offsets=[(-4,1),(0,-.4),(4,1)] if mining else [
            (-6,-4),(-1,-6),(4,-5),(6,-1),(5,4),(1,6),(-4,5),(-6,1),(-1,0)]
        for i,(u,v) in enumerate(offsets):
            if key=="pine": u*=.53
            # The east edge of Silk Fields follows the old west rampart.
            if (x,z)==(-169,-270) and u>0: u*=.65
            a,b=x+u+rng.uniform(-.45,.45),z+v+rng.uniform(-.45,.45)
            ident=f'land_{key}_{x}_{z}_{i}'
            ids.append(f'"{ident}"')
            objects.append(f'(id: "{ident}", name: "{label}", prefab: "{model}", position: {tup(a,0,b)}, yaw: {i*.7:.2f}, interaction: Some("{action}"), alternatives: ["borrow_{tool}"], collision_radius: {r}),')
            if mining: detail.rect(a-1,b-1,a+1,b+1,'877467')
            else: detail.dot(a,b,2,'385736')
        groups.append('['+', '.join(ids)+'],')

# Crooked laterite paths lead off the roads to the beach, the weaving
# settlement and an open courtyard surrounded by harvestable trees.
def lanes(place,register,detail):
    rng=Random(78)
    for name,path in [
        ('tiger',[(-1,180),(-9,179),(-15,181),(-23,181),(-29,179),(-37,179)]),
        ('bay',[(-135,342),(-125,341),(-115,338),(-109,338),(-102,341),(-96,341)]),
        ('silk',[(-161,-277),(-162,-285),(-172,-289),(-175,-300),(-185,-303),(-197,-303)]),
        ('wharf',[(-192,-512),(-195,-517),(-194,-525),(-193,-535)]),
        ('ascent',[(-296,-512),(-303,-513),(-308,-513)]),
        ('spires',[(-467,-641),(-470,-654),(-467,-662),(-471,-672),(-479,-680)]),
    ]:
        for i,((x,z),(u,v)) in enumerate(zip(path,path[1:])):
            steps=round(hypot(u-x,v-z)*2)
            for j in range(steps+1):
                t=j/steps
                a,b=x+t*(u-x),z+t*(v-z)
                radius=1.41+.18*sin(i+j*.61)
                for d,c,h in [(radius,'978053',-.056),(radius-.23,'c29c69',-.052)]:
                    lathe(c,a,h,b,[(-.01,d),(.001,d)],9)
                for k in range(4):
                    dx,dz=rng.uniform(-1,1),rng.uniform(-1,1)
                    w=rng.uniform(.05,.22)
                    strip(rng.choice(['d5b580','a98f68']),a+dx,b+dz,a+dx+w,b+dz+.06,-.044)
        detail.draw.line([detail.xy(x,z) for x,z in path],fill='#d7a765',width=4)
        emit('lane-'+name,*path[len(path)//2],register,place)

    # Lichen-covered terrace and broken columns at the forest shrine.
    for i in range(10):
        for j in range(11):
            if i in (0,9) and rng.random()<.35: continue
            box(rng.choice(['837759','76694c','90856b','998961']),i-4.5,-.053,j-5,.985,.095,.985)
    for s in [-1,1]:
        for x in (-4,0,4):
            h=rng.randint(2,7)
            for i in range(h):
                box('615447',x,.23+i*.48,s*5,.73,.47,.72)
                box('9e855e',x,.44+i*.48,s*5,.86,.065,.86)
            box('64703e',x,h*.48,s*5,.96,.11,.93)
    register('shrine-court')
    place('shrine-court',-33,179)
    detail.rect(-38,174,-28,184,'92775b')
    lathe('8b7a50',0,0,0,[(0,.61),(.34,.5),(.48,.51)],8)
    register('talus-marker')
    for x in [-37,-33,-29]:
        for z in [174,184]:
            place('talus-marker',x,z,.5)
    for z in [171,189]:
        for x in [-37,-30,-22,-13]:
            place('banana-clump',x,z,.57,rng.random()*6)
            detail.dot(x,z,2,'466637')
    for z in [176,182]:
        place('court_lamp',-26,z,.39,pi/2)
