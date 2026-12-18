"""Compressed Lancang basin. North is negative Z. The jetties fix the west bank."""
from math import pi, cos, sin
from random import Random
from geometry import box, lathe, face, painted_face, gold, dark, lamp, lower
from terrain import slab, blades
from river_town import channels

X,Z=-128,-768
BANK=[(-18,-64),(-10,-64),(3,-59),(19,-51),(28,-42),(31,-31),(29,-20),
      (27,-6),(27,6),(29,17),(36,25),(50,32),(58,43),(59,53),(54,62),
      (49,62),(47,54),(42,46),(33,41),(19,34),(12,25),(10,15),(11,6),
      (11,-6),(12,-14),(11,-23),(11,-32),(9,-39),(2,-46),(-9,-52),(-17,-58)]
HILL=(-40,18)
RADIUS,TOP,HEIGHT=17,8,5


def fields(place,detail):
    # These must precede the crop pass so that ripe rice gets usable patches.
    for x,z in [(42,-46),(55,-46),(42,-35),(55,-35),(42,-24),(55,-24),
                (-12,45),(-25,45),(-38,45),(-12,56),(-25,56),(-38,56)]:
        ripe=(x+z)%3!=0
        place('golden-paddy' if ripe else 'green-paddy',X+x,Z+z)
        detail.rect(X+x-6,Z+z-5,X+x+6,Z+z+5,'d5b344' if ripe else '95af47')


def chart(draw,xy):
    pts=[xy(X+x,Z+z) for x,z in BANK]
    draw.polygon(pts,'#317982','#679c8a')
    draw.line(pts+[pts[0]],'#bbc391',2)


def house(register,name,roof,edge):
    """Open undercroft, woven bamboo panels, split staircase and deep hip roof."""
    for x in (-2.48,0,2.48):
        for z in (-2.05,0,2.35):
            box('744020',x,1.05,z,.24,2.3,.24)
            box('92836c',x,.17,z,.4,.44,.4)
            box(dark,x,1.72,z,.31,.26,.31)
    for z in (-2.14,.18,2.41):
        box(dark,0,1.89,z,5.91,.26,.19)
    for i in range(19):
        box(['bf8441','c68c49','ab703c'][i%3],(i-9)*.31,2.08,.23,.303,.14,5.12)
    box('a96d33',0,3.35,-.5,5.1,2.52,3.38)
    # Narrow strips of alternating split cane catch light at the panel seams.
    for s in (-1,1):
        for j in range(12):
            c=['dca75a','c88a42','d89a4c','bd7b36'][j%4]
            box(c,0,2.25+j*.2,-.5+s*1.7,5.1,.178,.04)
            box(c,s*2.56,2.25+j*.2,-.5,.04,.178,3.36)
        for z in (-2.22,1.24,2.45):
            box('65351e',s*2.53,3.42,z,.15,2.76,.16)
        box('452519',s*2.6,3.55,-.48,.08,1.24,1.56)
        for i in range(6):
            box('a85b31',s*2.66,3.05+.2*i,-.48,.13,.116,1.56)
        box(dark,s*2.55,2.94,1.94,.12,.15,1.49)
        box('81442b',s*1.74,2.94,2.54,1.86,.14,.13)
        for i in range(8):
            box('d59c4f',s*(.9+i*.22),2.54,2.54,.084,.84,.084)
        lamp(s*2.05,3.87,2.54,.65)
        box(dark,s*.82,1.15,3.46,.14,.16,3.03,pitch=.82)
    box('55291d',0,3.19,1.26,1.43,2.13,.09)
    for i in range(7):
        box('884729',0,.26+i*.282,4.36-i*.264,1.8,.13,.34)
    # Raised corners on two tiers, a narrow ridge, and overlapping courses.
    def corner(s,t,q):
        return (s*(3.54-q*2.16),4.39+q*2.76+.29*(1-q)**3,t*(3.32-q*3.28))
    for i in range(11):
        a,b=i/11,(i+1)/11
        c=edge if i in (0,5,10) else roof
        for s in (-1,1):
            face(c,corner(-s,s,a),corner(s,s,a),corner(s,s,b),corner(-s,s,b))
            face(c,corner(s,s,a),corner(s,-s,a),corner(s,-s,b),corner(s,s,b))
    for s in (-1,1):
        box(dark,0,4.56,s*3.31,7.23,.22,.17)
        box(dark,s*3.54,4.56,0,.17,.22,6.7)
        box(edge,s*1.63,7.35,0,.135,.99,.13,roll=-s*.62)
    box(edge,0,7.19,0,3.23,.18,.18)
    lower(name,1.96,'(0.,1.8,0.,5.4,2.8,5.),(0.,4.6,0.,6.9,1.5,6.6)',register)


