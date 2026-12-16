"""Vertex-painted canal scenery. All dimensions are in world units."""
from math import pi,cos,sin,hypot
from random import Random
from characters import head, woven_hat, oval, skin
from geometry import foliage,verts,lamp,box,lathe,face,painted_face,save,wood,dark,rim,gold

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

def bloom(x,y,z,size,colors):
    # Two whorls of folded petals with distinct tips and shaded undersides.
    for layer in range(2):
        for k in range(7):
            angle=(k+.5*layer)*2*pi/7
            def petal(u,v,h):
                return (x+size*(u*cos(angle)-v*sin(angle)),y+size*h,z+size*(u*sin(angle)+v*cos(angle)))
            base=petal(.11,0,0)
            tip=petal(1.-.37*layer,0,.56+.32*layer)
            fold=petal(.58-.21*layer,0,.14+.16*layer)
            for side in [-1,1]:
                edge=petal(.65-.21*layer,side*(.31-.08*layer),.42+.18*layer)
                for tri in [(base,edge,fold),(fold,edge,tip)]:
                    top=tri[::side]
                    face(colors[layer],*top)
                    face(colors[2],*reversed(top))
    lathe('ffcb38',x,y,z,[(.03*size,.16*size),(.49*size,.24*size)],7)

pink=('ff9da9','ffe0cb','c64169')
def basket(x,y,z,color,flowers):
    lathe('b68145',x,y,z,[(0,.29),(.34,.46),(.40,.47)],12)
    for t in [.10,.23,.37]:
        lathe('734725',x,y+t,z,[(0,.32+t*.45),(.032,.34+t*.45)],12)
    for k in range(12):
        a=k*pi/6
        rod('d79e56',(x+.3*cos(a),y,z+.3*sin(a)),(x+.47*cos(a),y+.395,z+.47*sin(a)),.014)
    if flowers:
        lathe('4e752f',x,y+.4,z,[(0,.48),(.18,.38),(.3,.15)],9)
    for count,r,h in [(7,.305,.46),(4,.15,.59),(1,0,.72)]:
        for i in range(count):
            a=i*2*pi/count
            c=rng.choice(color)
            u,v=x+cos(a)*r,z+sin(a)*r
            if flowers:
                bloom(u,y+h,v,.21,c)
            else:
                lathe(c,u,y+h,v,[(-.12,.05),(-.064,.125),(.037,.153),(.118,.082)],8)
                rod('5e7c27',(u,y+h+.104,v),(u+.078,y+h+.172,v+.03),.032)

def seller(shirt,florist):
    # Use the same head and hat as the walking residents, facing the bow.
    start=len(verts)
    head(florist,'florist' if florist else 'fisher')
    woven_hat()
    for i in range(start,len(verts)):
        x,y,z,nx,ny,nz,*color=verts[i]
        verts[i]=(-x,y-.34,1.64-z,-nx,ny,-nz,*color)
    lathe(shirt,0,.56,1.7,[(0,.27),(.18,.253),(.55,.31),(.71,.297),(.815,.129)],14)
    lathe('933637',0,.63,1.7,[(0,.282),(.13,.27)],14)
    lathe(gold,0,.71,1.7,[(0,.28),(.025,.278)],14)
    for side in [-1,1]:
        rod('363540',(.15*side,.64,1.65),(.22*side,.65,1.08),.155)
        rod('363540',(.22*side,.65,1.08),(.32*side,.26,1.08),.108)
        oval(skin,.32*side,.24,.99,.093,.063,.159)
        rod(gold,(.14*side,1.34,1.61),(0,1.06,1.39),.023)
        elbow=(side*.43,.97,1.5)
        rod(shirt,(side*.246,1.24,1.7),elbow,.121)
        oval(shirt,side*.253,1.229,1.695,.129,.134,.126)
        x=.46+side*.31
        y=1.45-(x+.08)*1.54/2.63
        hand=(x,y,1.13)
        rod(skin,elbow,hand,.079)
        oval(skin,x,y,1.13,.093,.089,.084)
    rod(rim,(-.08,1.45,1.13),(2.55,-.09,1.13),.049)
    box(wood,2.28,.087,1.13,.92,.073,.32,-.53)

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
    for i,colors in enumerate(produce): basket(0,.2,-2.03+i*1.23,colors,name=="flower-canoe")
    # Bamboo crook and suspended lamp over the water.
    rod(wood,(-.86,.48,-1.28),(-.96,2.51,-1.28),.044)
    rod(rim,(-.84,2.44,-1.28),(-1.59,2.48,-1.28),.039)
    rod(dark,(-1.48,2.48,-1.28),(-1.48,2.16,-1.28),.017)
    lamp(-1.48,1.87,-1.28,.79)
    seller(shirt,name=="flower-canoe")
    # Draped flower garlands on both sides of the prow.
    for side in [-1,1]:
        for i in range(15):
            t=i/14
            x=side*(.11+.77*t)
            z=-4.58+1.64*t
            y=1.52-.74*t-1.19*t*(1.-t)
            c=('ed9315','ffc12a','fff2be','fff2be','b42a27')[i%5]
            lathe(c,x,y,z,[(-.083,.057),(0,.108),(.083,.057)],7)
    save(name)

