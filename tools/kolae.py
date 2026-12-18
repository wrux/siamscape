"""Painted fishing boats and an anchovy landing across from Salt Gardens."""
from math import cos, sin, pi
from random import Random
from bagan import oval
from geography import coast, emit
from geometry import box, dark, face, gold, lamp, lathe, lower, wood
from shell_bay import spar

RED='c93720'
SUN='ffcb38'
CREAM='fff2bb'
SEA='009591'
INK='163463'


def boat(register, name, field, petal):
    # Longitudinal planks follow a narrow keel, flared sides and rising ends.
    def hull(x,t,side,offset=0):
        q=abs(x)/5
        beam=(1-q**3)*(.41+.72*t)+.05
        return x,-.38+1.46*t+1.24*q**4,side*(beam+offset)

    bands=[(0,.32,dark),(.32,.43,RED),(.43,.48,SUN),(.48,.53,SEA),
           (.53,.87,field),(.87,.905,SUN),(.905,.975,RED),(.975,1,CREAM)]
    for side in (-1,1):
        for i in range(-20,20):
            x,u=i/4,(i+1)/4
            def plank(c,a,b):
                points=[hull(x,a,side),hull(u,a,side),hull(u,b,side),hull(x,b,side)]
                face(c,*(points if side>0 else points[::-1]))
            for a,b,c in bands:
                plank(c,a,b)
            # Return the gunwale across its thickness into the open hull.
            for a,b,d,e,c in [(1,1,0,-.09,gold),(1,.58,-.09,-.09,wood)]:
                if abs(x)==5 or abs(u)==5:
                    continue
                pts=[hull(x,a,side,d),hull(u,a,side,d),hull(u,b,side,e),hull(x,b,side,e)]
                face(c,*(pts if side>0 else pts[::-1]))
            # A flat timber sole between the two sides.
            if side==1:
                face('8d4528',hull(x,.58,-1),hull(x,.58,1),hull(u,.58,1),hull(u,.58,-1))
        # Petals painted on the curved planking. Subdivide to follow the flare.
        for j in range(-5,6):
            centre=.799*j
            def paint(dx,dy,d=.022):
                return hull(centre+dx,.70+dy,side,d)
            for k in range(6):
                a=k*pi/3
                def tip(r,t):
                    return paint(.34*r*cos(t),.146*r*sin(t))
                pts=[paint(0,0),tip(.68,a-.4),tip(1,a),tip(.68,a+.4)]
                face(petal if k%2 else SUN,*(pts if side>0 else pts[::-1]))
            for k in range(8):
                a,b=side*k*pi/4,side*(k+1)*pi/4
                face(CREAM,paint(0,0,.036),paint(.085*cos(a),.052*sin(a),.036),
                     paint(.085*cos(b),.052*sin(b),.036))
        # Painted high stems with a backwards curl and fluttering ties.
        prev=(4.93*side,1.,0)
        for x,y in [(5,1.8),(5.2,2.44),(5.45,2.84),(5.32,3.19),(5.06,3.25),(4.95,3.04)]:
            p=(x*side,y,0)
            spar(RED,prev,p,.18)
            for sign in (-1,1):
                spar(SUN,(*prev[:2],sign*.142),(*p[:2],sign*.142),.046)
            prev=p
        for j,c in enumerate([SEA,SUN,RED]):
            x=side*(5.12+.037*j)
            box(c,x,2.16+j*.113,0,.37,.11,.39,-side*.31)
            spar(c,(x,2.19+j*.113,.15),(x-side*(.66+.11*j),1.58+j*.21,.47),.06)
    for i in range(-3,4):
        box('c48240',i,.89,0,.36,.12,1.98*(1-(abs(i)/5)**3))
    for x in (-1.5,1.5):
        lathe('bc7942',x,.46,0,[(0,.32),(.53,.425),(.59,.425),(.59,.36),(.48,.36)],12)
        for j in range(3):
            lathe('e7b764',x,.61+.16*j,0,[(0,.369+j*.03),(.028,.374+j*.03)],12)
        oval('587e72',x,1.01,0,.38,.16,.37,8)
    register(name,'floating: true, ')


def rack(register):
    # Woven tray on splayed legs. Silver fish alternate heads and tails.
    for s in (-1,1):
        for t in (-1,1):
            spar(wood,(s*1.34,-.12,t*.66),(s*1.16,1.13,t*.51),.104)
        box(dark,0,.93,s*.57,2.91,.17,.124)
        box(wood,s*1.39,.93,0,.14,.18,1.37)
    for i in range(-13,14):
        box('ca9657' if i%2 else 'e5b572',i*.097,.915,0,.088,.077,1.11)
    rng=Random(807)
    for i in range(-6,7):
        for j in (-1,1):
            x,z=i*.188+rng.uniform(-.018,.018),j*.244
            s=(-1)**i
            oval(rng.choice(['a2c8ce','e9e5c5','93b1bb']),x,.997,z,.063,.061,.171,6)
            oval('426375',x,1.04,z,.036,.028,.141,5)
            box(INK,x,1.055,z+s*.102,.034,.026,.03)
            face('77909b',(x-.067,.99,z-.219*s),(x,.99,z-.121*s),(x+.067,.99,z-.219*s))
            face('77909b',(x+.067,.99,z-.219*s),(x,.99,z-.121*s),(x-.067,.99,z-.219*s))
    register('anchovy-rack','pick_size: Some((2.94,1.13,1.42)), ')