def tea_trays(register):
    """Shallow woven trays on a trestle with leaves in two stages of drying."""
    from ferry_tea import shoot
    for s in (-1,1):
        box('8e5831',0,.88,s*.39,3.48,.16,.13)
        for t in (-1,1):
            box(dark,t*1.29,.49,s*.39,.13,1.08,.13,roll=t*.19)
        x=s*.86
        lathe('bb8144',x,.96,0,[(0,.69),(.16,.8),(.19,.8)],16)
        lathe('dfac5b',x,1.15,0,[(0,.81),(.056,.81)],16)
        lathe('76512e',x,1.208,0,[(0,.72),(.01,.72)],16)
        shades=('769235','c2c244') if s>0 else ('664931','9c6531')
        for i in range(32):
            a=i*2.4
            r=.08*i**.5
            shoot(x+r*cos(a),1.23+.028*sin(i)**2,r*sin(a),a+1,.29,.07,shades)
    register('drying-trays')


def garden(register,put,detail,rng):
    def vertex(r,i,side):
        x,z=r,r*(i/10-1)
        for _ in range(side): x,z=-z,x
        return (x,HEIGHT*(RADIUS-r)/(RADIUS-TOP),z)
    def tint(x,z):
        q=round(8*cos(x*.61)+6*sin(z*.87)+4*sin(x*1.9+z))
        return 85+q,123+q,58+q
    for s in range(4):
        for r in range(TOP+1,RADIUS+1):
            for i in range(20):
                painted_face(tint,vertex(r,i,s),vertex(r-1,i,s),vertex(r-1,i+1,s),vertex(r,i+1,s))
    slab('628537',-TOP,-TOP,2*TOP,2*TOP,HEIGHT)
    for i in range(30):
        x=RADIUS-(i+.5)*.3
        box('bc9052' if i%3 else 'ab733e',x,(i+.5)/6-.065,0,.305,.28,3.64)
        if i%5==0:
            for s in (-1,1):
                lathe('896239',x,i/6,s*1.8,[(0,.13),(.95,.11)],7)
                lathe('d59c54',x,i/6+.95,s*1.8,[(0,.135),(.12,.13)],7)
    for _ in range(320):
        x,z=rng.uniform(-17,17),rng.uniform(-17,17)
        if x>0 and abs(z)<2: continue
        y=min(HEIGHT,HEIGHT*(RADIUS-max(abs(x),abs(z)))/(RADIUS-TOP))
        blades(rng,x,y-.055,z,rng.uniform(.39,.85),['548234','74a745','9dbb49'])
    register('tea-hill')
    x,z=HILL
    put('tea-hill',x,z)
    for r,c in [(17,'486838'),(14,'61843a'),(11,'729147'),(8,'879c45')]:
        detail.rect(X+x-r,Z+z-r,X+x+r,Z+z+r,c)
    detail.rect(X+x+8,Z+z-1.8,X+x+17,Z+z+1.8,'ca9252')
    for u,v in [(-14,-11),(-9,-14),(-2,-12),(7,-13),(14,-10),(11,-4),
                (14,6),(9,12),(2,14),(-7,11),(-14,7),(-12,0)]:
        y=HEIGHT*(RADIUS-max(abs(u),abs(v)))/(RADIUS-TOP)
        put('tree',x+u,z+v,.77,rng.random()*pi,y-.26)


