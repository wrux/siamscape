"""Mill Bend, the elbow of the southern road. Water and banks share chart bounds."""
from math import pi, sin, cos, atan2, hypot
from random import Random
from geometry import box, lathe, save, verts, wood, dark, gold, rim
from terrain import slab


def wheel():
    # Two bamboo hoops and lashings around twelve slatted paddle scoops.
    for side in [-1, 1]:
        z = side*.55
        for i in range(24):
            a = i*pi/12
            u,v = cos(a),sin(a)
            for r,c in [(2.13,dark),(2.43,'d99a4b')]:
                box(c,r*u,r*v,z,.11,r*.27,.13,roll=a)
            if i%2 == 0:
                box(rim,u*1.24,v*1.24,z,2.58,.12,.13,roll=a)
                for r in [.39,2.13,2.43]:
                    box(gold,u*r,v*r,z,.16,.19,.19,roll=a)
                box('b74c2b',u*2.47,v*2.47,0,.48,.12,1.1,roll=a+.24)
                box('efb854',u*2.69,v*2.69,0,.08,.16,1.18,roll=a+.24)
        for i in range(8):
            a=i*pi/4
            box('ba5837',.29*cos(a),.29*sin(a),z,.19,.28,.18,roll=a)
    save('mill-paddles')
    for side in [-1,1]:
        z=side*.93
        for sign in [-1,1]:
            box(wood,sign*.65,1.35,z,.27,3.22,.29,roll=sign*.46)
            box(dark,sign*1.26,.32,z,.42,.72,.44)
        box('cc8241',0,1.15,z,2.31,.16,.18)
        box(dark,0,2.52,z,1.45,.27,.31)
        box(gold,0,2.52,z,.41,.4,.44,roll=pi/4)
    box(dark,0,2.52,0,.25,.25,2.68)
    save('mill-frame')


def lift_net(full):
    # Viewed from the bank on the west. Curved split cane bows and knotted mesh.
    for z in [-.65,.65]:
        box(wood,-.28,.74,z,.14,1.7,.14)
        for y in [1.29,1.4]:
            box(gold,-.28,y,z,.18,.055,.18)
    box(dark,-.28,1.33,0,.16,.15,1.64)
    box(wood,-.28,1.98,.65,.062,1.34,.062)
    box('e44322' if full else '7b7161',.055,2.38,.65,.69,.42,.05)
    if full:
        box('ffdc64',.055,2.38,.65,.7,.09,.062)
    save('mill-net' if full else 'mill-rest')


def moving_net():
    # Arm origin is the axle. The load hangs from the brass fitting.
    box('d4a155',.265,0,0,3.41,.12,.13)
    box('953a24',-1.115,0,0,.69,.16,.17)
    for x in [-1.39,-.84,0,1.94]:
        box(gold,x,0,0,.095,.19,.19)
    save('mill-arm')
    for s in [-1,1]:
        for t in [-1,1]:
            # Bend a cane in one plane, then swing it out to its corner.
            for i in range(6):
                a,b=i/6,(i+1)/6
                y=lambda k: 1.98-1.61*k*k
                start=len(verts)
                box('edc069',.49*(a+b)*2**.5,(y(a)+y(b))/2,0,
                    hypot(.98*2**.5/6,y(b)-y(a))+.018,.062,.062,
                    roll=atan2(y(b)-y(a),.98*2**.5/6))
                u,v=s/2**.5,t/2**.5
                for k in range(start,len(verts)):
                    x,h,z,n,m,l,*rgb=verts[k]
                    verts[k]=(1.56+u*x-v*z,h,v*x+u*z,u*n-v*l,m,v*n+u*l,*rgb)
            box(rim,1.56+s*.98,.38,0,.055,.055,2.)
            box(rim,1.56,.38,t*.98,2.,.055,.055)
    for i in range(-6,7):
        x=i*.15
        for s in [-1,1]:
            h=.18+.16*x*x
            box('e5bb78',1.56+x,h,s*.49,.026,.03,1.04,pitch=-s*.24)
            box('d49c58',1.56+s*.49,h,x,1.04,.03,.026,roll=s*.24)
    for i,(x,y,z,*v) in enumerate(verts):
        verts[i]=(x-1.56,y-1.98,z,*v)
    save('mill-mesh')
    for i in range(5):
        lathe('e57542',.32*cos(i*1.26),-1.72,.32*sin(i*1.26),[(0,.09),(.1,.14),(.16,.06)],7)
    save('mill-catch')


