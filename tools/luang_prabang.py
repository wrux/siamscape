"""A riverside assembly hall on the peninsula north of Phousi."""
from math import pi, sin, cos
from random import Random
from geometry import box, dark, face, gold, lamp, lathe, lower
from shell_bay import spar
from terrain import slab

X,Z=137,-553
RED='88291e'
BRASS='b37122'
SUN='ffcf59'
JADE='147367'
INK='47232b'


def blossom(x,y,z,r):
    for i in range(8):
        t=i*pi/4
        box(gold,x+r*.61*cos(t),y+r*.61*sin(t),z,r*.56,r*.33,.034,t)
    box(SUN,x,y,z+.025,r*.46,r*.46,.04,pi/4)


LOWER_ROOF=(4.09,4.95,6.86,4.84)


def sweep(t):
    return 1.58*t-.58*t*t


def underside(x):
    span,_,peak,drop=LOWER_ROOF
    return peak-drop*sweep(abs(x)/span)-.025


def roofs():
    # Rounded skirts pass just above the side aisles. Each roof section
    # follows the same curve, rising toward the shorter central ridge.
    for step,(span,depth,peak,drop) in enumerate([LOWER_ROOF,
                                                  (3.66,3.58,7.64,4.56),
                                                  (3.08,2.32,8.22,4.04)]):
        def height(t):
            return peak-drop*sweep(t)
        for side in (-1,1):
            for i in range(18):
                a,b=i/18,(i+1)/18
                x,u=side*a*span,side*b*span
                y,v=height(a),height(b)
                col=['8b412a','a94c2b','9b4026'][i%3] if i<16 else JADE
                pts=[(x,y,-depth),(x,y,depth),(u,v,depth),(u,v,-depth)]
                face(col,*(pts if side>0 else pts[::-1]))
                face(dark,*(pts[::-1] if side>0 else pts))
                box('653225',u,v,0,.042,.054,2*depth)
                for end in (-1,1):
                    z=depth*end
                    for dy,c,r in [(0,gold,.102),(-.155,RED,.103),(-.246,SUN,.052)]:
                        spar(c,(x,y+dy,z),(u,v+dy,z),r)
                    # Infill above the door and behind the overlapping gables.
                    base=3.72 if step==0 else (6.82 if step==1 else 7.61)
                    if y>base:
                        points=[(x,base,z),(u,base,z),(u,max(base,v),z),(x,y,z)]
                        face(RED,*(points if side*end>0 else points[::-1]))
            box(gold,side*span,height(1),0,.14,.13,2*depth)
            for end in (-1,1):
                z=end*depth
                start=(side*span,height(1),z)
                for d,h,r in [(.21,.06,.118),(.4,.28,.093),(.46,.59,.068),(.42,.92,.041)]:
                    p=(side*(span+d),height(1)+h,z)
                    spar(SUN,start,p,r)
                    start=p
        box(gold,0,peak,0,.23,.21,depth*2+.16)
        for end in (-1,1):
            for i in range(5):
                spar(SUN,(0,peak+i*.21,end*(depth+i*i*.018)),
                     (0,peak+(i+1)*.21,end*(depth+(i+1)**2*.018)),.145-i*.023)
    # Seventeen gilded finials, tallest at the centre.
    for i in range(-8,9):
        k=1.42-abs(i)*.11
        lathe(SUN,0,8.29,i*.244,[(0,.107),(.12*k,.099),(.29*k,.046),
              (.35*k,.11),(.46*k,.087),(.69*k,.052),(k,.005)],8)


def lotus_floor():
    # The same floor remains visible when the orbit camera hides the hall.
    def panel(c,x,z,w,d,y):
        face(c,(x-w,y,z-d),(x-w,y,z+d),(x+w,y,z+d),(x+w,y,z-d))
    panel(INK,0,0,3.12,4.24,.777)
    panel(RED,0,0,3.06,4.18,.780)
    panel(SUN,0,0,2.73,3.85,.783)
    panel(INK,0,0,2.67,3.79,.786)
    for side in (-1,1):
        for i in range(-7,8):
            for x,z in [(2.90*side,i*.55),(i*.395,4.01*side)]:
                face(SUN,(x-.115,.784,z),(x,.784,z+.115),
                     (x+.115,.784,z),(x,.784,z-.115))
    for i in range(10):
        for j in range(14):
            panel(('99482d','a65432','af5a37')[(i+2*j)%3],
                  (i-4.5)*.53,(j-6.5)*.54,.26,.265,.789)
    for z0,r in [(-2.42,1.06),(0,1.22),(2.42,1.06)]:
        def point(i,radius,y):
            return (cos(i*pi/8)*r*radius,y,z0+sin(i*pi/8)*r*radius)
        for i in range(16):
            face(BRASS,point(i,0,.791),point(i+1,1,.791),point(i,1,.791))
            face(JADE,point(i,0,.794),point(i+1,.92,.794),point(i,.92,.794))
            face(SUN if i%2 else 'fff1ba',point(i,.1,.797),point(i+.5,.42,.797),
                 point(i,.84 if i%2 else .66,.797),point(i-.5,.42,.797))
        panel(SUN,0,z0,r*.08,r*.08,.797)