def build(objects,districts,hills,place,register,detail,blocked_rect,tup,groups):
    rng=Random(1461)
    def put(k,x,z,r=0,yaw=0,y=0):
        place(k,X+x,Z+z,r,yaw,y)
        if k in ('tree','banana-clump','small_palm','longan'):
            detail.dot(X+x,Z+z,2.41,'486536')
        elif k in ('chedi','temple'):
            detail.dot(X+x,Z+z,4,'ffd36a')
        elif r>=3: detail.rect(X+x-3,Z+z-2,X+x+3,Z+z+2,'864531')
    def station(key,name,k,x,z,r,action,yaw=0,y=0,extra=''):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{k}", position: {tup(X+x,y,Z+z)}, '
                       f'yaw: {yaw:.3f}, collision_radius: {r}, {extra}interaction: Some("{action}")),')
    tea_trays(register)
    house(register,'dai-tile','804129','c57237')
    house(register,'dai-thatch','b48441','e4b861')
    chart(detail.draw,detail.xy)
    channels(list(zip(BANK,BANK[1:]+BANK[:1])),X,Z,blocked_rect,rng,north_road=False)
    register('lancang')
    put('lancang',0,0)
    put('crossing-16',19,0,0,pi/2)
    detail.rect(X+11,Z-2,X+27,Z+2,'cc9553')
    for x,z in [(51,61),(46,60),(56,60)]: put('talus',x,z,2.15)
    for x,z in [(-6,-51),(6,-43),(12,-17),(11,-8),(11,12),(13,23),(21,34),
                (32,39),(41,45),(55,40),(37,26),(29,16),(27,-10),(29,-19),(30,-35)]:
        put('reed-bank',x,z,0,rng.random()*pi)
    for x,z in [(13,-13),(29,-29),(13,17),(26,33),(41,31),(51,48)]:
        put('lotus',x,z,0,rng.random()*pi,.016)
    put('fruit_canoe',15,9,0,.13)
    put('flower_canoe',23,-10,0,-.27)

    x,z=HILL
    hills.append(f'(center: {tup(X+x,Z+z)}, radius: {RADIUS}., summit: {TOP}., height: {HEIGHT}.),')
    garden(register,put,detail,rng)
    for row,v in enumerate((-5,0,5)):
        ids=[]
        for i,u in enumerate((-5,0,5)):
            if v==0 and u>=0: continue
            key=f'canopy_tea_{row}_{i}'
            ids.append(f'"{key}"')
            station(key,'Shade Tea','tea_bush',x+u,z+v,1.44,'pick_tea',rng.uniform(-.3,.3),HEIGHT)
            detail.dot(X+x+u,Z+z+v,1.45,'3e623b')
        if len(ids)>1: groups.append('['+', '.join(ids)+'],')
    station('garden_kettle','Garden Kettle','tea_stove',x,z,1.6,'brew_tea',pi/2,HEIGHT)
    put('drying-trays',x-4,z-2.55,1.05,0,HEIGHT)
    put('drying-trays',-7,-3.5,1.05,-.3)
    # Leave a continuous aisle from the bridge to the weaving table.
    ids=[]
    for i,(u,v) in enumerate([(35,8),(39,6),(43,9),(36,14),(40,16),(46,15),
                              (44,21),(49,24),(52,19),(56,21),(57,14),(54,10)]):
        key=f'lancang_culm_{i}'
        ids.append(f'"{key}"')
        station(key,'Bamboo','bamboo',u,v,.79,'cut_bamboo',rng.random()*6,
                extra='alternatives: ["borrow_hatchet"], ')
        detail.dot(X+u,Z+v,1.9,'486536')
    groups.append('['+', '.join(ids)+'],')
    station('lancang_table','Village Weaving Table','weaving_table',48,4,1.2,'weave_basket',pi,
            extra='alternatives: ["pair_baskets"], ')
    station('lancang_cart','Bamboo Trader','rice-cart',53,-4,1.45,'road_supplies')
    station('lancang_fisher','Lancang Fisher','fisher',31,-2.7,.5,'sell_basket',1.95)
    put('prawn_trap',28.1,-5,.58,-pi/2)
    put('prawn_trap',28.2,-7,.58,-pi/2)
    put('rice-bins',44,-6,.75,.5)
    tiles=set()
    for l,t,r,b in [(-2,-35,2,40),(-31,-2,11,1),(-8,-7,5,10),(-23,16,-2,20),
                    (-30,-36,-2,-21),(-23,-21,-19,-2),(-23,-4,-11,-2),
                    (-14,1,-10,16),(-12,20,-8,40),(2,-31,5,-22),
                    (27,-2,58,2),(46,-19,50,-2),(47,2,50,4),(-19,36,2,40)]:
        detail.rect(X+l,Z+t,X+r,Z+b,'c6995e')
        tiles.update((u,v) for u in range(l,r) for v in range(t,b))
    for u,v in sorted(tiles):
        c=rng.choice(['b48550','c49559','b28253','c79360'])
        slab(c,u,v,.98,.98,-.009)
    for u,v in [(34,-3),(41,-5),(52,-8),(58,-5),(33,4),(42,4),(52,7),
                (-8,7),(-19,4),(-23,-6),(-17,-8),(-27,-17),(-4,-12),(5,-11)]:
        for _ in range(14):
            a,b=u+rng.uniform(-1.25,1.25),v+rng.uniform(-.74,.74)
            blades(rng,a,-.06,b,rng.uniform(.36,.72),['658733','9fbf43','84a239'])
            if rng.random()<.3:
                lathe('efb140',a,.24,b,[(0,.038),(.088,.102),(.127,.046)],6)
    register('lancang-lanes')
    put('lancang-lanes',0,0)
    for i,(u,v,yaw) in enumerate([(-12,-13,0),(-29,-11,0),(-39,-10,0),(-17,9,pi),
                                 (-18,28,pi),(-46,-27,pi/2),(-38,-37,pi/2),
                                 (37,-9,0),(57,-11,0),(7,22,-pi/2)]):
        put('dai-thatch' if i%3==0 else 'dai-tile',u,v,3.26,yaw)
        # Foot of the stair projects beyond the house foundation.
        a,b=X+u+3.7*sin(yaw),Z+v+3.7*cos(yaw)
        blocked_rect(a-.86,b-.86,a+.86,b+.86)
    put('temple',-23,-29,5.6)
    put('chedi',-11,-30,3.2)
    put('bell_pavilion',-13,-22,2.8)
    for u,v in [(-4,-7),(4,-7),(9,-3),(9,3),(29,-3),(29,3),(-21,15),(-21,21),
                (-15,-5),(-26,-4),(-17,-25),(-17,-34),(-4,22),(4,31),(43,-3),(55,3)]:
        put('court_lamp',u,v,.38,pi/2 if u<0 else -pi/2)
    for u,v in [(-5,-15),(6,-13),(-17,-16),(-25,-18),(-34,-14),(-47,-9),
                (-14,-38),(-4,-42),(-24,-42),(-32,-33),(-54,-24),(-35,-22),
                (-4,28),(9,30),(-15,36),(-16,22),(-7,12),(33,-15),(43,-11),
                (52,-14),(60,5),(32,9),(47,25),(56,30),(4,-38),(-5,-24)]:
        put(rng.choice(['tree','banana-clump','longan','small_palm']),u,v,.72,rng.random()*6)
    for key,name,area,entry in [
        ('shade_garden','Shade Tea Garden',(-58,1,-22,36),(-36,18)),
        ('dai_village','Bamboo Village',(28,-19,61,26),(48,0)),
    ]:
        l,t,r,b=area
        u,v=entry
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(X+l,Z+t,X+r,Z+b)}, entry: {tup(X+u,Z+v)}),')
