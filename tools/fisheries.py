"""Bamboo fishing stands on six riverbanks and the Hatyai tidal inlet."""
from math import pi, cos, sin, atan2
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, box, lathe, face, save, wood, dark, gold, painted_face
from bagan import oval

# Bank centre and a unit vector pointing out to the water.
SITES = [
    ('silver_barb',-231,-410,1,0,'ab5041','d6e9e6','rod'),
    ('gourami',-548,-614,-1,0,'256459','7ac7c2','cast_net'),
    ('anchovy',-85,482,1,0,'305280','a0bbde','fine_net'),
    ('river_catfish',-117,-795,1,0,'526281','8498ae','rod'),
    ('snakehead',22,-85,0,-1,'556127','96ae56','basket_trap'),
    ('mud_crab',-85,502,1,0,'9f3927','e86938','crab_pot'),
    ('sea_bass',-85,522,1,0,'30618b','9ed2d9','coastal_net'),
    ('giant_prawn',101,-472,-1,0,'c55637','f9a954','reinforced_trap'),
    ('golden_pomfret',-85,542,1,0,'c67914','ffe678','offshore_net'),
    ('moonfin',-101,-665,0,-1,'6046a8','c5aaff','moon_basket'),
]


def icon(key, colour, light, kind):
    image=Image.new('RGBA',(32,32))
    d=ImageDraw.Draw(image)
    ink='#261c27'
    c,h='#'+colour,'#'+light
    def line(points,t,w=1):
        d.line(points,t,w)
    if kind=='gear':
        if key=='rod':
            line((4,29,10,12,17,4,23,3),ink,5)
            line((4,29,10,12,17,4,23,3),'#ffbd53',2)
            line((23,3,23,25),'#e3e5de')
            d.ellipse((21,13,25,21),'#ee5444',ink)
            d.arc((18,21,23,27),0,180,'#eeeeee',2)
        elif key.endswith('net'):
            line((4,29,15,18),ink,6)
            line((4,29,15,18),'#e5a256',3)
            d.ellipse((8,2,29,22),c,ink,2)
            for i in (13,18,23):
                line((i,5,i,19),h)
                line((11,i-6,26,i-6),h)
            d.arc((9,3,28,21),0,360,'#eeb957',2)
        else:
            d.ellipse((9,2,23,17),None,ink,3)
            d.polygon([(3,24),(7,9),(25,9),(29,24),(23,29),(9,29)],c,ink,2)
            for x in range(9,25,4):
                line((x,11,x,26),h,2)
            for y in (13,18,23):
                line((6,y,26,y),'#b97d43',2)
    else:
        if kind=='dish':
            d.ellipse((1,7,30,29),'#dae0bc',ink,2)
            d.ellipse((4,9,27,25),'#49723b',ink)
            c,h='#a34a23','#ffb45e'
        if key=='mud_crab':
            for x,side in [(9,-1),(22,1)]:
                for y in [16,19,22]:
                    line((x,y,x+side*5,y+3),c,2)
                d.ellipse((x-5,5,x+4,14),h,ink)
            d.ellipse((6,11,25,23),c,ink)
            d.ellipse((10,13,19,18),h)
            for x in (12,19): d.ellipse((x,10,x+2,13),ink)
        elif key=='giant_prawn':
            d.arc((3,6,28,27),130,376,ink,10)
            d.arc((3,6,28,27),130,376,h,6)
            for i in range(5):
                a=pi*(.75+i*.26)
                line((16+9*cos(a),16+7*sin(a),16+14*cos(a),16+13*sin(a)),c,2)
            d.ellipse((23,14,25,16),ink)
        else:
            d.polygon([(19,16),(29,8),(27,16),(30,23)],h,ink)
            d.polygon([(8,14),(15,5),(21,13)],c,ink)
            d.ellipse((2,10,24,23),c,ink,2)
            d.arc((5,10,22,20),0,170,h,4)
            d.ellipse((6,13,9,16),ink)
            d.point((7,13),'white')
        if kind=='dish':
            d.ellipse((19,20,26,27),'#eff47c',ink)
            line((22,21,22,26),'#8bae27')
            line((9,23,17,20),'#f45126',2)
    image.save(OUT.parent/'ui'/f'{kind}-{key}.png')


