"""Ayutthaya in local island coordinates, north at negative Z.

Both the terrain chart and collision strips come from the shore polygons.
Keep the old road axes and the Snakehead Landing waterfront fixed.
"""
from math import cos, hypot, pi, sin
from random import Random
from geometry import box, face, gold, lamp, lathe, lower, wood
from river_town import channels
from terrain import blades, slab

Z = -128
# The mainland bank goes out along both sides of each tributary. The northwest
# bend is the Chao Phraya, the northern reach the Lopburi, the east the Pa Sak.
OUTER = [
    (-55,-57),(-50,-55),(-45,-43),(-40,-37),(-27,-40),(-9,-41),(-5,-43),
    (5,-43),(17,-48),(32,-45),(40,-38),(47,-46),(51,-58),(55,-61),
    (58,-56),(56,-44),(47,-31),(45,-18),(43,-5),(43,5),(48,20),
    (46,30),(51,40),(60,47),(61,54),(57,58),(47,53),(35,42),
    (27,43),(17,43),(6,43),(-6,43),(-19,48),(-34,46),(-47,39),
    (-51,29),(-48,17),(-43,5),(-43,-5),(-47,-15),(-51,-27),(-54,-39),(-59,-52)
]
ISLAND = [
    (-36,-26),(-21,-29),(-5,-31),(5,-31),(17,-36),(30,-34),(36,-26),
    (33,-14),(31,-5),(31,5),(35,20),(32,28),(26,31),(5,31),(-5,31),
    (-18,35),(-30,34),(-37,29),(-36,18),(-31,5),(-31,-5),(-35,-16)
]
LOOPS = (OUTER, ISLAND)
EDGES = [(a,b) for ring in LOOPS for a,b in zip(ring,ring[1:]+ring[:1])]


def chart(draw, xy, wide=False):
    for ring,color in [(OUTER,'#347f8d'), (ISLAND,'#ddc48d' if wide else '#688849')]:
        points = [xy(x,z+Z) for x,z in ring]
        draw.polygon(points,color,'#547963')
        draw.line(points+[points[0]],'#aac18c',2)


def water(detail, blocked_rect, register, place):
    rng = Random(1531)
    chart(detail.draw,detail.xy)
    channels(EDGES,0,Z,blocked_rect,rng)
    register('island-rivers')
    place('island-rivers',0,Z)
    for sign in [-1,1]:
        place('crossing-12',0,Z+37*sign)
        place('crossing-12',37*sign,Z,0,pi/2)
        detail.rect(-2,Z+37*sign-6,2,Z+37*sign+6,'cd9848')
        detail.rect(37*sign-6,Z-2,37*sign+6,Z+2,'cd9848')

    for (x,t),(u,b) in EDGES:
        length = hypot(u-x,b-t)
        for i in range(int(length/5)):
            f = (i+.5)*5/length
            a,z = x+(u-x)*f,t+(b-t)*f
            if min(abs(a),abs(z))<5 or (15<a<29 and z>28): continue
            if rng.random()<.6:
                place('reed-bank',a,Z+z,0,rng.random()*pi)
            else:
                place('lotus',a,Z+z,0,rng.random()*pi,.019)


