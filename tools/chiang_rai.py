"""Kok valley, city and western hill. Local north points down the Z axis."""
from math import cos, sin, pi
from random import Random
from geometry import box, face, painted_face, lathe, gold, dark, lamp, lower
from terrain import slab, blades
from river_town import channels

X,Z = -128,-640
# Keep a level south bank at the carp decks and moonfin jetties.
BANK=[(-62,-39),(-56,-44),(-45,-46),(-34,-45),(-21,-40),(-5,-37),
      (5,-37),(15,-42),(22,-43),(33,-40),(46,-31),(56,-30),(62,-25),
      (62,-21),(53,-20),(45,-18),(32,-25),(22,-25),(15,-27),(5,-25),
      (-21,-25),(-32,-31),(-45,-32),(-56,-35),(-62,-35)]
HILL=(-40,-17)
RADIUS,TOP,HEIGHT=13,5,6


def chart(draw,xy):
    pts=[xy(X+x,Z+z) for x,z in BANK]
    draw.polygon(pts,'#398692','#679c8a')
    draw.line(pts+[pts[0]],'#adb88a',2)


def river(put,register,detail,blocked_rect,rng):
    chart(detail.draw,detail.xy)
    channels(list(zip(BANK,BANK[1:]+BANK[:1])),X,Z,blocked_rect,rng)
    register('kok-river')
    put('kok-river',0,0)
    put('crossing-12',0,-31)
    detail.rect(X-2,Z-37,X+2,Z-25,'cd9848')
    for x,z in [(-61,-37),(61,-23)]:
        put('talus',x,z,2.3)
        for side in (-1,1):
            put('coral-skerry',x,z+side*5,3.1,rng.random()*6)
    for x,z in [(-53,-35),(-45,-45),(-39,-32),(-31,-43),(-25,-28),
                (-18,-39),(-8,-37),(8,-38),(12,-27),(23,-42),(37,-22),
                (43,-32),(47,-19),(53,-29)]:
        put('reed-bank',x,z,0,rng.random()*pi)
    for x,z in [(-49,-36),(-32,-33),(-22,-37),(-7,-27),(12,-36),(21,-40),(36,-26),(48,-22)]:
        put('lotus',x,z,0,rng.random()*pi,.017)
    put('mill-frame',-10,-36.9,0,-.18)
    put('fruit_canoe',-17,-32,0,1.42)
    put('flower_canoe',9,-31,0,1.7)


def tower(register):
    """Octagonal brick drum, gilt reversed curves and a hanging bell canopy."""
    for j in range(6):
        r=2.94-.16*j
        lathe(['95553c','c37544','ecd58b'][j%3],0,j*.26,0,[(0,r),(.25,r),(.27,r-.06)],8)
    for j in range(3):
        r=2.06-j*.21
        lathe('eab039',0,1.56+j*.58,0,[(0,r),(.14,r+.05),(.23,r-.14),(.46,r-.22),(.6,r)],12)
    lathe('ffd15b',0,3.3,0,[(0,1.65),(.25,1.75),(.52,1.46),(.95,1.29),
        (1.62,1.16),(1.91,.96),(2.16,.61)],20)
    for j in range(9):
        r=.85-.07*j
        lathe('e7a126',0,5.43+j*.33,0,[(0,r),(.11,r+.078),(.34,r-.1)],12)
    lathe('ffda66',0,8.39,0,[(0,.22),(.8,.067),(2.11,.02)],10)
    for j in range(3):
        r=.77-.2*j
        lathe(gold,0,9.02+j*.42,0,[(0,r),(.08,r),(.27,r*.37)],12)
    for i in range(8):
        a=pi*i/4
        x,z=cos(a),sin(a)
        lathe('ac5e25',x*.71,8.78,z*.71,[(0,.067),(.11,.041),(.25,.022)],6)
        lathe('ffe39c',x*2.16,1.31,z*2.16,[(0,.19),(.31,.22),(.48,.09),(.74,.01)],8)
    lower('kok-pagoda',1.33,'(0.,0.,0.,5.6,1.6,5.6),(0.,1.6,0.,3.25,4.,3.25),(0.,5.6,0.,1.2,3.,1.2)',register)


