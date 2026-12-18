"""Phrae-inspired teak crossroads and the clay pillars to its northeast."""
from math import cos, sin, pi
from random import Random
import re
from geometry import box, lathe, face, lower, lamp, dark, wood, foliage
from terrain import slab, blades
from bagan import oval

ROSE='cf6260'
PINK='ef9489'
TRIM='ffdeb0'
SLATE='273e45'


def villa(register):
    # Two storeys of pink clapboards. The middle bay projects over the steps.
    box('87524a',0,.38,0,13,.82,6.6)
    for j in range(4):
        box('bd8267',0,.09+j*.18,4.88-.4*j,4.4,.20,.48)
    for floor in [0,1]:
        h=.82+floor*3
        for j in range(10):
            box(PINK if j%2 else 'e58980',0,h+.15+j*.3,0,12.74,.302,6.28)
        for side in [-1,1]:
            for x in [-5,-2.94,0,2.94,5]:
                door=x==0 and side==1
                y=h+(1.17 if door else 1.48)
                height=2.36 if door else 1.73
                z=side*3.17
                box(ROSE,x,y,z,1.54,height+.25,.16)
                box(SLATE,x,y,z+side*.09,1.19,height,.13)
                box(TRIM,x,h+2.5,z,1.66,.15,.37)
                for s in (-1,1):
                    box('834038',x+s*.47,y,z+side*.2,.36,height,.09)
                    for j in range(6):
                        box('bd6450',x+s*.47,y+height*(j-2.5)/6,z+side*.26,.33,.077,.07)
                box(TRIM,x,y,z+side*.17,.05,height,.06)
            for z in [-1.65,0,1.65]:
                box(ROSE,side*6.4,h+1.51,z,.18,1.94,1.32)
                box(SLATE,side*6.5,h+1.51,z,.08,1.65,1.03)
                for i in (-1,0,1):
                    box('ac5643',side*6.56,h+1.51,z+i*.34,.07,1.69,.074)
            box(ROSE,0,h,0,13.24,.22,6.74)
            box(TRIM,0,h+.13,side*3.34,13.29,.10,.12)
            box(ROSE,0,h,side*4.02,4.45,.24,1.79)
            for x in [-6.27,-2.06,2.06,6.27]:
                z=side*(4.79 if abs(x)<3 else 3.31)
                box('a84c45',x,h+1.44,z,.25,3.13,.25)
                for y in [.23,2.54,2.71]:
                    box(TRIM,x,h+y,z,.37,.105,.37)
            if floor:
                for j in range(17):
                    x=(j-8)*.244
                    box(TRIM,x,h+.54,side*4.84,.086,1.04,.10)
                    box(PINK,x,h+.54,side*4.84,.19,.19,.15,pi/4)
                box(ROSE,0,h+1.1,side*4.84,4.45,.14,.19)
        for j in range(13):
            x=(j-6)*.311
            box(TRIM,x,h+2.68,4.81,.24,.24,.10,pi/4)
            box('b14c41',x,h+2.68,4.88,.1,.1,.065,pi/4)
    for s in (-1,1):
        # Tile courses on the long roof and the two smaller transverse gables.
        for i in range(12):
            box('863832' if i%2 else 'a94735',0,9.05-i*.19,s*(.17+i*.34),14.27,.19,.48,pitch=s*.51)
        for i in range(11):
            box('9f3932' if i%2 else 'bd5043',s*(.12+i*.248),9.48-i*.219,0,.46,.16,10.87,-s*.73)
        for i in range(10):
            box(PINK if i%2 else ROSE,0,6.92+i*.24,s*5.14,5.24-.526*i,.25,.16)
        box(TRIM,s*1.36,8.32,5.44,3.94,.19,.18,-s*.73)
        for j in range(9):
            x=s*(.18+.31*j)
            box(TRIM,x,9.19-abs(x)*.89,5.44,.22,.31,.12,pi/4)
        for i in range(17):
            x=(i-8)*.295
            box(TRIM,x,6.86,s*5.26,.196,.33,.12,pi/4)
        for i in range(9):
            box(ROSE,s*6.38,6.92+.23*i,0,.14,.24,7.4-.82*i)
        for i in range(13):
            x=s*(2.88+i*.332)
            box(TRIM,x,6.7,4.014,.23,.36,.12,pi/4)
        lamp(s*1.69,2.84,4.92,.78)
        for j in range(2):
            box(ROSE,s*2.08,5.02,3.72+j*.53,.14,.13,1.16)
    box('652d29',0,9.18,0,14.5,.23,.29)
    box('843635',0,9.62,0,.31,.25,11.1)
    for i in range(8):
        a=i*pi/4
        box(TRIM,.398*cos(a),7.92+.398*sin(a),5.31,.47,.13,.11,a)
    oval(ROSE,0,7.92,5.32,.25,.25,.1,8)
    lower('rose-teak-house',1.08,'(0.,0.,0.,13.,7.6,6.6),(0.,0.,4.,4.6,8.9,2.35)',register)


