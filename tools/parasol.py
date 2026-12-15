"""Chiang Mai's south gate parasol lane. Coordinates are local to the city centre."""
from math import cos, sin, pi
from PIL import Image, ImageDraw
from geometry import OUT, box, dark, face, gold, lamp, lathe, save, save_with_cutaway, wood

VERMILION = ('c62326','ec4430','7e1725')
INDIGO = ('324795','4378ae','233360')
JADE = ('148a77','23b393','155749')
SAFFRON = ('ee8a1b','ffbf26','9a4115')
IVORY = 'fff1bb'


def canopy(x, y, z, radius, palette, tilt=0):
    """Folded paper above radial ribs, with a painted petal on every second panel."""
    step = pi / 8
    def point(i, r, lift=0):
        u, v = r*cos(i*step), r*sin(i*step)
        h = .41 - .19*r - .22*r*r + lift
        return x+u*radius, y+(h*cos(tilt)-v*sin(tilt))*radius, z+(h*sin(tilt)+v*cos(tilt))*radius

    def panel(c, *pts):
        face(c, *pts)
        face(c, *reversed(pts))

    for i in range(16):
        for a,b,c in [(0,.17,gold),(.17,.53,palette[i%2]),(.53,.89,palette[i%2]),
                      (.89,.93,IVORY),(.93,1,palette[2])]:
            panel(c,point(i,a),point(i+1,a),point(i+1,b),point(i,b))
            panel('ac713a',point(i-.04,a,-.012),point(i+.04,a,-.012),
                  point(i+.04,b,-.012),point(i-.04,b,-.012))
        if i%2==0:
            m=i+.5
            panel(IVORY,point(m,.44,.026),point(m-.29,.68,.021),
                  point(m,.84,.02),point(m+.29,.68,.021))
            panel(palette[2],point(m,.56,.039),point(m-.14,.68,.034),
                  point(m,.76,.033),point(m+.14,.68,.034))
        else:
            panel(gold,point(i+.5,.65,.019),point(i+.33,.74,.019),
                  point(i+.5,.82,.019),point(i+.67,.74,.019))
    cx,cy,cz=point(0,0)
    lathe(gold,cx,cy,cz,[(-.035,.093),(.039,.083),(.15,.031)],8)


def gateway():
    for side in (-1,1):
        x=side*3.6
        lathe(wood,x,0,0,[(0,.27),(.51,.22),(.52,.14),(4.05,.13)])
        for h in (.48,.72,3.53,3.92):
            lathe(gold,x,h,0,[(0,.18),(.072,.18)])
        box(dark,x*.84,3.17,0,.112,1.55,.112,roll=side*.76)
        lamp(side*2.95,2.68,.15,.81)
    box('612720',0,3.78,0,7.91,.17,.18)
    for i,c in enumerate([INDIGO,SAFFRON,VERMILION,JADE,INDIGO]):
        x=(i-2)*1.43
        y=3.71-abs(i-2)*.19
        box(gold,x,(y+3.82)*.5,0,.055,3.82-y,.055)
        canopy(x,y,0,.88,c,(-1)**i*.18)
    save_with_cutaway('parasol-gateway',1.25)


def bench():
    for s in (-1,1):
        for t in (-1,1):
            box(wood,s*1.15,.53,t*.52,.145,1.06,.145)
        box(dark,0,.86,s*.51,2.62,.24,.15)
        box(gold,0,.94,s*.51,2.67,.043,.16)
    box('ad6133',0,1.04,0,2.82,.14,1.45)
    for i,c in enumerate([IVORY,'ca3430',IVORY]):
        box(c,-.74,1.15+.024*i,-.12,1.09,.023,.83)
    for i,c in enumerate([JADE[0],VERMILION[0],SAFFRON[0]]):
        x=-1.06+.36*i
        lathe(dark,x,1.11,.47,[(0,.11),(.15,.15),(.21,.14)])
        lathe(c,x,1.32,.47,[(0,.12),(.023,.119)])
    lathe(wood,.67,1.11,-.13,[(0,.055),(.79,.055)])
    canopy(.67,1.62,-.06,.79,VERMILION,.59)
    save('parasol-bench')