def ascent(put,register,detail,rng):
    # The step centres follow the exact square frustum walked by the server.
    def vertex(d,k,side):
        x,z=d*(k/10-1),d
        for _ in range(side): x,z=z,-x
        return (x,HEIGHT*(RADIUS-d)/(RADIUS-TOP),z)
    def hillside(x,z):
        shade=round(8*sin(.74*x)+6*sin(.75*z+x*.4)+3*sin(2.5*x+z))
        return (100+shade,127+shade,63+shade)
    for side in range(4):
        for j in range(RADIUS-TOP):
            d=RADIUS-j
            for k in range(20):
                painted_face(hillside,vertex(d,k,side),vertex(d,k+1,side),
                             vertex(d-1,k+1,side),vertex(d-1,k,side))
    for _ in range(280):
        x,z=rng.uniform(-13,13),rng.uniform(-13,13)
        d=max(abs(x),abs(z))
        if d<TOP+.3 or (z>0 and abs(x)<2.28): continue
        y=HEIGHT*(RADIUS-d)/(RADIUS-TOP)
        blades(rng,x,y-.07,z,rng.uniform(.4,1.15),['719432','66862e','a7ac56','577839'])
    for s in (-1,1):
        for i in range(21):
            if s<0 or abs(i-10)>4:
                box('943f29',(i-10)*.47,HEIGHT+.13,s*4.94,.45,.35,.21)
            box('943f29',s*4.94,HEIGHT+.13,(i-10)*.47,.21,.35,.45)
    for x in range(-TOP,TOP):
        for z in range(-TOP,TOP):
            slab('ae7447',x,z,1,1,HEIGHT)
            slab(rng.choice(['d89b5d','ce935c','e1a86b']),x,z,.973,.974,HEIGHT+.018)
    for j in range(24):
        y=(j+.5)*HEIGHT/24
        z=RADIUS-(j+.5)/3
        box('cc985d' if j%3 else 'e2ae68',0,y-.08,z,3.62,.36,.343)
        for s in (-1,1):
            box('8f4025',s*1.87,y+.12,z,.28,.83,.34)
            box(gold,s*1.87,y+.57,z,.31,.11,.34)
            if j%5==0:
                lathe('943628',s*1.87,y+.6,z,[(0,.12),(.85,.085)],8)
                lamp(s*1.87,y+1.58,z,.8)
    register('chom-thong')
    u,v=HILL
    put('chom-thong',u,v)
    for r,c in [(13,'486638'),(10,'617c39'),(7,'829b4b'),(5,'c49354')]:
        detail.rect(X+u-r,Z+v-r,X+u+r,Z+v+r,c)
    detail.rect(X+u-2,Z+v+5,X+u+2,Z+v+13,'deac62')
    put('kok-pagoda',u,v-1,2.85,0,HEIGHT)
    for x,z in [(-11,9),(-7,7),(-5,11),(6,10),(10,6),(11,1),(-9,2),
                (-12,-5),(-9,-8),(-4,-11),(4,-9),(10,-10)]:
        y=HEIGHT*(RADIUS-max(abs(x),abs(z)))/(RADIUS-TOP)
        put('tree',u+x,v+z,.69,rng.random()*pi,y-.32)


def standard(register,name,c):
    """Long woven festival banners with a split hem, diamonds and gold fringe."""
    lathe(dark,0,0,0,[(0,.34),(.27,.34),(.42,.13),(5.42,.08)],8)
    lathe(gold,0,5.37,0,[(0,.18),(.22,.14),(.52,.01)],8)
    box('98452d',.58,5.06,0,1.84,.12,.12)
    box(c,.78,3.64,0,1.01,2.75,.06)
    for side in (-1,1):
        box('ffdd8e',.78+.445*side,3.64,0,.042,2.76,.076)
        for j in range(3):
            box('ffe0a0',.78,2.94+j*.69,side*.041,.45,.45,.025,roll=pi/4)
            box('173f45',.78,2.94+j*.69,side*.058,.27,.27,.021,roll=pi/4)
        for j in range(2):
            box(gold,.78,2.38+j*2.41,side*.044,.95,.087,.026)
    for i in range(7):
        h=.47-.07*abs(i-3)
        box(c if i%2 else gold,.36+i*.14,2.27-h/2,0,.104,h,.052)
    lower(name,.5,'(.66,1.9,0.,1.5,3.5,.15)',register)