def pool():
    rng=Random(880)
    slab('327a78',-12,-8,24,16,.043)
    for i in range(310):
        x,z=rng.uniform(-11.9,11),rng.uniform(-7.8,7.8)
        slab(rng.choice(['509e95','6cb8ab','428987']),x,z,rng.uniform(.17,.95),.044,.051)
    for s in [-1,1]:
        for j in range(24):
            lathe(rng.choice(['9e815a','bc995f','927453']),j-11.5,0,8*s,[(0,.79),(.19,.58),(.29,.32)],7)
        for j in range(16):
            box(wood,s*12,.096,j-7.5,.24,.32,.98)
            if j%2==0:
                lathe(dark,s*12,.0,j-7.5,[(0,.16),(.55,.16)],8)
    for i in range(36):
        x,z=rng.uniform(-6,11),rng.uniform(-7,7)
        lathe('799d42',x,.057,z,[(0,.32),(.033,.31)],8)
        if i%3==0:
            for j in range(7):
                a=j*2*pi/7
                lathe('ff8aa0',x+.11*cos(a),.09,z+.11*sin(a),[(0,.06),(.13,.092),(.24,0)],6)
            lathe('ffd36e',x,.09,z,[(0,.09),(.22,.065)],8)
    save('mill-pond')


def build(prefabs,objects,districts,place,blocked_rect,rect,dot,tup):
    wheel()
    pool()
    lift_net(True)
    lift_net(False)
    moving_net()
    for name,extra in [
        ('mill-pond',''),
        ('mill-frame','idle_parts: [(model: "models/mill-paddles.glb", pivot: (0.,2.52,0.), spin_axis: Some((0.,0.,1.)), period: 14.)],'),
        ('mill-net','depleted_model: Some("models/mill-rest.glb"), hoist: Some((arm: "models/mill-arm.glb", load: "models/mill-mesh.glb", cargo: "models/mill-catch.glb", pivot: (-0.28,1.33,0.), length: 1.94, rest: 0.31, raised: 0.86, return_seconds: 1.6)), pick_size: Some((1.3,2.66,1.65)), extra_pick_boxes: [(1.56,0.1,0.,2.08,2.71,2.08),(-1.08,0.75,0.,1.28,0.7,0.42)],'),
    ]:
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra} parts: []),')
    districts.insert(0,'(id: "mill_bend", name: "Mill Bend", bounds: (-10.,239.,36.,273.), entry: (4.,266.)),')
    place('mill-pond',17,257)
    blocked_rect(4.84,248.8,29.16,265.2)
    rect(5,249,29,265,'337982')
    place('mill-frame',8.5,251)
    rect(6,250,11,252,'b67f44')
    for x,z,a in [(9,249,-pi/2),(26,249,-pi/2),(29,253,pi),(29,261,pi),(10,265,pi/2),(23,265,pi/2)]:
        place('reed-bank',x,z,0,a)
    for x,z in [(-5,250),(-7,259),(6,246),(19,245),(27,246),(31,256),(30,266),(13,267),(-1,271),(-6,264)]:
        place('palm',x,z,.8,x*.36)
        dot(x,z,3,'365d34')
    objects.append('(id: "mill_cart", name: "Mill Bend Supplies", prefab: "rice-cart", position: (-4.,0.,253.), yaw: 0.3, collision_radius: 1.45, interaction: Some("road_supplies"), examine: Some("A roadside cart selling provisions and buying fresh prawns.")),')
    dot(-4,253,1.35,'ffce44')
    place('rice-granary',-5,265,3.12,.36)
    rect(-8,262,-2,268,'b26c39')
    for x,z in [(-3,248),(4,250),(1,263),(-3,259)]:
        place('court_lamp',x,z,.42,-pi/2 if x>0 else pi/2)
    for key,name,kind,x,z,yaw,action,detail in [
        ('lek_mill','Lek','fisher',2.5,254,-.64,'talk_miller','A coil of fishing line hangs from his belt.'),
        ('mill_north','North Lift Net','mill-net',5,252,0,'raise_net','A red pennant means the net is ready.'),
        ('mill_south','South Lift Net','mill-net',5,258,0,'raise_net','A bamboo lever raises the mesh out of the pond.'),
    ]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(x,z,1.25,'ffd45b')