def build(objects,districts,place,register,detail,blocked_rect,tup,groups):
    boat(register,'kolae-indigo',INK,'ef5732')
    boat(register,'kolae-jade','03655a','ff8070')
    rack(register)
    for kind,x,z,yaw in [('indigo',-98,380,.09),('jade',-94,395,-.64),
                         ('indigo',-87,403,.86)]:
        place('kolae-'+kind,x,z,0,yaw,name='Painted Kolae')
    districts.insert(0,'(id: "painted_shore", name: "Painted Shore", bounds: (-117.,377.,-90.,391.), entry: (-104.,385.)),')
    for i,z in enumerate((385,389)):
        x=coast(z)-.47
        objects.append(f'(id: "shore_net_{i}", name: "Anchovy Jetty", prefab: "jetty-anchovy", '
                       f'position: {tup(x,0,z)}, interaction: Some("catch_anchovy"), '
                       'alternatives: ["borrow_fine_net"], examine: Some("Borrow a fine net. The drying rack is west among the palms.")),')
    groups.append('["shore_net_0", "shore_net_1"],')
    objects.append('(id: "shore_rack", name: "Anchovy Drying Rack", prefab: "anchovy-rack", '
                   'position: (-112.,0.,387.), collision_radius: 1.18, interaction: Some("cook_anchovy"), '
                   'examine: Some("Sun and salt preserve the catch. Maliwan buys dried fish next to the rack.")),')
    objects.append('(id: "shore_trader", name: "Maliwan", prefab: "fisher", position: (-115.,0.,386.6), '
                   'yaw: 2.81, collision_radius: 0.5, interaction: Some("trade_gulf_food"), '
                   'examine: Some("Maliwan buys dried anchovies for the travellers on Salt Road.")),')
    stall(register)
    place('shore-sail',-115.5,387.92)
    blocked_rect(-116.94,387.46,-114.06,388.4)
    detail.rect(-117,387,-114,389,'168474')
    path_to_shore(register,place,detail)
    detail.dot(-115,386.6,1,'ffdc57')


def stall(register):
    # Cantilevered striped sail. Keep the poles together behind the merchant.
    for side in (-1,1):
        x=side*1.24
        lathe(wood,x,0,0,[(-.12,.12),(3.72,.09)],8)
        for i in range(7):
            lathe('dea34a',x,.35+.49*i,0,[(0,.125),(.055,.125)],8)
        spar(dark,(x,2.21,0),(x,3.24,-1.57),.085)
        spar(wood,(x,3.63,.49),(x,3.04,-2.36),.098)
        lamp(x,2.65,-2.14,.69)
        lathe('bc8042',x*.87,0,0,[(0,.32),(.72,.42),(.81,.4),(.81,.33),(.72,.33)],12)
        for i in range(4):
            lathe('f0be66',x*.87,.159+.18*i,0,[(0,.357+.024*i),(.045,.36+.024*i)],12)
    for z,y in [(.45,3.63),(-2.32,3.04)]:
        box(wood,0,y,z,3.6,.12,.1)
    for n in range(9):
        l=(n-4.5)*.38
        r=l+.38
        c=CREAM if n%2 else SEA
        for j in range(7):
            def p(x,k):
                t=k/7
                return (x,3.73-.59*t-.16*sin(pi*t),.48-2.86*t)
            pts=[p(l,j),p(r,j),p(r,j+1),p(l,j+1)]
            face(c,*pts)
            face(c,*pts[::-1])
        box(c,l+.19,3.04,-2.38,.38,.22,.038)
        oval(c,l+.19,2.93,-2.38,.19,.13,.024,8)
        box(SUN,l+.19,3.05,-2.408,.38,.034,.035)
    # A fishtail motif on the dark fabric at the back of the stall.
    box(INK,0,1.94,.05,2.43,1.11,.06)
    oval(SUN,0,1.95,-.02,.68,.32,.054)
    for s in (-1,1):
        box(SUN,-.71,1.95+.116*s,-.02,.48,.182,.04,-s*.48)
    oval(INK,.41,1.99,-.076,.076,.076,.033)
    lights=', '.join(f'(kind: Paper, position: ({x},2.65,-2.14), size: 0.69, lumens: 58000.)'
                     for x in (-1.24,1.24))
    lower('shore-sail',1.1,'(0.,1.3,0.,2.6,1.2,.32),(0.,2.76,-.94,3.52,1.,2.96)',
          register,'lamps: ['+lights+'], ')


def path_to_shore(register,place,detail):
    # Join the main road north of the banana clump, then thread the palms.
    rng=Random(184)
    path=[(-125,383),(-120,382.28),(-117,382.69),(-114,384.32),
          (-110,385.09),(-107,385.18),(-104,384.79)]
    for i,((x,z),(u,v)) in enumerate(zip(path,path[1:])):
        for j in range(11):
            t=j/11
            a,b=x+(u-x)*t,z+(v-z)*t
            def edge(step,s):
                f=step/11
                return (x+(u-x)*f,.007,z+(v-z)*f+s*(1.29+.13*sin((i+f)*2)))
            face('e6c489',edge(j,-1),edge(j,1),edge(j+1,1),edge(j+1,-1))
            for s in (-1,1):
                for k in range(3):
                    d=rng.uniform(.08,.24)
                    offset=rng.uniform(.13,1.43)
                    box(rng.choice(['d8af72','f1d394','c9985e']),a,.013,b+s*offset,d,.005,d*.43,rng.uniform(-.005,.005))
    detail.draw.line([detail.xy(x,z) for x,z in path],fill='#eac68b',width=5)
    emit('lane-painted-shore',-114,384,register,place)