def royal_chedi(register):
    """Weathered lime plaster, tiered brick foot, four porches and ringed spire."""
    rng = Random(1492)
    brick = ['ab5736','84452f','99462b','bb6b45','ca7648']
    for i in range(4):
        w = 7.4-i*.33
        box('6c4330',0,.136+i*.32,0,w,.33,w)
        for j in range(12):
            a = (j-5.5)*w/12
            for s in [-1,1]:
                box(rng.choice(brick),a,.14+i*.32,s*w/2,w/12-.013,.27,.09)
                box(rng.choice(brick),s*w/2,.14+i*.32,a,.09,.27,w/12-.013)
    for i in range(3):
        y,r = 1.25+i*.51,3.19-i*.22
        lathe('b0a08a',0,y,0,[(0,r),(.17,r),(.25,r-.22),(.44,r-.22),(.54,r-.03)],16)
        lathe('ead4ae',0,y+.48,0,[(0,r),(.11,r)],16)
    # Profile samples give the bell its flared lip and a short cylindrical neck.
    lathe('ddd0b2',0,2.8,0,[(0,2.65),(.24,2.73),(.4,2.43),(.67,2.14),
          (1.,1.94),(1.54,1.78),(2.25,1.64),(2.84,1.43),(3.34,1.1),(3.7,.83)],24)
    for i in range(4):
        a = i*pi/2
        def part(c,d,y,w,h,depth):
            box(c,round(sin(a),3)*d,y,round(cos(a),3)*d,
                depth if i%2 else w,h,w if i%2 else depth)
        part('d1b491',2.57,2.65,1.62,2.73,.93)
        part('6c4034',3.05,2.35,.9,2.2,.05)
        part('372927',3.08,2.32,.59,2.01,.06)
        for j in range(7):
            part('eddbb0' if j%2==0 else 'ae8865',2.48,3.51+.21*j,2.05-.28*j,.22,1.49)
    for y,w,h,c in [(6.5,2.1,.26,'9e7352'),(6.75,2.28,.24,'e5c99a'),(7,1.83,.31,'b59268')]:
        box(c,0,y,0,w,h,w)
    for j in range(12):
        a=j*pi/6
        lathe('dec6a3',.74*cos(a),7.1,.74*sin(a),[(0,.11),(.84,.095)],6)
    for j in range(13):
        r = 1.14-.077*j
        lathe('d8c8ab' if j<9 else 'cda258',0,7.88+j*.287,0,
              [(0,r-.04),(.056,r+.055),(.15,r),(.29,r-.13)],16)
    lathe(gold,0,11.6,0,[(0,.17),(.32,.13),(.52,.23),(.81,.09),(1.88,.013)],10)
    lower('royal-bell',1.28,'(0.,0.,0.,7.,3.,7.),(0.,3.,0.,4.,4.,4.),(0.,7.,0.,2.,6.,2.)',register)


def brickwork(register):
    rng = Random(1767)
    tones = ['a35234','c07248','b45e3e','92472d','a25a42','bb7549']
    # Uneven remnants of fired-brick galleries, with a broken stepped profile.
    for j in range(10):
        n = [8,7,5,4,5,4,3,2,3,1][j]
        for i in range(n):
            box(rng.choice(tones),.64*(j-4.5),.119+i*.248,0,.626,.229,.82)
        if j%3:
            box('787339',.64*(j-4.5),n*.248,0,.625,.071,.79)
    register('broken-gallery')
    # Offset radial brick joints between courses. A darker recessed core
    # keeps mortar visible without gaps all the way through the columns.
    for i in range(12):
        y = .305*i
        lathe('6b3e32',0,y,0,[(0,.635),(.306,.635)],12)
        for j in range(12):
            a = (j+i*.5)*pi/6
            def pt(offset,h,r):
                return (r*sin(a+offset), y+h, r*cos(a+offset))
            c = rng.choice(tones)
            left,right = -.245,.245
            face(c,pt(left,.015,.697),pt(right,.015,.697),
                 pt(right,.292,.697),pt(left,.292,.697))
            face(c,pt(left,.292,.697),pt(right,.292,.697),
                 pt(right,.292,.6),pt(left,.292,.6))
    for y,r in [(0,.87),(.29,.78),(2.96,.74),(3.4,.82)]:
        lathe('c58b5e',0,y,0,[(0,r),(.08,r),(.16,r-.1),(.29,r-.1)],8)
    lathe('728040',0,3.59,0,[(0,.67),(.09,.61),(.18,.25)],8)
    lower('ruin-column',.95,'(0.,0.,0.,1.4,3.8,1.4)',register)
    # Reclaimed paving between two rows of columns.
    for i in range(13):
        for j in range(10):
            if rng.random()<.14: continue
            slab(rng.choice(['96492f','be7950','9e5539','c47c55']),i-6.5,j-5,.967,.967,-.004)
    register('ruin-floor')