def landing(key, colour, light, make_empty):
    # A lowered pennant and empty water mark the recovery period.
    for active in ((False,True) if make_empty else (True,)):
        for z in (-.65,.65):
            box(dark,.58,.12,z,2.2,.16,.12)
            for x in (-.32,1.5):
                lathe(wood,x,0,z,[(-.18,.09),(.49,.079)],7)
                lathe('e5ad5d',x,.31,z,[(0,.10),(.09,.10)],8)
        for i in range(9):
            box(['b67844','cc9556','a86331'][i%3],-.35+i*.235,.23,0,.218,.11,1.52)
        lathe('d79d52',1.45,0,-.64,[(0,.055),(1.98,.042)],8)
        lathe(gold,1.45,1.97,-.64,[(0,.08),(.12,0)],8)
        y=1.89 if active else .96
        pennant=[(1.45,y,-.64),(1.45,y-.52,-.64),(2.21,y-.33,-.55)]
        fabric=colour if active else '716352'
        face(fabric,*pennant)
        face(fabric,*reversed(pennant))
        if active:
            for x,z,r in [(2.15,-.26,.51),(2.78,.52,.39)]:
                for i in range(16):
                    a,b=i*pi/8,(i+.86)*pi/8
                    def pt(t,s): return (x+s*cos(t),.076,z+s*sin(t))
                    face('d6ffed',pt(a,r),pt(b,r),pt(b,r+.048),pt(a,r+.048))
                oval(light,x,.12,z,.24,.105,.105,7)
        save('jetty-'+key if active else 'jetty-empty')
    icon(key,colour,light,'catch')
    icon(key,colour,light,'dish')


def inlet():
    rng=Random(112)
    def shade(x,z):
        t=min(1,(12-abs(x))*.35,(40-abs(z))*.35)
        return tuple(round(a+(b-a)*t+3*sin(x+z)) for a,b in zip((81,167,151),(38,103,133)))
    for x in range(-12,12,2):
        for z in range(-40,40,2):
            painted_face(shade,(x,.016,z),(x,.016,z+2),(x+2,.016,z+2),(x+2,.016,z))
    for _ in range(570):
        x,z=rng.uniform(-11,11),rng.uniform(-39,39)
        w=rng.uniform(.12,.78)
        face(rng.choice(['53979f','83caba','68acae']),(x-w,.032,z),(x,.032,z+.09),(x+w,.032,z))
    for s in (-1,1):
        for i in range(80):
            lathe(rng.choice(['c9aa73','e4ca94','d2bb87']),s*12.49,0,i-39.5,[(-.11,.94),(.086,.83)],8)
    save('tide-pool')


def build(prefabs,objects,districts,place,blocked_rect,rect,dot,tup):
    inlet()
    prefabs.append('(id: "tide-pool", model: Some("models/tide-pool.glb"), parts: []),')
    place('tide-pool',-73,512)
    blocked_rect(-85,472,-61,552)
    rect(-85,472,-61,552,'308890')
    for z in range(476,552,10):
        place('palm',-59,z,.78,z*.73)
    for z in (473,492,512,532,550):
        place('palm',-87,z,.78,z*.43)
        place('reed-bank',-85,z)
    for z in (492,532):
        place('flower_canoe',-79,z,0,.37)
    # Local X points offshore. Keep the interaction anchor on the bank.
    groups=[]
    drawn=set()
    for key,x,z,u,v,c,h,gear in SITES:
        name=key.replace('_',' ').title()
        landing(key,c,h,not groups)
        if gear not in drawn:
            drawn.add(gear)
            icon(gear,c,h,'gear')
        yaw=atan2(-v,u)
        prefabs.append(f'(id: "jetty-{key}", model: Some("models/jetty-{key}.glb"), depleted_model: Some("models/jetty-empty.glb"), pick_size: Some((1.,0.7,1.52)), extra_pick_boxes: [(1.27,0.,0.,1.65,1.94,1.5),(2.58,0.,0.,1.16,0.45,1.92)], parts: []),')
        for i,s in enumerate((-2,2)):
            pos=tup(x+s*v-.12*u,0,z-s*u-.12*v)
            objects.append(f'(id: "fish_{key}_{i}", name: "{name} Jetty", prefab: "jetty-{key}", position: {pos}, yaw: {yaw}, interaction: Some("catch_{key}"), alternatives: ["borrow_{gear}"], examine: Some("A raised flag marks a fresh catch. Borrow gear here and cook on the bank.")),')
        groups.append(f'["fish_{key}_0", "fish_{key}_1"],')
        objects.append(f'(id: "grill_{key}", name: "{name} Hearth", prefab: "rice-hearth", position: {tup(x-5*u,0,z-5*v)}, yaw: {yaw+pi/2}, interaction: Some("cook_{key}"), collision_radius: 1.1),')
        if gear=='rod':
            objects.append(f'(id: "bait_{key}", name: "Rice for Bait", prefab: "rice-bins", position: {tup(x-4*u+4*v,0,z-4*v-4*u)}, interaction: Some("scoop_rice"), collision_radius: 0.92),')
        districts.insert(0,f'(id: "jetty_{key}", name: "{name} Landing", bounds: {tup(x-7,z-7,x+7,z+7)}, entry: {tup(x-2.5*u,z-2.5*v)}),')
        dot(x,z,1.75,'ffc867')
    return groups