def pillar(register,key,h,r,seed):
    # Uneven flutes taper into a thin waist under a heavy iron-coloured cap.
    rng=Random(seed)
    count=28
    outline=[(1 if i%2 else .76)*rng.uniform(.87,1.12) for i in range(count)]
    cap=[rng.uniform(.87,1.14) for _ in range(count)]
    waist={'ochre-needle':.51,'ochre-mesa':.82,'ochre-fin':.74}[key]
    overhang={'ochre-needle':.92,'ochre-mesa':1.08,'ochre-fin':.65}[key]
    for j in range(17):
        a=j*2*pi/17
        oval(rng.choice(['b77d51','c99668','a3684b']),r*cos(a),.08,r*sin(a),.41,.26,.4,5)
        if j%2:
            blades(rng,r*1.31*cos(a),-.04,r*1.31*sin(a),.46,['88743b','c7ac52','728243'])
    last=None
    for level,w,c in [(-.03,1.31,'b67447'),(.1,1.09,'c38853'),(.27,.94,'d99d5c'),
                      (.32,.89,'bb7042'),(.57,waist+.1,'db9657'),(.73,waist,'ecb372'),
                      (.775,waist+.1,'9d5338'),(.79,overhang*.97,'ba6542'),(.84,overhang,'e59d5e'),
                      (.89,overhang*1.04,'9f5336'),(.96,overhang*.95,'ae643e'),(1,overhang*.85,'cd8242')]:
        ring=[]
        for j,v in enumerate(outline):
            a=j*2*pi/count
            b=w*r*(cap[j] if level>.78 else v)
            y=h*level+.073*sin(a*3+level)+.24*level*cos(a)
            ring.append((b*cos(a)+.36*level,y,b*sin(a)))
        if last:
            for j in range(count):
                face(c,last[j-1],ring[j-1],ring[j],last[j])
        last=ring
    for j in range(count):
        face('d49a59',last[j],last[j-1],(.36,h+.07,0))
    lower(key,h*.2,f'(0.,0.,0.,{r*1.65},{h},{r*1.65})',register)


