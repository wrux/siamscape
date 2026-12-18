"""Eastern Bagan. Meshes use local coordinates with the elephant facing +Z."""
from math import cos, sin, pi
from random import Random
from bagan_temples import BRICK
from geometry import face, lathe, box, save, save_with_cutaway, foliage, gold, dark, wood, verts


def loft(colour, profile, sides=12):
    """Stack offset oval rings, from the bottom upwards."""
    prev = None
    for x,y,z,w,d in profile:
        ring = [(x+w*cos(2*pi*i/sides),y,z+d*sin(2*pi*i/sides)) for i in range(sides)]
        if prev:
            for i in range(sides):
                face(colour,prev[i-1],ring[i-1],ring[i],prev[i])
        prev = ring


def oval(c,x,y,z,w,h,d,n=10):
    loft(c,[(x,y+h*sin(i*pi/6),z,w*cos(i*pi/6),d*cos(i*pi/6))
            for i in range(-3,4)],n)


def elephant(calf):
    name = 'plains-calf' if calf else 'plains-elephant'

    def part(suffix, pivot):
        # Model origins sit on the joint. A uniform scale preserves normals.
        for i,p in enumerate(verts):
            coords = tuple((v-t)*(.58 if calf else 1) for v,t in zip(p[:3],pivot))
            verts[i] = coords+p[3:]
        save(name+suffix)

    body = '998780' if calf else '807778'
    fold = '756464' if calf else '675c60'
    # Hips, shoulders and an arched spine.
    loft(body,[(0,1.08,0,0,0),(0,1.14,0,.54,1.09),(0,1.49,0,.92,1.54),
               (0,2.05,-.06,1.04,1.75),(0,2.58,-.09,.94,1.62),
               (0,2.99,-.13,.59,1.21),(0,3.18,-.18,0,0)],16)
    for s in (-1,1):
        for end in (-1,1):
            x = s*.52
            z = end*1.03+.15*s*end
            loft(body,[(x,-.08,z,0,0),(x,-.07,z,.32,.34),(x,.18,z,.35,.35),
                       (x,.44,z,.29,.29),(x,.75,z-.09,.31,.33),
                       (x,1.08,z-.06,.36,.36),(x,1.61,z,.42,.44),
                       (x,2.16,z,.4,.47),(x,2.51,z,0,0)],10)
            for a in (.48,1.06,1.67,2.24):
                oval('c2ada0',x+.326*cos(a),.067,z+.335*sin(a),.079,.091,.054,6)
    part('',(0,0,0))
    for s in (-1,1):
        # Domed forehead and a loose, pleated fan of skin above each shoulder.
        oval(body,.28*s,2.93,1.44,.42,.44,.52)
        rim = [(.39,3.03,1.76),(.78,3.16,1.55),(1.15,2.99,1.33),(1.29,2.58,1.27),
               (1.17,2.23,1.35),(1.06,2.19,1.41),(1.05,2.08,1.44),(.81,1.83,1.52),(.49,2.12,1.72)]
        for i,(u,v,w) in enumerate(rim):
            a,b,c=rim[i-1]
            tri=[(.72*s,2.59,1.86),(a*s,b,c),(u*s,v,w)]
            face(fold,*tri)
            face(body,*reversed(tri))
    oval(body,0,2.53,1.58,.74,.82,.79,14)
    for s in (-1,1):
        oval(fold,s*.49,2.63,2.09,.146,.15,.115)
        oval('301f21',s*.518,2.635,2.159,.078,.071,.07)
        oval('fff1bb',s*.539,2.66,2.212,.023,.023,.025,6)
        if not calf:
            loft('ebd9ac',[(s*.384,1.72,2.62,0,0),(s*.39,1.77,2.54,.05,.095),
                           (s*.36,1.91,2.3,.085,.145),(s*.3,2.23,1.98,.12,.19)])
    # The trunk narrows towards a curled tip.
    loft(body,[(.39,.26,2.34,0,0),(.38,.35,2.33,.17,.12),(.22,.55,2.27,.17,.14),
               (.07,.9,2.27,.165,.16),(0,1.46,2.32,.196,.19),
               (0,1.94,2.24,.26,.26),(0,2.39,2.12,.36,.32),(0,2.78,2.02,0,0)])
    oval(body,.54,.403,2.36,.142,.176,.122)
    for i in range(6):
        y=1.16+i*.156
        oval(fold,.015,y,2.47+.038*sin(i*.68),.127,.018,.015,6)
    part('-head',(0,2.45,1.24))
    loft(fold,[(.32,.51,-1.88,0,0),(.31,.65,-1.9,.084,.09),(.28,.86,-1.87,.04,.05),
               (.1,1.52,-1.81,.054,.058),(0,2.29,-1.73,.08,.076),(0,2.56,-1.48,0,0)],7)
    part('-tail',(0,2.37,-1.61))


