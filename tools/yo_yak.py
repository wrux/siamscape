"""Working square lift nets on the southern road, inspired by Pak Pra."""
from math import cos, sin
from random import Random
from forest import limb
from geometry import box, face, lathe, save, lamp, wood, dark, gold
from bagan import oval
from geography import coast

PIVOT=(1.65,1.85,0.)
LENGTH=6.5
REST=.28
RAISED=.635
SPAN=3.15
DROP=PIVOT[1]+LENGTH*sin(REST)-.09


def pole(a,b,r,c):
    limb(a,b,r,r,c,7)


def platform(ready):
    rng=Random(308)
    px,py,_=PIVOT
    for s in (-1,1):
        z=s*.85
        for x in (.06,px,2.16):
            pole((x,-.38,z),(x,.49,z),.112,dark)
            lathe('d49e58',x,.32,z,[(0,.128),(.108,.128)],8)
        pole((-.48,.13,z),(2.52,.13,z),.095,wood)
        for x in (.54,2.37):
            pole((x,.22,z),(px,py+.18,s*.62),.098,'ab743c')
        for i in range(5):
            lathe('e4be72',px,py-.18+i*.069,s*.64,[(0,.23),(.052,.23)],8)
    for i in range(16):
        x=-.34+.18*i
        box(rng.choice(['ad723f','c78845','b17c4b']),x,.245,0,.172,.093,rng.uniform(1.85,2.05))
        for z in (-.69,.69):
            lathe(dark,x,.29,z,[(0,.021),(.012,.021)],5)
    pole((px,py,-.94),(px,py,.94),.116,dark)
    # Wicker catch basket, rope coils and a pennant visible through the trees.
    lathe('a26635',1.87,.3,.43,[(0,.235),(.43,.31),(.55,.29),(.55,.245),(.14,.2)],12)
    for i in range(6):
        r=.25+.013*i
        lathe('e0ad60',1.87,.33+.098*i,.43,[(0,r),(.036,r)],12)
    for i in range(58):
        def knot(j):
            return (1.87+.26*cos(j*.5),.33+.0026*j,-.37+.25*sin(j*.5))
        pole(knot(i),knot(i+1),.022,'ebcf87')
    pole((.08,.25,-.84),(.08,3.42,-.84),.047,wood)
    pole((.08,2.65,-.84),(.08,2.65,-1.44),.043,dark)
    lamp(.08,2.34,-1.37,.71)
    if ready:
        for j,c in enumerate(['c8371f','ffe091','ce4221']):
            def point(i,k):
                return (.08+i*.32,3.33-.16*k-.054*i,-.84+.08*sin(i*2))
            for i in range(3):
                pts=[point(i,j),point(i+1,j),point(i+1,j+1),point(i,j+1)]
                face(c,*pts)
                face(c,*pts[::-1])
    else:
        box('875044',.12,2.98,-.84,.11,.63,.13)


def lever():
    for z in (-.069,.069):
        limb((-2.42,0,z),(LENGTH,0,0),.093,.059,'c98f4a',8)
    for i in range(16):
        x=-2.29+i*.57
        pole((x-.04,0,0),(x+.04,0,0),.177-.006*i,dark if i%3 else gold)
    pole((-2.4,0,-.44),(-2.4,0,.44),.079,'822d1e')
    for x in (-2.17,-2.02,-1.87):
        pole((x-.056,0,0),(x+.056,0,0),.187,'b63f25')
    save('yo-arm')


def mesh():
    # The mesh and four bowed spars hang from a single brass joint.
    lathe(gold,0,-.23,0,[(0,.12),(.12,.22),(.32,.15)],10)
    for s in (-1,1):
        for t in (-1,1):
            def cane(f):
                return (SPAN*s*f,-.11-(DROP-.95)*f**2.31,SPAN*t*f)
            for j in range(12):
                r=.083-.003*j
                limb(cane(j/12),cane((j+1)/12),r,r-.003,'daab5f',7)
                pole(cane(j/12),cane((j+.15)/12),r+.012,'795831')
            pole(cane(1),(SPAN*s,-DROP+.77,SPAN*t),.043,'714b2a')
    # Broadside and end-on views both show the fine fishing mesh.
    def point(u,v):
        return (SPAN*u,-DROP+.385*(u*u+v*v),SPAN*v)
    for i in range(-11,12):
        u=i/11
        for j in range(-5,5):
            a,b=j/5,(j+1)/5
            for p,q in [(point(u,a),point(u,b)),(point(a,u),point(b,u))]:
                if abs(i)==11:
                    pole(p,q,.039,'d59739')
                else:
                    limb(p,q,.012,.012,'365459' if i%2 else 'e2cf98',4)
    save('yo-mesh')
    for j in range(9):
        x,z=.67*cos(j*2.4),.83*sin(j*2.4)
        y=-DROP+.131+.033*sin(j*5)
        oval('93d1d9',x,y,z,.25,.073,.077,6)
        oval('2e6585',x,y+.04,z,.19,.04,.066,6)
        oval('142c42',x-.158,y+.02,z+.058,.02,.02,.02,5)
        for s in (-1,1):
            pts=[(x+.19,y,z),(x+.345,y+.085*s,z+.035),(x+.345,y,z)]
            face('44749a',*pts)
            face('44749a',*pts[::-1])
    save('yo-catch')


def build(objects,districts,register,tup,groups,detail):
    platform(False)
    save('yo-rest')
    lever()
    mesh()
    platform(True)
    register('yo-yak', 'depleted_model: Some("models/yo-rest.glb"), '
             'hoist: Some((arm: "models/yo-arm.glb", load: "models/yo-mesh.glb", cargo: "models/yo-catch.glb", '
             f'pivot: {tup(*PIVOT)}, length: {LENGTH}, rest: {REST}, raised: {RAISED}, return_seconds: 1.75)), '
             'pick_size: Some((1.2,2.3,1.7)), ')
    districts.insert(0,'(id: "net_cove", name: "Lift Net Cove", bounds: (-129.,421.,-97.,438.), entry: (-120.,429.)),')
    for i,z in enumerate([425,434]):
        x=coast(z)-.9
        objects.append(f'(id: "cove_net_{i}", name: "Yo Yak Lift Net", prefab: "yo-yak", '
                       f'position: {tup(x,0,z)}, collision_radius: 0.73, interaction: Some("catch_anchovy"), '
                       'alternatives: ["borrow_fine_net"], examine: Some("Four bamboo bows lift a square of fine netting. Dry anchovies beside the road.")),')
        cx=x+PIVOT[0]+LENGTH*cos(REST)
        detail.draw.rectangle([detail.xy(cx-SPAN,z-SPAN),detail.xy(cx+SPAN,z+SPAN)],outline='#f4d58b')
        for s in (-1,1):
            detail.draw.line([detail.xy(cx-SPAN,z+s*SPAN),detail.xy(cx+SPAN,z-s*SPAN)],'#b0773d')
        detail.draw.line([detail.xy(x,z),detail.xy(cx,z)],'#59342a',2)
    groups.append('["cove_net_0", "cove_net_1"],')
    objects.append('(id: "cove_rack", name: "Anchovy Drying Rack", prefab: "anchovy-rack", '
                   'position: (-122.,0.,432.), collision_radius: 1.18, interaction: Some("cook_anchovy"), '
                   'examine: Some("Set out anchovies in the sun. The Hat Yai fish market lies south along the road.")),')