def pavilion(register):
    """A woven awning over folded bolts, with an open front and two lanterns."""
    for s in (-1,1):
        for t in (-1,1):
            box(wood,s*2.35,1.53,t*1.2,.16,3.2,.16)
            box('dba456',s*2.35,1.38,t*1.2,.23,.13,.23)
        lamp(s*1.98,2.44,1.5,.69)
        for j in range(25):
            x = (j-12)*.216
            c = ['183e46','246169','297677','edb761','f7dda8'][j%5]
            box(c,x,3.38,.86*s,.218,.102,1.94,pitch=.44*s)
            box(c,x,2.81,1.74*s,.218,.4,.068)
            box('e4ae55',x,2.67,1.74*s,.218,.07,.079)
    box('c49054',0,3.83,0,5.52,.12,.19)
    for i in range(11):
        box('915438',0,.36,-1.19+i*.226,5.08,.2,.21)
    for i,c in enumerate(['b43430','425c91','da913d','538684','8e3341','49304e','c6654a']):
        x=(i-3)*.665
        for j in range(4):
            box(c,x,.54+j*.186,-.56,.62,.169,1.05)
            box('f7c572',x,.54+j*.186,-.11,.63,.174,.074)
        box(c,x,1.98,-1.21,.61,1.26,.042)
        for k in [-1,1]:
            box('ecc480',x,2+k*.46,-1.17,.61,.12,.056)
    lights=','.join(f'(kind: Paper, position: ({s*1.98},2.44,1.5), size: 0.69, lumens: 38000.)' for s in [-1,1])
    lower('cloth-pavilion',1.31,'(0.,1.,0.,5.4,2.8,3.4)',register,f'lamps: [{lights}], ')


def grounds(register, place, detail):
    rng = Random(309)
    # Keep two broad axes between the four landing bridges.
    for i in range(-31,31):
        for j in range(4):
            color = rng.choice(['b87d50','cc935c','b97848','ce9c6b'])
            slab(color,i,j-2,.985,.981,-.01)
            if abs(i+.5)>2:
                slab(color,j-2,i,.982,.983,-.011)
    for x,z,w,h in [(-32,-24,26,11),(-7,-22,14,3),(-21,-14,3,14),
                    (14,-14,3,15),(19,-12,3,24),(-8,13,16,18)]:
        detail.rect(x,Z+z,x+w,Z+z+h,'b28758')
        for i in range(w):
            for j in range(h):
                if (abs(x+i+.5)<2 or abs(z+j+.5)<2): continue
                slab(rng.choice(['c89d67','d4a165','cb9356','ca925c']),x+i,z+j,.96,.96,-.021)
    # Exposed earth between the pavers, softened by grass spilling over
    # the edges. The centre line stays clear for clicks and dropped items.
    for x,z,w,h in [(-26,-13,15,10),(10,5,17,13),(-26,7,16,17)]:
        detail.rect(x,Z+z,x+w,Z+z+h,'a58f58')
        for i in range(w):
            for j in range(h):
                if rng.random()<.17 or (i in (0,w-1) and rng.random()<.4): continue
                slab(rng.choice(['957041','b48e58','ad804e','bd8d54']),
                     x+i,z+j,.954,.965,-.032)
    for x,z in [(-25,-10),(-13,-9),(-8,-17),(-29,-15),(-30,-22),
                (-15,-25),(24,-12),(23,-17),(13,-6),(18,-17),(-28,24),
                (-22,17),(26,19),(9,18),(-11,9),(11,6),(-8,-6),(21,23)]:
        for j in range(23):
            u,v = x+rng.uniform(-2.4,2.4),z+rng.uniform(-1.8,1.8)
            blades(rng,u,-.064,v,rng.uniform(.22,.63),['7e923b','568143','a6a348','698235'])
            if j%4==0 and z<0:
                box(rng.choice(['884129','b35c38','b06f48']),u,.032,v,
                    rng.uniform(.19,.5),.165,.24,roll=rng.uniform(-.19,.19))
            if j%3==0 and z>0:
                lathe('de922c',u,.23,v,[(0,.046),(.09,.115),(.14,.072)],5)
    for s in [-1,1]:
        for i in range(-29,30):
            if abs(i)<3: continue
            slab('8e4933',i,s*2.23-.19,.97,.38,-.014)
            slab('8e4933',s*2.23-.19,i,.38,.97,-.014)
    register('island-lanes')
    place('island-lanes',0,Z)
    detail.road(0,Z-31,0,Z+31)
    detail.road(-31,Z,31,Z)