boat('fruit-canoe','257577',[['b84420','da6323'],['749334','668638'],['edb92a','ffcf40']])
boat('flower-canoe','804478',[[pink,('fe789a','ffc8db','b94869')],
                              [('ffb127','ffec7c','c86813'),('ffcc2e','fff598','dc8911')],
                              [('fff2db','ffffff','e79899'),('ffe0db','ffffff','eda598')]])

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
        box(dark,0,.027,z,18.8,.23,.24)
        box('b36932',0,.15,z,18.8,.063,.26)
        for y in [.52,1.13]:
            box('652d21',0,y,z,18.8,.123,.13)
            box('bc6838',0,y+.068,z,18.8,.035,.159)
        for i in range(-4,5):
            x=i*2.26
            box(wood,x,.64,z,.216,1.47,.216)
            box(dark,x,.265,z,.282,.22,.282)
            box('943523',x,1.295,z,.29,.184,.29)
            box(gold,x,1.367,z,.299,.037,.299)
            for y in [.38,1.03,1.09,1.15]:
                box('d4a769',x,y,z,.232,.043,.232)
            if abs(i) in (1,3):
                lathe(dark,x,1.38,z,[(0,.188),(.12,.136),(.17,.245)],12)
            else:
                lathe('a74525',x,1.38,z,[(0,.14),(.085,.16),(.18,.08)],8)
                lathe(gold,x,1.55,z,[(0,.086),(.106,.018)],8)
            if i==4:
                continue
            # Open diamond fretwork leaves the crossing visible from low angles.
            mid=x+1.13
            for side in [-1,1]:
                for dy in [-.226,.226]:
                    rod('9b492c',(mid+.42*side,.83,z),(mid,.83+dy,z),.044)
                box('752c24',mid+.67*side,.832,z,.068,.5,.085)
            box('9b492c',mid,.83,z,.052,.45,.065)
            box(gold,mid,.83,z,.19,.19,.085,pi/4)
            box('23837b',mid,.83,z,.109,.109,.096,pi/4)
    save('plank-bridge')
    # Separate instances let the camera hide only the lantern in its sight line.
    lamp(0,1.85,0,.78)
    lathe('763326',0,2.14,0,[(0,.298),(.056,.298),(.137,.158)],12)
    lathe(gold,0,2.26,0,[(0,.116),(.067,.136),(.207,.012)],10)
    save('bridge-lamp')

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
        y=rng.uniform(.012,.051)
        r=rng.uniform(.12,.34)
        green=rng.choice(['426832','547b3b','6f8c37'])
        # Shallow cupped leaves, with a radial cleft pointing away from the stem.
        def edge(k):
            a=i*2.399+k*pi/8
            return (x+r*cos(a),y+.04+.013*sin(a*3),z+r*sin(a))
        for k in range(15):
            face(green if k%3 else '699443',(x,y,z),edge(k+1),edge(k))
        if i%5==0:
            rod('50682c',(x,y,z),(x,.29,z),.018)
            bloom(x,.27,z,.243,pink)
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
    # One shared 22 m strip. Break up the skyline and close the gaps at ground level.
    rng=Random(934)
    for i in range(7):
        x,z=(i-3)*3.15,rng.uniform(-1.7,1.7)
        h=rng.uniform(5.4,10.2)
        lathe('69442c',x,-.15,z,[(0,.73),(.8,.4),(h,.21)],7)
        for j in range(5):
            a=j*2.4+i
            dx,dz=cos(a)*2.25,sin(a)*2.25
            y=h+.5-j*.58
            fork=(x+dx*.49,y-.99,z+dz*.49)
            rod('62402c',(x,y-2.82,z),fork,.187)
            rod('765037',fork,(x+dx,y,z+dz),.12)
            foliage(rng,x+dx,y,z+dz,rng.uniform(1.9,2.56),rng.choice(['537b37','396535','728d38','426e38']),7)
            foliage(rng,x+dx*1.54,y+.19,z+dz*1.54,1.39,rng.choice(['658937','859f43','578538']),6)
            for k in range(3):
                t=k*.29-.26
                foliage(rng,x+dx*1.64+dz*t,y-.53,z+dz*1.64-dx*t,.77,rng.choice(['497439','6f9039','375f31']),5)
            if j%2==0:
                for k in range(3):
                    t=.11*(k-1)
                    lathe('efad31',x+dx*1.84+dz*t,y-.83+.19*(k%2),z+dz*1.84-dx*t,[(-.21,.056),(-.04,.149),(.1,.118),(.16,.041)],6)
        foliage(rng,x,h+1.74,z,2.91,'829344')
        for j in range(5):
            a=j*2.4
            foliage(rng,x+1.84*cos(a),h+1.47+.42*sin(a),z+1.84*sin(a),1.7,rng.choice(['91a841','70913a','5f8637']),6)
        for j in range(6):
            u,v=x+rng.uniform(-1.3,1.3),z+rng.uniform(-2.9,2.9)
            foliage(rng,u,.52,v,rng.uniform(1.38,2.29),rng.choice(['3a6233','627e30','41632e']),6)
            foliage(rng,u+.53,1.24,v+.36,1.16,rng.choice(['698839','91a743','598337']),6)
    save('orchard-grove')