def stands():
    for active in [False,True]:
        lathe('84442b',0,0,0,[(0,.58),(.15,.59),(.31,.42),(.36,.26),(1.12,.14)],12)
        for h,r in [(.16,.56),(.34,.32),(1.08,.19)]:
            lathe(gold,0,h,0,[(0,r),(.061,r)],12)
        lathe(dark,0,1.14,0,[(0,.124),(.01,.124)])
        if active:
            lathe(wood,0,1.14,0,[(0,.072),(1.63,.067)])
            canopy(0,2.26,0,1.53,VERMILION)
            for i in range(8):
                x,z=1.5*cos(i*pi/4),1.5*sin(i*pi/4)
                lathe(gold,x,1.93,z,[(0,.052),(.16,.02),(.36,.015)],6)
            lamp(0,1.93,0,.58)
        save('parasol-open' if active else 'parasol-post')


def icon():
    im=Image.new('RGBA',(144,144))
    d=ImageDraw.Draw(im)
    d.line((78,61,33,133),'#61351f',12)
    d.line((78,61,33,133),'#e7aa50',6)
    def p(i,r):
        a=i*pi/8
        return 75+64*r*cos(a),55+45*r*sin(a)+10*r*cos(a)
    for i in range(16):
        d.polygon([(75,55),p(i,1),p(i+1,1)],'#'+VERMILION[i%2],'#721c25',2)
        d.line([p(i,.92),p(i+1,.92)],'#fff0a6',3)
        d.polygon([p(i+.5,.43),p(i+.19,.68),p(i+.5,.85),p(i+.81,.68)],'#fff1bb' if i%2 else '#ffd147')
    d.ellipse((65,44,85,64),'#fdbe47','#9d3420',3)
    im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui/paper-parasol.png')


def build(prefabs,objects,districts,place,dot,rect,blocked_rect,tup):
    gateway()
    bench()
    stands()
    icon()
    prefabs.extend([
        '(id: "parasol-gateway", model: Some("models/parasol-gateway.glb"), cutaway_model: Some("models/parasol-gateway-low.glb"), sight_boxes: [(0.,3.6,0.,8.,1.8,1.9)], lamps: [(kind: Paper, position: (-2.95,2.68,0.15), size: 0.81, lumens: 59000.), (kind: Paper, position: (2.95,2.68,0.15), size: 0.81, lumens: 59000.)], parts: []),',
        '(id: "parasol-bench", model: Some("models/parasol-bench.glb"), pick_size: Some((2.76,2.18,1.5)), parts: []),',
        '(id: "parasol-post", model: Some("models/parasol-post.glb"), depleted_model: Some("models/parasol-open.glb"), recovery_lamps: [(kind: Paper, position: (0.,1.93,0.), size: 0.58, lumens: 48000.)], pick_size: Some((1.16,1.42,1.16)), parts: []),'
    ])
    districts.insert(0, '(id: "parasol", name: "Parasol Lane", bounds: (-264.,-518.,-248.,-486.), entry: (-256.,-498.)),')
    for z in (-491,-506):
        place('parasol-gateway',-256,z)
        for x in (-259.6,-252.4):
            blocked_rect(x-.27,z-.27,x+.27,z+.27)
    for key,name,kind,x,z,r,yaw,action,detail in [
        ('dara','Dara','outfit-marigold',-2.5,12,0,1.13,'talk_dara','There are flecks of crimson paint on her sleeves.'),
        ('paper_lane','Paper Screen','saa-rack',4.4,11,1.2,-1.24,'lift_paper','Petals lie pressed into the drying paper.'),
        ('lane_culms','Bamboo','bamboo',4.7,7.8,.79,0,'cut_bamboo','The slender stems bend without splitting.'),
        ('shade_bench','Parasol Bench','parasol-bench',-4.55,8.7,1.19,1.06,'paint_parasol','Clay pots of vermilion and gold stand beside a half-painted canopy.'),
        ('west_post','West Parasol Stand','parasol-post',-3.8,-3.5,.58,0,'open_parasol','A brass socket holds a parasol above the square.'),
        ('east_post','East Parasol Stand','parasol-post',3.8,-3.5,.58,0,'open_parasol','A brass socket holds a parasol above the square.'),
    ]:
        x,z=x-256,z-512
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(r)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        if key=='shade_bench': rect(x-1,z-1,x+1,z+1,'ad6835')
        if key=='lane_culms': dot(x,z,1.26,'497739')
        dot(x,z,1.4,'ffdc57')