def build(objects,districts,hills,place,register,detail,blocked_rect,tup):
    rng=Random(1262)
    def put(k,x,z,r=0,yaw=0,y=0):
        place(k,X+x,Z+z,r,yaw,y)
        if k in ('tree','longan','banana-clump','palm'):
            detail.dot(X+x,Z+z,2.4,'476829')
        elif k in ('kok-pagoda','temple','bell_pavilion'):
            detail.dot(X+x,Z+z,4,'ffd36a')
        elif r>=2.8 and k!='coral-skerry':
            detail.rect(X+x-r,Z+z-2,X+x+r,Z+z+2,'864531')

    tower(register)
    standard(register,'kok-vermilion','b73228')
    standard(register,'kok-indigo','29588c')
    river(put,register,detail,blocked_rect,rng)
    u,v=HILL
    hills.append(f'(center: {tup(X+u,Z+v)}, radius: {RADIUS}., summit: {TOP}., height: {HEIGHT}.),')
    ascent(put,register,detail,rng)
    objects.append(f'(id: "summit_bells", name: "Hilltop Shrine", prefab: "chime-shrine", '
                   f'position: {tup(X+u+3.55,HEIGHT,Z+v+2.2)}, yaw: -1., collision_radius: 1.12, '
                   'interaction: Some("offer_inlaid_bell"), examine: Some("A row of bronze hooks overlooks the Kok River. The smiths south of the festival court cast bells to fit.")),')
    objects.append(f'(id: "kok_cart", name: "Rim Kok Cart", prefab: "rice-cart", '
                   f'position: {tup(X+4.7,0,Z-45)}, yaw: -1.4, collision_radius: 1.45, '
                   'interaction: Some("road_supplies"), examine: Some("Rice, tea and bamboo for the road north.")),')
    # Keep a straight run from the southern works to the north bridge. The
    # race posts, tool counter and both fishing banks retain their saved positions.
    tiles=set()
    for l,t,r,b in [(-44,-2,40,2),(-2,-25,2,33),(-2,-53,2,-37),(-14,-6,14,16),
                    (-18,-20,30,-17),(-14,-17,-10,-6),(18,-17,22,13),
                    (2,-16,18,-3),(-42,-4,-38,-2),(-23,15,26,19),
                    (-21,-53,20,-50),(26,-20,30,-17),(-2,29,10,32)]:
        tiles.update((x,z) for x in range(l,r) for z in range(t,b))
        detail.rect(X+l,Z+t,X+r,Z+b,'c79b62')
    for x,z in sorted(tiles):
        edge=(x in (-14,13) and -6<=z<16) or (z in (-6,15) and -14<=x<14)
        c='99462f' if edge else rng.choice(['ad7852','bb885f','bd8456','b87d50'])
        slab(c,x,z,.984,.984,-.01)
    # Rings of glazed tile mark the start court around the drum-run route.
    for j in range(48):
        a,b=j*pi/24,(j+1)*pi/24
        def point(t,r): return (r*cos(t),.014,5.7+r*sin(t))
        for r,w,c in [(4.9,.11,'813d2b'),(5.03,.47,['226c70','efb648','aa3526'][j%3]),(5.52,.11,'813d2b')]:
            face(c,point(a,r),point(b,r),point(b,r+w),point(a,r+w))
    register('kok-court')
    put('kok-court',0,0)
    put('temple',11,-11.5,5.6)
    put('bell_pavilion',-21,-10,2.8)
    for s in (-1,1):
        for j,z in enumerate([-22,-12,-6,23,30]):
            put('kok-vermilion' if j%2 else 'kok-indigo',s*3.7,z,.34,pi if s>0 else 0)
        for z in (-41,-54):
            put('court_lamp',s*3.6,z,.38,-s*pi/2)
    for i,x in enumerate([22,30,37]):
        put('kok-indigo' if i%2 else 'kok-vermilion',-x,3.36,.34,pi/2)
    put('teak_home',-20,-48,4.35,pi)
    put('canal_stilt_house',21,-48,4.35,pi)
    put('rice-bins',7,-42,.86)
    for x,z,yaw in [(-10,-46,pi),(11,-46,pi),
                    (-11,-57,0),(10,-57,0),(-25,9,pi),(-35,10,pi),(-44,10,pi),
                    (28,10,pi),(39,10,pi),(-21,24,pi),(20,25,pi),(-11,32,0)]:
        put('weaver-veranda',x,z,3,yaw)
    for x,z in [(-25,-16),(-22,-4),(-18,15),(-32,5),(-43,17),(-29,18),
                (18,-9),(25,-8),(33,-15),(38,-10),(34,6),(26,23),(16,31),
                (-6,-46),(-15,-42),(-27,-50),(15,-44),(27,-50),(17,-56)]:
        put('longan',x,z,.64,rng.random()*pi)
    for x,z in [(-22,-18),(-35,16),(-47,7),(-14,27),(-7,35),(-18,31),
                (17,-14),(22,-21),(34,-5),(44,-13),(30,17),(32,20),
                (-26,-55),(-15,-54),(15,-54),(27,-45)]:
        put('banana-clump',x,z,.57,rng.random()*pi)
    for key,name,area,entry in [
        ('chom_thong','Doi Chom Thong',(-54,-31,-26,1),(-40,-3)),
        ('kok_bank','Kok River Village',(-26,-60,27,-37),(0,-39)),
    ]:
        l,t,r,b=area
        x,z=entry
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(X+l,Z+t,X+r,Z+b)}, entry: {tup(X+x,Z+z)}),')