grove()

def bamboo(cut,low=False):
    rng=Random(77)
    for i in range(11):
        a=i*2.399
        dx,dz=cos(a),sin(a)
        h=3.+rng.random()*2.
        def node(t):
            return (dx*(.47+.13*t),t,dz*(.47+.13*t))
        color=rng.choice(['587d36','769234','819c45','486839'])
        for j in range(1 if cut else 9):
            if low and j>=2:
                break
            t=j*h/9
            tip=t+h/9
            rod(color,node(t),node(tip),.092)
            rod('acaf51',node(tip-.066),node(tip-.022),.112)
            if cut:
                rod('ecda92',node(tip),node(tip+.018),.073)
            elif j>=4 or (low and j==1):
                x,y,z=node(tip)
                for angle in [a-1.3,a+.3,a+1.1]:
                    u,v=cos(angle),sin(angle)
                    points=[(x,y,z),(x+.49*u-.115*v,y+.23,z+.49*v+.115*u),(x+u,y+.06,z+v),(x+.49*u+.115*v,y+.16,z+.49*v-.115*u)]
                    face('689435',*points)
                    face('406931',*reversed(points))
    save('cut-bamboo' if cut else ('bamboo-low' if low else 'bamboo'))

bamboo(False)
bamboo(True)
bamboo(False,low=True)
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
