"""The west-bank chime shrine and stone approach to the crystal workshop."""
from math import pi, sin, cos
from random import Random
from geometry import box, face, lathe, save, gold, dark, verts
from terrain import slab


def shrine(active):
    # Lacquered frame with a stepped, tiled roof and paired gilded finials.
    lathe('594440',0,0,0,[(0,1.25),(.15,1.25),(.24,1.12)],8)
    lathe('bd7950',0,.24,0,[(0,1.13),(.1,1.13),(.17,1.02)],8)
    for side in (-1,1):
        x=side*.82
        box('8e3825',x,1.45,0,.18,2.18,.22)
        for y in (.53,.82,2.14,2.45):
            box(gold,x,y,0,.24,.085,.27)
        box('ffe389',x,1.5,.12,.04,1.18,.03)
        for i in range(3):
            box('2d8979',x,1.19+i*.3,.15,.115,.115,.036,pi/4)
        box(gold,side*.62,2.2,0,.085,.58,.13,-side*.785)
        box('872e21',0,2.44,side*.15,2.46,.21,.11)
        box(gold,0,2.36,side*.15,2.5,.045,.12)
        for j in range(2):
            w=1.31-.35*j
            y=2.56+.25*j
            for k in range(15):
                box(('286760','398679','347970')[k%3],w*(k-7)/7,y+.09,side*.36,w/7+.002,.085,.85,0,side*.34)
            box(gold,0,y-.05,side*.757,2*w+.2,.07,.09)
            for s in (-1,1):
                box('e7a436',s*(w+.08),y+.17,side*.36,.1,.12,.94,0,side*.34)
                box(gold,s*(w+.15),y+.06,side*.76,.068,.44,.082,-s*.65)
    lathe(gold,0,3.09,0,[(0,.21),(.16,.14),(.22,.185),(.55,.018)],8)
    # A flower bowl and hook remain when the chime is gone.
    lathe('205e59',0,.41,.22,[(0,.25),(.1,.19),(.3,.44)],12)
    lathe(gold,0,.7,.22,[(0,.46),(.065,.46)],12)
    for j in range(12):
        a=j*pi/6
        lathe('f3a746' if j%2 else 'f6d278',.34*cos(a),.76,.22+.34*sin(a),[(0,.09),(.1,.105),(.16,.04)],6)
    lathe(gold,0,2.17,0,[(0,.059),(.21,.04)],8)
    if not active:
        save('chime-shrine')
        return
    lathe('b86d24',0,1.51,0,[(0,.43),(.11,.36),(.38,.28),(.5,.18),(.56,.06),(.69,.06)],16)
    lathe(gold,0,1.48,0,[(0,.46),(.1,.46)],16)
    box(dark,0,1.35,0,.025,.37,.025)
    glow=len(verts)
    lathe('85f1cb',0,1.,0,[(0,0),(.14,.12),(.28,.014)],6)
    lathe('74e6c7',0,1.69,0,[(0,.355),(.12,.32)],16)
    save('chime-shrine-lit',glow_from=glow)


def build(prefabs, objects, dot, rect, tup, x, z):
    shrine(False)
    shrine(True)
    prefabs.append('(id: "chime-shrine", model: Some("models/chime-shrine.glb"), depleted_model: Some("models/chime-shrine-lit.glb"), recovery_lamps: [(kind: Spirit, position: (0.,1.25,0.32), size: 0.6, lumens: 31000.)], parts: []),')
    objects.append(f'(id: "river_chimes", name: "River Shrine", prefab: "chime-shrine", position: {tup(x+4,0,z+1)}, yaw: -0.92, interaction: Some("offer_chime"), collision_radius: 1.16, examine: Some("A bronze hook faces the river. Hang a Shrine Chime from the workshop here.")),')
    # Join the original road at the end of the bridge without covering its deck.
    rng=Random(165)
    length=-512-z
    for i in range(4,length):
        for j in range(-2,2):
            slab(rng.choice(('be9872','ceaa78','cda681')),j+.012,i+.012,.976,.976,.021)
        for s in (-1,1):
            slab('995639',s*1.87-.11,i,.22,.98,.024)
            if i%2==0:
                box('edbe65',s*1.87,.03,i+.5,.13,.01,.13,pitch=0)
    save('crystal-walk')
    prefabs.append('(id: "crystal-walk", model: Some("models/crystal-walk.glb"), parts: []),')
    objects.append(f'(id: "crystal_walk", name: "Crystal Walk", prefab: "crystal-walk", position: {tup(x,0,z)}),')
    rect(x-2,z+4,x+2,-512,'bd9766')
    dot(x+4,z+1,1.4,'ffdc57')
    for side in (-1,1):
        for j,(model,dx,dz,r) in enumerate([('court_lamp',2.4,7,.4),('banana-clump',4.3,6,.58),('tree',5.4,-7,.9)]):
            px,pz=x+side*dx,z+dz
            objects.append(f'(id: "crystal_verge_{side}_{j}", name: "River Walk", prefab: "{model}", position: {tup(px,0,pz)}, yaw: {-side*1.57}, collision_radius: {r}),')
            if j:
                dot(px,pz,1.8,'427442')
