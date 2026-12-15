"""Vertex-painted canal scenery. All dimensions are in world units."""
from math import pi,cos,sin,hypot
from random import Random
from geometry import lamp,box,lathe,face,painted_face,save,wood,dark,rim,gold

rng=Random(36)
boards=['8e603e','a77248','97673d','9c704c','835637']
def rod(color,a,b,r):
    # Sweep an octagon along the segment, including its two end caps.
    x,y,z=[q-p for p,q in zip(a,b)]
    length=hypot(x,y,z)
    x,y,z=x/length,y/length,z/length
    h=hypot(x,z)
    u=(z/h,0,-x/h) if h else (1,0,0)
    v=(y*u[2],z*u[0]-x*u[2],-y*u[0])
    def ring(p):
        return [tuple(t+r*(i*cos(k*pi/4)+j*sin(k*pi/4)) for t,i,j in zip(p,u,v)) for k in range(8)]
    lo,hi=ring(a),ring(b)
    for k in range(8):
        face(color,lo[k-1],lo[k],hi[k],hi[k-1])
    face(color,*reversed(lo))
    face(color,*hi)

def basket(x,y,z,color):
    lathe('b68145',x,y,z,[(0,.29),(.34,.46),(.40,.47)],12)
    for t in [.10,.23,.37]:
        lathe('734725',x,y+t,z,[(0,.32+t*.45),(.032,.34+t*.45)],12)
    for count,r,h in [(7,.305,.46),(4,.15,.59),(1,0,.72)]:
        for i in range(count):
            a=i*2*pi/count
            lathe(rng.choice(color),x+cos(a)*r,y+h,z+sin(a)*r,[(-.12,.05),(0,.151),(.12,.08)],6)

def boat(name,shirt,produce):
    # Flared gunwales, raised stem and a narrow flat floor.
    def pt(i,side,t):
        k=i/8
        return (side*(.64+.44*t)*(1-.81*k**4),-.11+.75*t+.73*k**4,k*(4.12+.42*t))
    for i in range(-8,8):
        face(dark,pt(i,-1,0),pt(i+1,-1,0),pt(i+1,1,0),pt(i,1,0))
        for side in [-1,1]:
            for j,c in enumerate([dark,wood,'a45831',wood,'d39144']):
                v=[pt(i,side,j/5),pt(i+1,side,j/5),pt(i+1,side,(j+1)/5),pt(i,side,(j+1)/5)]
                face(c,*v)
                face(c,*reversed(v))
            rod('603a27',pt(i,side,1),pt(i+1,side,1),.07)
            if i%2==0: rod(rim,pt(i,side,0),pt(i,side,1),.056)
    for s in [-1,1]:
        v=[pt(s*8,-1,0),pt(s*8,1,0),pt(s*8,1,1),pt(s*8,-1,1)]
        face(wood,*v)
        face(wood,*reversed(v))
        rod(dark,(0,.65,s*4.18),(0,1.84,s*4.79),.14)
        for j,c in enumerate(['ba3020','f8ac22','117971']):
            rod(c,(0,1.35+j*.10,s*(4.54+j*.05)),(0,1.45+j*.1,s*(4.59+j*.05)),.153)
    for i in range(-6,7):
        box(rng.choice(boards),0,.12+.003*i**2,i*.49,1.29-.00025*i**4,.12,.485)
    for z in [-2.8,-.85,1.74]:
        box(rim,0,.54,z,1.74,.115,.43)
    for i,colors in enumerate(produce): basket(0,.2,-2.03+i*1.23,colors)
    # Bamboo crook and suspended lamp over the water.
    rod(wood,(-.86,.48,-1.28),(-.96,2.51,-1.28),.044)
    rod(rim,(-.84,2.44,-1.28),(-1.59,2.48,-1.28),.039)
    rod(dark,(-1.48,2.48,-1.28),(-1.48,2.16,-1.28),.017)
    lamp(-1.48,1.87,-1.28,.79)
    # Seated oarsman with a broad woven hat.
    skin='ac6540'
    lathe(shirt,0,.56,1.7,[(0,.27),(.66,.34),(.83,.19)],8)
    lathe(skin,0,1.38,1.64,[(-.06,.12),(.04,.23),(.33,.24),(.41,.14)],8)
    lathe('804727',0,1.66,1.64,[(0,.5),(.05,.52)],12)
    lathe('d5a55b',0,1.71,1.64,[(0,.53),(.28,.05)],12)
    for s in [-1,1]:
        rod('363540',(.15*s,.64,1.65),(.22*s,.65,1.08),.155)
        rod(shirt,(s*.27,1.24,1.7),(s*.43,.97,1.5),.121)
        rod(skin,(s*.43,.97,1.5),(.65+s*.34,1.05-s*.18,1.13),.082)
    rod(rim,(-.08,1.45,1.13),(2.55,-.09,1.13),.049)
    box(wood,2.28,.087,1.13,.92,.073,.32,-.53)
    save(name)