def build(objects,districts,place,register,detail,blocked_rect,tup):
    water(detail,blocked_rect,register,place)
    grounds(register,place,detail)
    royal_chedi(register)
    brickwork(register)
    pavilion(register)

    def landmark(kind,x,z,r,yaw=0):
        place(kind,x,Z+z,r,yaw)
        if kind in ('royal-bell','brick-prang','chedi'):
            detail.dot(x,Z+z,4,'ffd36a')
        elif kind in ('tree','palm','small_palm','banana-clump'):
            detail.dot(x,Z+z,2.7,'385736')
        elif r>1.5:
            detail.rect(x-r,Z+z-r*.72,x+r,Z+z+r*.72,'945a32')

    # Courtyard in the northwest of the island. Leave the two passages
    # between the three bases open for players walking north.
    for x in (-27,-18,-9):
        landmark('royal-bell',x,-19,3.84)
    for x in (-29,-19,-9):
        place('broken-gallery',x,Z-25,0,pi if x==-19 else 0)
        blocked_rect(x-3.2,Z-25.45,x+3.2,Z-24.55)
        detail.rect(x-3,Z-25.4,x+3,Z-24.6,'923926')
    for x in (-25,-12):
        for z in (-12,-8,-4):
            landmark('ruin-column',x,z,.76)
    for x,z in [(-28,-5),(-9,-7),(-24,-14),(-12,-14)]:
        landmark('court_lamp',x,z,.42,pi/2)
    # Stepped sanctuary above the river. Its ruined column hall extends south.
    landmark('brick-prang',15,-23,4.7)
    place('ruin-floor',15,Z-12)
    for x in (10,20):
        for z in (-16,-12,-8):
            landmark('ruin-column',x,z,.77)
    for x,z,yaw in [(26,-20,pi/2),(26,-11,pi/2),(9,-29,0),(22,-29,pi)]:
        place('broken-gallery',x,Z+z,0,yaw)
        w,h = (.46,3.2) if yaw==pi/2 else (3.2,.46)
        blocked_rect(x-w,Z+z-h,x+w,Z+z+h)
        detail.rect(x-w,Z+z-h,x+w,Z+z+h,'923926')

    for x,z,yaw in [(-28,11,pi/2),(-28,21,pi/2),(-17,26,pi),
                    (25,23,pi),(14,24,pi),(54,12,-pi/2),(56,24,-pi/2),
                    (-55,10,pi/2),(-55,-7,pi/2),(17,-55,pi)]:
        landmark('weaver-veranda',x,z,2.97,yaw)
    landmark('chedi',-16,12,3.2)
    for x,z,yaw in [(14,7,0),(22,7,0),(28,14,-pi/2),(-13,19,pi/2)]:
        landmark('cloth-pavilion',x,z,2.19,yaw)
    for x,z in [(11,9),(25,9),(25,17),(12,20),(-12,25),(-23,24)]:
        landmark('court_lamp',x,z,.38,pi/2)
    objects.append(f'(id: "island_draper", name: "Manee the Draper", prefab: "merchant", position: {tup(14,0,Z+10.3)}, yaw: 0.0, collision_radius: 0.5, interaction: Some("trade_island_silk"), examine: Some("Her stall carries both plain skeins and the blue silk dyed at the landing.")),')
    for x,z,yaw in [(-21,40,-1.24),(13,36,1.41),(41,17,.36),(-40,17,-.46),
                    (15,-42,1.4),(-42,-24,.41),(39,-13,-.11)]:
        place('flower_canoe' if x<0 else 'fruit_canoe',x,Z+z,0,yaw)

    for i,(x,z) in enumerate([
            (-30,-11),(-31,-15),(-23,-7),(-7,-25),(-20,-27),(-9,-11),
            (7,-27),(14,-31),(30,-23),(27,-5),(28,7),(31,21),
            (-30,28),(-13,30),(-22,18),(-9,11),(-24,6),(-19,6),
            (11,17),(29,19),(19,26),(9,27),(18,5),(-10,28),
            (-56,24),(-51,15),(-53,-11),(-56,-22),(48,5),(55,18),(57,31),
            (8,-50),(25,-52),(36,-47),(-16,-46),(-22,-47),
            (-60,-29),(-57,-26),(-60,-19),(-50,-10),(-60,13),(-53,23),
            (-55,33),(-50,40),(-45,44),(-42,48),(-40,45),(-36,49),(-33,53),
            (51,-23),(56,-20),(54,-12),(50,-9),(49,-6),(51,7),(56,8),(54,29),
            (53,35),(57,39),(52,36),(32,53),(26,51),(27,48),(16,48),(13,51),
            (-27,52),(-21,51),(-9,47),(34,49),(40,53)]):
        landmark(['tree','banana-clump','palm','small_palm'][i%4],x,z,.65,i*2.4)
    for key,name,bounds,entry in [
        ('royal_court','Royal Chedi Court',(-34,-155,-6,-131),(-19.5,-133)),
        ('cloth_quay','Cloth Quay',(8,-125,32,-107),(15,-114)),
    ]:
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(*bounds)}, entry: {tup(*entry)}),')
