"""Southern road salt pans. Keep both long dikes walkable for the harvest."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, box, face, lathe, save, wood, dark, rim, gold, verts
from terrain import slab

CREAM = 'ffedbe'
RED = 'bc3927'
TEAL = '14888d'


PUMP_SCALE = .79


def pump_part(name):
    for i,(x,y,z,*attributes) in enumerate(verts):
        verts[i]=(PUMP_SCALE*x,PUMP_SCALE*y,PUMP_SCALE*z,*attributes)
    save(name)


def pump():
    # Cloth panels bow out between bamboo spars. Both sides show behind the tower.
    for i in range(6):
        a = i*pi/3
        def point(r, w, depth=0):
            return (r*cos(a)-w*sin(a), r*sin(a)+w*cos(a), depth)
        box('c88540', *point(1.99,0), 4.02,.088,.082, roll=a)
        for r in [.55,3.79]:
            box(dark,*point(r,0),.13,.135,.132,roll=a)
        for lo,hi,c in [(.55,1.13,TEAL),(1.13,3.24,CREAM),(3.24,3.42,gold),(3.42,3.77,RED)]:
            for k in range(4):
                def sail(r,t):
                    return point(r, t*(.38*r-.08), .29*sin(pi*t)+.17*t)
                corners=[sail(lo,k/4),sail(hi,k/4),sail(hi,(k+1)/4),sail(lo,(k+1)/4)]
                face(c,*corners)
                face(c,*reversed(corners))
    for c,r,z in [(dark,.53,0),(RED,.43,.15),(gold,.27,.27)]:
        box(c,0,0,z,r*1.5,r*1.5,.2,roll=pi/4)
    pump_part('salt-sails')
    for side in [-1,1]:
        for sign in [-1,1]:
            x=side*1.34
            z=sign*.68
            box(dark,x,.34,z,.48,.95,.48)
            box(wood,side*.79,2.3,z,.23,5.16,.22,roll=side*.25)
            box(rim,0,1.7,z,3.39,.116,.13,roll=side*.74)
        for y,w in [(.78,3.2),(2.81,2.3),(4.44,1.56),(4.9,1.18)]:
            box(dark,0,y,side*.68,w,.19,.24)
            box(gold,0,y+.028,side*.68,w+.04,.043,.27)
    box(dark,0,4.57,.17,.32,.32,2.68)
    for i in range(8):
        box('e2b26b',0,.72+i*.45,-.9,1.04,.09,.17)
    pump_part('salt-pump')


def basin():
    rng=Random(241)
    # Four beds in different stages of evaporation.
    for i,base in enumerate(['38908e','86c5c0','ddb5a1','bce0d8']):
        x,z=(i%2)*9-9,(i//2)*7-7
        slab(base,x,z,9,7,.022)
        for _ in range(96):
            slab(rng.choice(['d9ede3','fff8df','8eb5b4']),x+rng.uniform(.1,8.24),z+rng.uniform(.15,6.78),rng.uniform(.1,.66),.044,.035)
        for j in range(5):
            for k in range(2):
                u=x+1.1+j*1.68
                v=z+2+3*k
                h=rng.uniform(.32,.77) if i>=2 else .12
                lathe('b1cbcb',u,.02,v,[(0,.83),(.06,.65),(h,.04)],8)
                lathe('fff9e3',u,.08,v,[(0,.62),(h*.62,.31),(h,.04)],8)
    for i in [-1,0,1]:
        for c,h,w in [('99704e',.07,.46),('dcb782',.18,.27)]:
            box(c,i*9,h,0,w,.14,14.4)
            box(c,0,h+.011,i*7,18.4,.14,w)
    for x in [-9,0,9]:
        for z in [-7,0,7]:
            lathe(wood,x,.12,z,[(0,.112),(.59,.108)],8)
            lathe(gold,x,.54,z,[(0,.12),(.09,.12)],8)
    save('salt-pan')


def basket(full):
    lathe(dark,0,0,0,[(0,.5),(.55,.77),(.61,.69),(.18,.42)],16)
    for i in range(8):
        r=.54+.033*i
        lathe([rim,'d99746','f1bc71',TEAL][i%4],0,.07*i,0,[(0,r),(.058,r+.022)],16)
    if full:
        lathe('d7e7eb',0,.54,0,[(0,.7),(.46,.41),(.78,.06)],10)
        for i in range(11):
            a=i*2*pi/11
            lathe('fff8db',.43*cos(a),.62,.43*sin(a),[(0,.24),(.24,.14),(.34+.08*sin(i*5),.01)],6)
    save('salt-basket' if full else 'salt-empty')


def griddle():
    for s in [-1,1]:
        for t in [-1,1]:
            box(dark,s*.98,.41,t*.49,.14,.94,.14)
    for i in range(6):
        box(rim,0,.84,i*.22-.55,2.42,.12,.209)
    lathe('97412a',-.44,.88,0,[(0,.35),(.17,.49),(.38,.46)],12)
    lathe('402d28',-.44,1.24,0,[(0,.51),(.055,.62),(.11,.6)],16)
    for i in range(5):
        a=i*pi*.4
        lathe('f1ad44',-.44+.34*cos(a),1.35,.34*sin(a),[(0,.16),(.052,.155)],11)
    for i in range(4):
        lathe(TEAL,.61,.91+.09*i,.17,[(0,.23),(.075,.38),(.094,.35)],14)
    for i in range(3):
        lathe(CREAM,.61,1.28+i*.065,.17,[(0,.21),(.061,.21)],12)
    save('salt-griddle')


def icons():
    rng=Random(155)
    for name in ['sea-salt','rice-cracker']:
        image=Image.new('RGBA',(144,144))
        d=ImageDraw.Draw(image)
        ink='#49251b'
        if name=='sea-salt':
            d.polygon([(12,71),(132,71),(111,124),(35,124)],'#bd6933',ink,6)
            for y,col in [(90,'#ffc95d'),(104,'#64d9cb')]:
                d.line((25,y,118,y),col,7)
            d.ellipse((9,45,135,85),'#e6ab53',ink,6)
            d.polygon([(20,64),(42,34),(59,29),(72,9),(93,38),(116,49),(123,67),(83,75),(42,73)],'#a1cedf',ink,5)
            d.polygon([(24,62),(47,36),(62,33),(72,16),(82,36),(69,44),(65,61),(40,69)],'#ffffec')
        else:
            for x,y in [(56,99),(86,78),(64,51)]:
                d.ellipse((x-49,y-26,x+49,y+35),'#b45f29',ink,6)
                d.ellipse((x-49,y-32,x+49,y+20),'#f5c364',ink,5)
                for _ in range(48):
                    a=rng.random()*2*pi
                    r=rng.random()**.5
                    u,v=x+40*r*cos(a),y-6+18*r*sin(a)
                    d.ellipse((u-4,v-2,u+4,v+2),rng.choice(['#b46221','#fff1ab','#e5862c']))
        image.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/f'ui/{name}.png')


def build(prefabs,objects,districts,place,blocked_rect,rect,dot,tup):
    pump()
    basin()
    basket(True)
    basket(False)
    griddle()
    icons()
    for kind,extra in [
        ('salt-pump',f'idle_parts: [(model: "models/salt-sails.glb", pivot: {tup(0,4.57*PUMP_SCALE,1.52*PUMP_SCALE)}, spin_axis: Some((0.,0.,1.)), period: 18.)],'),
        ('salt-pan',''),
        ('salt-basket','depleted_model: Some("models/salt-empty.glb"), pick_size: Some((1.6,1.38,1.6)),'),
        ('salt-griddle','pick_size: Some((2.42,1.48,1.3)),'),
    ]:
        prefabs.append(f'(id: "{kind}", model: Some("models/{kind}.glb"), {extra} parts: []),')
    districts.insert(0,'(id: "salt_gardens", name: "Salt Gardens", bounds: (-162.,359.,-108.,410.), entry: (-135.,385.)),')
    for z in [373,395]:
        place('salt-pan',-145,z)
        blocked_rect(-154.24,z-7.24,-135.76,z+7.24)
        rect(-154,z-7,-136,z+7,'337982')
        rect(-154,z-.4,-136,z+.4,'d4b581')
        rect(-145.4,z-7,-144.6,z+7,'d4b581')
    place('salt-pump',-142,376)
    rect(-144,375,-140,377,'945a32')
    # The northern store and a screen of leaves frame the turning sails.
    place('rice-granary',-138,361,3.12,-.27)
    rect(-141,358,-135,364,'b26c39')
    for x,z in [(-133,373),(-133,370),(-133,362),(-143,361),(-152,363),(-156,367),(-157,372),(-158,393),(-157,398),(-119,378),(-119,385)]:
        place('banana-clump',x,z,.57,x*.39)
        dot(x,z,2,'466637')
    for x,z in [(-131,357),(-142,355),(-150,359),(-158,366),(-164,376),(-119,365)]:
        place('tree',x,z,.87,x*.23)
        dot(x,z,4,'385736')
    for x,z in [(-153,380),(-149,380),(-140,388),(-146,388),(-153,388)]:
        place('reed-bank',x,z,0,pi/2)
    # The path between pans joins the north-south trunk road.
    slab('bd905b',-12.5,-2.2,25,4.4,-.028)
    for i in range(55):
        for j in [0,1]:
            box(['b87848','d99556','a46433'][(i+j)%3],-12.15+i*.45,.019,j*1.48-.74,.425,.087,1.42)
    save('salt-walk')
    prefabs.append('(id: "salt-walk", model: Some("models/salt-walk.glb"), parts: []),')
    place('salt-walk',-143.5,384)
    rect(-156,382,-131,386,'c69565')
    for x,z in [(-157,379),(-159,386),(-154,405),(-147,363),(-133,365),(-119,390),(-134,402),(-123,380)]:
        place('palm',x,z,.8,x*.19)
        dot(x,z,3,'365d34')
    for x,z in [(-131.5,388),(-145,381),(-152,387),(-134,378)]:
        place('court_lamp',x,z,.42,-pi/2)
    for key,name,kind,x,z,yaw,r,action,detail in [
        ('mook','Mook','vendor',-132,383,-.92,0,'talk_mook','She fans the warm rice crackers with a palm leaf.'),
        ('salt_east','East Salt Basket','salt-basket',-139,381,0,.8,'collect_salt','White salt crystals have formed under the sun.'),
        ('salt_west','West Salt Basket','salt-basket',-148,387,0,.8,'collect_salt','Sun-dried salt from the shallow pans.'),
        ('salt_rice','Rice Bins','rice-bins',-138,387,0,.92,'scoop_rice','A scoop of soft sticky rice for the griddle.'),
        ('salt_stove','Clay Griddle','salt-griddle',-134,381,.12,1.19,'toast_cracker','A low clay stove for toasting rice crackers.'),
    ]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(r)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(x,z,1.25,'ffd45b')