boat('fruit-canoe','257577',[['b84420','da6323'],['749334','668638'],['edb92a','ffcf40']])
boat('flower-canoe','804478',[['e6c9a8','ef8db3'],['e89a13','f4c527'],['799244','668630']])

def deck():
    # Bridge centred at x=43, between the two banks.
    for i in range(45):
        x=(i-22)*.42
        box(rng.choice(boards),x,.025,0,.414,.14,3.05+rng.random()*.09)
        if i%3==0:
            for z in [-1.12,1.12]:
                lathe(dark,x,.095,z,[(0,.028),(.009,.028)],6)
    for s in [-1,1]:
        z=1.4*s
        for y in [-.06,.57,1.18]:
            box(dark,0,y,z,18.8,.14,.14)
        for i in range(-4,5):
            x=i*2.26
            box(wood,x,.58,z,.19,1.66,.19)
            box(rim,x,1.41,z,.23,.09,.23)
            for y in [1.06,1.13,1.2]:
                box('c79e68',x,y,z,.224,.05,.224)
    save('plank-bridge')

def bank():
    for i in range(90):
        box(rng.choice(boards),0,.071,i*.5-22.25,3.25+rng.random()*.08,.159,.492)
    for s in [-1,1]:
        box(dark,1.49*s,-.11,0,.19,.35,45)
    for i in range(14):
        z=i*3.12-20.2
        lathe(dark,1.46,-.25,z,[(0,.119),(1.13,.12)],8)
        if i%3==1:
            lathe(dark,1.46,.84,z,[(0,.079),(.33,.079),(.39,.19),(.44,.19)])
            lamp(1.46,1.53,z,.67)
            lathe(gold,1.46,1.8,z,[(0,.225),(.057,.23),(.18,.058),(.24,.01)])
        for h in [.58,.67,.76]:
            lathe('be945d',1.46,h,z,[(0,.135),(.065,.135)],8)
    save('quay')

def plants():
    for i in range(32):
        x,z=rng.uniform(-.76,.76),rng.uniform(-1.85,1.85)
        y=rng.uniform(-.022,.005)
        r=rng.uniform(.12,.34)
        lathe(rng.choice(['426832','547b3b','6f8c37']),x,y,z,[(0,r),(.012,r)],8)
        if i%5==0:
            rod('50682c',(x,y,z),(x,.3,z),.018)
            for k in range(7):
                a=k*2*pi/7
                rod('ef85a5',(x,.26,z),(x+.141*cos(a),.42,z+.141*sin(a)),.049)
            lathe('ffd050',x,.35,z,[(0,.07),(.09,.045)],7)
    save('lotus')

def water():
    # Intersecting wave trains with a darker band beside each quay.
    def point(i,j):
        x,z=i*.75,j*.45
        return (x,-.017+.005*sin(1.63*x+4.9*z)+.004*cos(.8*x-3.25*z),z)
    def tint(x,z):
        shade=round(10*cos(z*.62+x*.68)+5*sin(z*5.87-x*1.16)-38*(abs(x)/9)**3)
        return (64+shade,111+shade,104+shade)
    for i in range(-12,12):
        for j in range(-100,100):
            painted_face(tint,point(i,j),point(i,j+1),point(i+1,j+1),point(i+1,j))
    for i in range(430):
        x,z=rng.uniform(-8.3,8.3),rng.uniform(-44,44)
        width=rng.uniform(.08,.71)
        y=rng.uniform(-.007,-.004)
        face(rng.choice(['638b81','4e796f','829e90','44685e']),(x-width,y,z),(x,y,z+.044),(x+width,y,z),(x+.08,y,z-.037))
    save('water-glints')