def tamarind():
    rng=Random(378)
    bark='64432a'
    loft(bark,[(0,-.1,0,.65,.58),(-.16,.7,0,.34,.37),(-.03,1.54,.05,.31,.33),(.1,2.31,.1,.28,.29),
               (.42,3.75,.12,.153,.15),(.36,5.14,.26,0,0)],9)
    for i in range(9):
        a=i*2.4
        r=rng.uniform(1.55,3.3)
        x,z=r*cos(a),r*sin(a)
        y=5.9-.52*r+rng.uniform(-.54,.5)
        loft(bark,[(.08,1.9+.1*i,.1,.16,.19),(x*.62,3.16,z*.62,.129,.129),
                   (x,y,z,.046,.056),(x,y+.41,z,0,0)],6)
        foliage(rng,x,y,z,1.53,rng.choice(['838333','788037','677039','656b27']))
        foliage(rng,x-.5,y+.64,z+.23,1.06,rng.choice(['a29a34','919531','90953b']))
    foliage(rng,0,5.63,0,2.08,'9a982e')
    skirt=len(verts)
    for i in range(7):
        a=i*2.4
        foliage(rng,.78*cos(a),.19,.65*sin(a),.46,'838636',6)
    ground=verts[skirt:]
    lathe(bark,-.03,1.52,.05,[(0,.30),(.02,.30)],9)
    save_with_cutaway('tamarind',1.7)
    verts.extend(ground)
    loft(bark,[(0,-.1,0,.65,.58),(-.09,.39,0,.45,.45),(-.09,.47,0,.43,.43)],9)
    lathe('daac64',-.09,.46,0,[(0,.43),(.015,.4)],9)
    lathe('a06735',-.09,.475,0,[(0,.27),(.009,.27)],9)
    lathe('f1c582',-.09,.484,0,[(0,.22),(.009,.22)],9)
    save('tamarind-stump')


def grass():
    rng=Random(954)
    for _ in range(161):
        x,z=rng.uniform(-4,4),rng.uniform(-3,3)
        height=rng.uniform(.16,.74)
        for k in range(5):
            a=k*2.4+rng.uniform(-.5,.5)
            u,v=cos(a),sin(a)
            h=height*rng.uniform(.6,1.21)
            leaf=[(x-.056*v,-.08,z+.085*u),(x+.056*v,-.08,z-.085*u),(x+.21*u+.13,h,z+.21*v)]
            colour=rng.choice(['d19a40','c39539','b88a2d','e5b24c','aca043'])
            face(colour,*leaf)
            face(colour,*reversed(leaf))
        if height>.68:
            lathe('f0ce74',x,0,z,[(0,.018),(height,.026),(height+.14,.065),(height+.29,.001)],4)
    save('dry-grass')


def balloon():
    # Long stitched panels meet around the crown and taper into the throat.
    profile=[(2,.69),(3.7,1.94),(5.4,2.61),(6.6,2.76),(7.9,2.35),(8.84,1.4),(9.19,0)]
    for i in range(16):
        def point(j,y,r):
            return r*cos(j*pi/8),y,r*sin(j*pi/8)
        for (y,r),(v,w) in zip(profile,profile[1:]):
            face('a53725' if i%2 else 'da6d32',point(i,y,r),point(i,v,w),point(i+1,v,w),point(i+1,y,r))
    lathe(gold,0,0,0,[(5.16,2.55),(5.4,2.64),(5.57,2.67)],16)
    for s in [-1,1]:
        for t in [-1,1]:
            box(dark,s*.43,1.41,t*.43,.046,1.4,.046)
    box(wood,0,.47,0,1.04,.94,1.04)
    box(gold,0,.91,0,1.14,.1,1.14)
    save('dawn-balloon')