def hall(register):
    for y,w,h,d,c in [(.14,6.42,.43,8.62,'a75b3c'),(.42,6.64,.15,8.8,'f3cd99'),
                      (.59,6.21,.19,8.52,RED),(.724,6.43,.1,8.66,SUN)]:
        box(c,0,y,0,w,h,d)
    lotus_floor()
    for i in range(5):
        box('dfab76',0,.076+i*.15,5.47-i*.25,2.92,.15,.28)
    # Follow the roof profile above the side aisles and behind the gables.
    for side in (-1,1):
        x=side*2.67
        edge=underside(x)
        box(RED,x-side*.05,(edge+.77)/2,-.66,.1,edge-.77,6.92)
        for z in (-4.12,2.8):
            for i in range(12):
                a,b=x*i/12,x*(i+1)/12
                pts=[(a,.77,z),(b,.77,z),(b,underside(b),z),(a,underside(a),z)]
                face(RED,*(pts if side*z>0 else pts[::-1]))
    box(INK,0,2.15,2.825,2.03,2.78,.08)
    for end in (-1,1):
        z=4.958*end
        box(BRASS,0,3.77,z,3.74,.16,.19)
        blossom(0,4.61,z+end*.086,.59)
        for side in (-1,1):
            for j in range(4):
                x=side*(.21+.34*j)
                h=2.34-j*.55
                box(gold,x,3.85+h/2,z+end*.039,.052,h,.058)
                box(SUN,x,3.98+h*.57,z+end*.085,.17,.17,.06,pi/4)
    for side in (-1,1):
        for x in (.99,2.32):
            u=x*side
            top=underside(u+.23*side)
            lathe(RED,u,0,4.01,[(.73,.21),(1.12,.17),(top-.2,.158),(top,.23)],10)
            # Join the capital to the underside with a sloping gilded brace.
            for d in (-1,1):
                a=u+.41*d
                spar(BRASS,(u,top-.36,4.01),(a,underside(a)-.095,4.01),.088)
            for y in (.87,1.13,top-.67,top-.34,top-.11):
                lathe(SUN,u,y,4.01,[(0,.199),(.084,.21)],10)
        box(gold,.49*side,2.15,2.91,.94,2.64,.088)
        box(RED,.49*side,2.15,2.97,.8,2.49,.052)
        for j in range(4):
            blossom(.49*side,1.23+.61*j,3.022,.27)
        for z in (-3.12,-1.29,.54,2.05):
            box(BRASS,side*2.68,1.88,z,.14,1.88,1.09)
            box(INK,side*2.77,1.88,z,.08,1.63,.93)
            for k in (-1,0,1):
                box(gold,side*2.84,1.88,z+k*.26,.06,1.6,.054)
        lamp(side*1.66,3.07,4.04,.76)
    # Original lacquer panel of a lotus rising from two bands of water.
    box(INK,0,2.02,-4.15,4.94,2.34,.08)
    box(INK,0,3.29,-4.15,3.36,.21,.08)
    for j in range(2):
        for i in range(32):
            def wave(k):
                return (-2.4+.15*k,1.09+j*.18+.081*sin(k*.84),-4.236)
            spar(JADE if j else SUN,wave(i),wave(i+1),.052)
    for i in range(-4,5):
        t=i*.31
        def petal(h,w):
            return (h*sin(t)+w*cos(t),1.47+h*cos(t)-w*sin(t),-4.32+.016*abs(i))
        for c,k in [(SUN,1),(RED if i%2 else JADE,.79)]:
            pts=[petal(.08,0),petal(.82,.264*k),petal(1.76*k,0),petal(.82,-.264*k)]
            face(c,*[(x,y,z-.02*(1-k)) for x,y,z in pts[::-1]])
    roofs()
    lights=', '.join(f'(kind: Paper, position: ({x},3.07,4.04), size: 0.76, lumens: 83000.)'
                     for x in (-1.66,1.66))
    lower('khan-lotus-hall',.8,'(0.,0.,0.,6.4,4.,8.6),(0.,1.8,0.,8.4,1.6,9.9),'
          '(0.,3.4,0.,5.6,2.5,9.9),(0.,5.9,0.,2.8,2.7,7.)',
          register,'lamps: ['+lights+'], ')


def build(objects,districts,register,place,detail,blocked_rect,tup,groups):
    blocked_rect(X-3.31,Z-4.4,X+3.31,Z+4.4)
    blocked_rect(X-1.46,Z+4.4,X+1.46,Z+5.61)
    districts.insert(0,'(id: "lotus_court", name: "Lotus Court", bounds: (129.,-558.,142.,-545.), entry: (137.,-546.)),')
    rng=Random(447)
    for x in range(-8,5):
        for z in range(-5,8):
            if -3<=x<3 and -4<=z<4:
                continue
            c=rng.choice(['cd9d71','e0b47c','d59d64','dbac75'])
            slab(c,x+.013,z+.013,.974,.974,.008)
    register('khan-court')
    place('khan-court',X,Z)
    detail.rect(129,-558,142,-545,'d6ae71')
    for key,name,model,action,x,z,hint in [
        ('north','Marigolds','marigold-pot','string_garland',131,-555,'Thread the flowers and follow the tiles south to the offering trays.'),
        ('south','Marigolds','marigold-pot','string_garland',131,-550,'A spool of thread rests at the base of the pot.'),
        ('west','Offering Tray','garland-tray','lay_garland',133,-546.8,'Gold petals hold the garland beside the temple steps.'),
        ('east','Offering Tray','garland-tray','lay_garland',141,-546.8,'An empty tray faces the hill stair.')]:
        objects.append(f'(id: "lotus_court_{key}", name: "{name}", prefab: "{model}", position: {tup(x,0,z)}, '
                       f'collision_radius: 1.06, interaction: Some("{action}"), examine: Some("{hint}")),')
        detail.dot(x,z,1,'ffdc57')
    for a,b in [('north','south'),('west','east')]:
        groups.append(f'["lotus_court_{a}", "lotus_court_{b}"],')