def build(objects,districts,place,register,detail,blocked_rect,tup,groups):
    rng=Random(147)
    # Clear only background vegetation from the new foundations and forest.
    def displaced(x,z):
        return (-153<x<-134 and -533<z<-516 or -157<x<-133 and -508<z<-483
                or -111<x<-85 and -543<z<-517)
    def keep(row):
        m=re.search(r'prefab: "(?:tree|banana-clump|wild-verge(?:-[a-z]+)?)", position: \(([^,]+),[^,]+,([^)]+)\)',row)
        return not m or not displaced(float(m[1]),float(m[2]))
    objects[:]=[row for row in objects if keep(row)]
    villa(register)
    place('rose-teak-house',-143,-526)
    blocked_rect(-149.53,-529.4,-136.47,-522.6)
    blocked_rect(-145.3,-522.6,-140.7,-520.8)
    detail.rect(-150,-530,-136,-522,'864531')
    detail.rect(-145,-527,-141,-521,'ed9485')
    for s in (-1,1):
        place('court_lamp',-143+3.53*s,-520,.27)
    for x,z in [(-159,-535),(-159,-524),(-159,-500),(-117,-501)]:
        place('weaver-veranda',x,z,3.58,pi/2 if x<-128 else -pi/2)
        detail.rect(x-3,z-3,x+3,z+3,'864531')
    for x,z in [(-151,-521),(-135,-522),(-150,-531),(-136,-531)]:
        place('tree',x,z,.57,rng.random()*pi)
        detail.dot(x,z,2.4,'385736')
    # A pink gravel yard, brick walk to the steps and clipped flowering hedges.
    slab('c69068',-8,-5,16,10,-.047)
    for j in range(10):
        for i in range(-2,3):
            slab(rng.choice(['e9bf94','d99872','dda77d']),i*.61-.3,-5+j*.90,.584,.86,-.031)
    for s in [-1,1]:
        for j in range(10):
            x=s*(2.43+j*.57)
            foliage(rng,x,.38,-2.14,.51,'46743b',6)
            for k in range(4):
                oval('ffbd73' if k%2 else 'fb7876',x+rng.uniform(-.23,.23),.72,-2.14+rng.uniform(-.23,.23),.09,.086,.084,5)
    register('rose-court')
    place('rose-court',-143,-518)
    ids=[]
    for i,(x,z) in enumerate([(-143,-504),(-138,-501),(-149,-505),(-153,-500),
                              (-146,-498),(-140,-495),(-134,-495),(-151,-493),
                              (-144,-490),(-137,-488),(-153,-486),(-148,-484)]):
        key=f'phrae_teak_{i}'
        ids.append('"'+key+'"')
        objects.append(f'(id: "{key}", name: "Golden Teak", prefab: "grove-teak", position: {tup(x,0,z)}, '
                       f'yaw: {i*.78:.2f}, collision_radius: 0.84, interaction: Some("gather_teak"), '
                       'alternatives: ["borrow_hatchet"], examine: Some("Take a log to the table by the pink house.")),')
        detail.dot(x,z,2.43,'385736')
    groups.append('['+', '.join(ids)+'],')
    objects.append('(id: "phrae_bench", name: "Teak Carving Table", prefab: "carving-table", '
                   'position: (-138.,0.,-517.), yaw: -0.3, collision_radius: 1.24, interaction: Some("carve_elephant"), '
                   'examine: Some("Follow the east road and turn north between the clay towers to offer your carving.")),')
    for key,h,r in [('ochre-needle',8.2,1.69),('ochre-mesa',5.6,2.35),('ochre-fin',3.4,1.16)]:
        pillar(register,key,h,r,int(h*100))
    # The gaps between outcrops lead to a quiet shrine beneath the northern rim.
    for i,(x,z) in enumerate([(-104,-522),(-92,-525),(-106,-519),(-90,-533),
                              (-104,-531),(-103,-527),(-104,-537),(-92,-539),
                              (-95,-519),(-100,-539),(-87,-530),(-97,-541)]):
        place(['ochre-needle','ochre-mesa','ochre-fin'][i%3],x,z,[1.87,2.55,1.29][i%3],i*1.9)
        u,v=detail.xy(x,z)
        detail.draw.ellipse((u-4,v-4,u+4,v+4),'#b26436','#f6bd65')
    # A ragged apron around the outcrops and a footpath that narrows at the road.
    def rim(j,ring):
        a=j*pi/24
        r=13.1-ring*1.46+sin(a*7)*.8+.54*sin(a*11+ring*.2)
        return (r*cos(a),-.048,r*sin(a))
    for ring,c in enumerate(['998549','b89051','d99c57','e4ad69']):
        for j in range(48):
            face(c,rim(j,ring),rim(j,ring+1),rim(j+1,ring+1),rim(j+1,ring))
    for j in range(48):
        face('ecc083',(0,-.048,0),rim(j+1,4),rim(j,4))
        x,_,z=rim(j,0)
        if abs(x)>2.5:
            for k in range(5):
                blades(rng,x+rng.uniform(-1,1),-.045,z+rng.uniform(-1,1),
                       rng.uniform(.25,.68),['b49748','899247','918046'])
    def edge(i,s):
        return (.49*sin(i*.52)+s*(1.07+.24*sin(i*1.7+s)), -.033, 7+i*.65)
    for i in range(12):
        face('dfa661',edge(i,-1),edge(i+1,-1),edge(i+1,1),edge(i,1))
        x,_,z=edge(i,(-1)**i)
        blades(rng,x,-.04,z,.47,['a59a41','728243'])
    for i in range(110):
        a=rng.random()*2*pi
        r=rng.uniform(3,11)
        oval(rng.choice(['b17548','cf9257','eac590']),r*cos(a),-.023,r*sin(a),.17,.081,.11,5)
    register('ochre-basin')
    place('ochre-basin',-98,-529)
    detail.draw.line([detail.xy(-98,-515),detail.xy(-98,-536)],fill='#dea662',width=5)
    objects.append('(id: "phrae_shrine", name: "Pillar Shrine", prefab: "grove-shrine", '
                   'position: (-98.,0.,-535.), yaw: 0., collision_radius: 1.37, interaction: Some("offer_elephant"), '
                   'examine: Some("Woodcarvers leave tiny elephants in the shade of the pillars.")),')
    detail.dot(-98,-535,3,'ffd36a')
    districts.insert(0,'(id: "phrae", name: "Phrae Crossroads", bounds: (-165.,-546.,-82.,-480.), entry: (-143.,-512.)),')