def grove(objects,groups,points,dot,tup):
    ids=[]
    for x,z in points:
        key=f'bagan_tamarind_{round(-100*x)}_{-z}'
        ids.append(f'"{key}"')
        objects.append(f'(id: "{key}", name: "Tamarind", prefab: "tamarind", position: {tup(x,0,z)}, '
                       f'yaw: {(x*.73)%(2*pi):.3f}, collision_radius: 0.71, '
                       'interaction: Some("cut_tamarind"), alternatives: ["borrow_hatchet"]),')
        dot(x,z,3,'345132')
    groups.append('['+', '.join(ids)+'],')


def build(prefabs,objects,districts,place,dot,tup,groups):
    elephant(False)
    elephant(True)
    tamarind()
    grass()
    balloon()
    def joints(name,scale):
        return (f'idle_parts: [(model: "models/{name}-head.glb", pivot: {tup(0,2.45*scale,1.24*scale)}, '
                f'radians: (0.053,0.14,0.03), period: {6.7*scale:.2f}), '
                f'(model: "models/{name}-tail.glb", pivot: {tup(0,2.37*scale,-1.61*scale)}, '
                f'radians: (0.035,0.,0.31), period: {3.6*scale:.2f})], ')

    for name,extra in [
        ('plains-elephant',joints('plains-elephant',1)+'pick_size: Some((2.21,3.26,3.74)), '),
        ('plains-calf',joints('plains-calf',.58)),
        ('dry-grass',''),
        ('dawn-balloon','floating: true, '),
        ('tamarind','sight_boxes: [(0.,2.7,0.,7.,4.,7.)], cutaway_model: Some("models/tamarind-low.glb"), depleted_model: Some("models/tamarind-stump.glb"), pick_size: Some((1.7,4.0,1.7)), '),
    ]:
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra}parts: []),')
    districts.insert(0,'(id: "tamarind", name: "Tamarind Walk", bounds: (-485.,-661.,-436.,-620.), entry: (-474.75,-640.)),')
    objects.append('(id: "tamarind_herd", name: "Elephant Herd", prefab: "plains-elephant", position: (-470.,0.,-646.), yaw: -0.82, collision_radius: 1.87, interaction: Some("watch_herd"), examine: Some("A calf copies the older elephant, curling its trunk around a tuft of grass.")),')
    dot(-470,-646,1.4,'ffdc57')
    place('plains-calf',-474.2,-645.5,1.06,.52)
    place('plains-elephant',-459,-632,1.87,2.6)
    place('plains-calf',-456,-634,1.06,3.7)
    for x,z,y in [(-471,-675,4.8),(-452,-677,5),(-483,-674,7)]:
        place('dawn-balloon',x,z,y=y)
    for patch in [
        [(-486,-657),(-493,-666),(-486,-669),(-460,-673),(-493,-659)],
        [(-479,-647),(-462,-648),(-469,-655),(-481,-633),(-466,-631)],
        [(-454,-650),(-447,-633),(-439,-649),(-434,-634),(-428,-651)],
        [(-525,-636),(-498,-644),(-526,-621),(-502,-621),(-518,-657)],
    ]:
        grove(objects,groups,patch,dot,tup)
    for x,z in [(-475,-661),(-456,-663),(-446,-653),(-433,-622)]:
        place(BRICK if x in (-456,-433) else 'brick-prang',x,z,4.6)
        dot(x,z,4,'ffd36a')
    for x,z in [(-476,-635),(-477,-646),(-469,-645),(-465,-646),(-459,-646),
                (-452,-645),(-445,-646),(-438,-646),(-431,-646),(-424,-646),
                (-470,-635),(-463,-636),(-456,-635),(-449,-635),(-442,-635),
                (-435,-635),(-428,-635),(-467,-652),(-475,-653),(-460,-654)]:
        place('dry-grass',x,z)
    for x in [-486,-451,-422]:
        for s in [-1,1]:
            place('court_lamp',x,-640+s*3.5,.42,-s*pi/2)