deck()
bank()
plants()
water()

def trap(empty=False):
    for i in range(23):
        a=2*pi*i/23
        rod(rim,(.55*cos(a),.02,.55*sin(a)),(.3*cos(a),.96,.3*sin(a)),.037)
    for i in range(6):
        y=.04+i*.172
        r=.55-.25*y
        for k in range(16):
            a,b=k*pi/8,(k+1)*pi/8
            rod(dark,(r*cos(a),y,r*sin(a)),(r*cos(b),y,r*sin(b)),.044)
    lathe('33261f',0,.05,0,[(0,.48),(.73,.24)],12)
    rod(wood,(-.56,-.02,0),(-.56,2,0),.05)
    if empty:
        box('968364',-.39,1.32,0,.32,.24,.035)
        save('empty-trap')
        return
    for i,c in enumerate(['bd3824','f6b63d','bd3824']):
        box(c,-.28,1.81-i*.15,0,.55,.15,.035)
    save('bamboo-trap')

trap()
trap(True)

def grove():
    for i in range(7):
        x,z=(i-3)*3.15,rng.uniform(-2.,2.)
        h=rng.uniform(5.,10.)
        lathe('69442c',x,-.15,z,[(0,.73),(.8,.4),(h,.21)],7)
        for j in range(6):
            a=j*2.4
            dx,dz=cos(a)*2.45,sin(a)*2.45
            y=h+1-j*.55
            rod('62402c',(x,y-2.7,z),(x+dx,y,z+dz),.18)
            lathe(rng.choice(['577336','355a35','70843f','466f38']),x+dx,y,z+dz,[(-.68,1.3),(.1,2.47),(1.23,1.76),(1.73,.63)],7)
        lathe('829344',x,h+2,z,[(-1.,2.),(0,2.81),(1.25,1.41),(1.62,.52)],8)
        for j in range(5):
            lathe(rng.choice(['556f2e','61762c','41632e']),x+rng.uniform(-1,1),.12,z+rng.uniform(-2,2),[(-.3,1.2),(.59,1.66),(1.48,.6)],7)
    save('orchard-grove')

grove()

def bamboo(cut):
    rng=Random(77)
    for i in range(11):
        a=i*2.399
        dx,dz=cos(a),sin(a)
        h=3.+rng.random()*2.
        def node(t):
            return (dx*(.47+.13*t),t,dz*(.47+.13*t))
        color=rng.choice(['587d36','769234','819c45','486839'])
        for j in range(1 if cut else 9):
            t=j*h/9
            tip=t+h/9
            rod(color,node(t),node(tip),.092)
            rod('acaf51',node(tip-.066),node(tip-.022),.112)
            if cut:
                rod('ecda92',node(tip),node(tip+.018),.073)
            elif j>=4:
                x,y,z=node(tip)
                for angle in [a-1.3,a+.3,a+1.1]:
                    u,v=cos(angle),sin(angle)
                    points=[(x,y,z),(x+.49*u-.115*v,y+.23,z+.49*v+.115*u),(x+u,y+.06,z+v),(x+.49*u+.115*v,y+.16,z+.49*v-.115*u)]
                    face('689435',*points)
                    face('406931',*reversed(points))
    save('cut-bamboo' if cut else 'bamboo')

bamboo(False)
bamboo(True)
for i in range(10):
    box(boards[i%5],0,.86,(i-4.5)*.15,2.58,.09,.146)
for x in [-1.09,1.09]:
    for z in [-.55,.55]:
        box(dark,x,.44,z,.14,.9,.14)
for i in range(6):
    z=-.58+i*.135
    rod('abb64c',(-1.16,.988,z),(.17,.988,z),.061)
    for x in [-.93,-.21]: rod(dark,(x,.988,z),(x+.048,.988,z),.07)
for j in range(3):
    y=.94+j*.19
    lathe('855028',.72,y,.04,[(0,.29),(.2,.38)],12)
    for k in range(3):
        r=.303+.03*k
        lathe('cf9048',.72,y+.064*k,.04,[(0,r),(.046,r+.02)],12)
lathe('51331e',.72,1.518,.04,[(0,.32),(.005,.32)],12)
save('weaving-table')
