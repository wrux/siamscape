"""A dry-season sugar kitchen and small sesame plots east of Bagan."""
from math import pi, cos, sin
from random import Random
import re
from geometry import OUT, save, box, lathe, face, lower, lamp, dark, wood, gold
from forest import leaflet, limb
from terrain import slab


def field(register):
    rng=Random(715)
    slab('92603b',-4,-2.25,8,4.5,-.034)
    for j in range(5):
        z=(j-2)*.86
        for side in (-1,1):
            a,b=z+.36*side,z+.09*side
            pts=[(-3.95,-.028,a),(-3.95,.08,b),(3.95,.08,b),(3.95,-.028,a)]
            face('bd874e' if side>0 else 'ae7946',*(pts if side<0 else pts[::-1]))
        slab('c39454',-3.95,z-.09,7.9,.18,.08)
    register('sesame-rows')
    stems=[]
    for j in range(5):
        z=(j-2)*.86
        for k in range(6):
            x=(k-2.5)*.59+rng.uniform(-.11,.11)
            h=rng.uniform(.72,1.12)
            sway=rng.uniform(-.12,.12)
            stems.append((x,z,h,sway))
            limb((x,.03,z),(x+sway,h,z),.025,.012,'76772c',4)
            for i in range(5):
                t=.25+i*.139
                p=(x+sway*t,h*t,z)
                leaflet(p,i*2.4+k,.33-.04*i,.16,.074,rng.choice(['809432','90a240','64752a']))
            for side in (-1,1):
                lathe('dfae42',x+sway*.85+side*.048,h*.81,z,
                      [(0,.029),(.08,.055),(.17,.013)],5)
            if rng.random()<.63:
                lathe('ffe4cd',x+sway,h,z,[(-.086,.03),(.022,.067),(.071,.039)],5)
    register('sesame-bed','depleted_model: Some("models/sesame-stubble.glb"), '
             'recovery_parts: [(model: "models/sesame-shoots.glb", pivot: (0.,-0.56,0.), '
             'travel: Some((0.,0.56,0.)), period: 16.)], pick_size: Some((3.9,1.2,4.25)), ')
    for x,z,h,sway in stems:
        limb((x,.03,z),(x+sway*.18,h*.18,z),.026,.022,'bd8a38',4)
    save('sesame-stubble')
    for x,z,h,sway in stems:
        limb((x,.03,z),(x+sway*.5,h*.46,z),.021,.016,'7d943f',4)
        for i in range(3):
            leaflet((x+sway*.37,h*.35,z),i*2.09+x,.21,.118,.07,'a3c95a')
    save('sesame-shoots')


def icons():
    from PIL import Image, ImageDraw
    rng=Random(586)
    ink='#301921'
    for name in ('sesame','sesame-brittle'):
        image=Image.new('RGBA',(48,48))
        d=ImageDraw.Draw(image)
        if name=='sesame':
            d.polygon([(6,19),(12,14),(8,4),(21,7),(31,3),(39,7),(35,16),
                       (43,27),(41,39),(34,44),(12,44),(5,38),(4,28)],'#bf7736',ink,2)
            d.ellipse((7,5,39,21),'#75402b',ink,2)
            d.ellipse((11,8,35,18),'#ffda83')
            d.arc((8,10,38,22),0,180,'#ffe5ad',3)
            d.polygon([(13,24),(34,24),(31,38),(15,38)],'#218075',ink)
            seeds=[(rng.randrange(13,32),rng.randrange(9,15)) for _ in range(19)]
            seeds += [(21,27),(25,31),(36,40),(41,36),(40,43)]
        else:
            seeds=[]
            for x,y in [(4,16),(12,5)]:
                d.polygon([(x,y+8),(x+20,y),(x+32,y+12),(x+32,y+18),(x+10,y+28),
                           (x,y+15)],'#a74316',ink,2)
                d.polygon([(x,y+8),(x+20,y),(x+32,y+12),(x+11,y+22)],'#ee942d',ink,2)
                for i in range(4):
                    for j in range(3):
                        seeds.append((x+4+i*4+j*3,y+8-i*1.6+j*3.4))
        for x,y in seeds:
            d.ellipse((x,y,x+3,y+2),rng.choice(['#fff3c2','#fffadc','#f5cb7c']))
        image.save(OUT.parent/'ui'/(name+'.png'))


def shade(register):
    rng=Random(501)
    # Open front so both hanging racks and the pan remain selectable from the road.
    for side in (-1,1):
        x=side*4.67
        for z in (-1.34,1.14):
            lathe(wood,x,-.08,z,[(0,.14),(.42,.137),(3.16,.115)],8)
            lathe(dark,x,.32,z,[(0,.142),(.04,.142)],8)
            for y in (.19,2.27,2.92):
                lathe(gold,x,y,z,[(0,.146),(.094,.146)],8)
            limb((x,2.34,z),(x-side*.86,3.05,z),.089,.069,dark)
        limb((x,2.84,1.14),(x-side*.18,2.84,2.18),.057,.057,dark)
        limb((x-side*.18,2.84,2.18),(x-side*.18,2.55,2.18),.022,.022,gold)
        lamp(x-side*.18,2.29,2.18,.76)
        box(dark,0,3.06,side*1.2,10.26,.14,.16)
        # Overlapping bundles with broken edges along both eaves.
        for row in range(5):
            z=(row+.5)*.401
            for k in range(48):
                d=.66+rng.uniform(-.04,.04)
                box(rng.choice(['b87935','d19741','c18639','e6b253']),
                    (k-23.5)*.218,4.14-.59*z,side*z,.221,.123,d,pitch=side*.55)
        for i in range(9):
            x=(i-4)*1.24
            limb((x,4.08,0),(x,2.87,2.12*side),.073,.059,dark)
        for k in range(24):
            x=(k-11.5)*.418
            c='ac3c26' if k%4<2 else '21766c'
            box(c,x,2.77,side*2.08,.414,.39,.05)
            box('ffd572',x,2.63,side*2.08,.414,.049,.062)
            box('ffd572',x,2.79,side*2.08,.093,.093,.062,roll=pi/4)
    box('874923',0,4.16,0,10.69,.18,.23)
    for i in range(-12,13):
        box('e4bc74',i*.42,4.16,0,.05,.216,.257)
    lights=', '.join(f'(kind: Paper, position: ({x},2.29,2.18), size: 0.76, lumens: 52000.)'
                     for x in (-4.49,4.49))
    lower('palm-lane-shade',.39,'(0.,2.51,0.,10.8,1.8,4.4)',register,'lamps: ['+lights+'], ')


def build(objects,districts,register,place,detail,tup,groups):
    field(register)
    icons()
    shade(register)
    districts.insert(0,'(id: "palm_lane", name: "Palm Sugar Lane", bounds: (-443.,-658.,-429.,-630.), entry: (-437.,-640.)),')
    def keep(line):
        m=re.search(r'prefab: "(dry-grass|wild-verge-dry)", position: \(([^,]+),[^,]+,([^)]+)',line)
        return not m or not (-443<float(m[2])<-430 and -647<float(m[3])<-633)
    objects[:]=[row for row in objects if keep(row)]
    plots=[(-434.5,-651.75),(-434.5,-656.25),(-426.5,-656.25),(-443,-627)]
    for index,(x,z) in enumerate(plots):
        place('sesame-rows',x,z)
        for side,dx in [('west',-2),('east',2)]:
            objects.append(f'(id: "sesame_{index}_{side}", name: "Sesame", prefab: "sesame-bed", '
                           f'position: {tup(x+dx,0,z)}, interaction: Some("pick_sesame"), '
                           'examine: Some("Shake the ripe pods over a cloth. Toast the seeds with palm sugar at the griddle.")),')
        groups.append(f'["sesame_{index}_west", "sesame_{index}_east"],')
        detail.rect(x-4,z-2.25,x+4,z+2.25,'955933')
        for i in range(-2,3):
            detail.draw.line([detail.xy(x-4,z+i),detail.xy(x+4,z+i)],'#a7ad46',1)
    for x,z in [(-442.7,-646),(-431,-647),(-430,-654),(-439.9,-656),
                (-439.9,-658),(-422,-655),(-442,-631),(-432,-630)]:
        place('sugar-fan',x,z,.62,(x*z)%6.28)
    place('palm-lane-shade',-437,-644.85)
    detail.rect(-442,-647,-432,-643,'b96b36')
    for key,name,model,x,z,r,action,hint in [
        ('west','Palm Sap Rack','sap-rack',-440.3,-644,.94,'collect_sap','Pour the fresh sap into the pan between the racks.'),
        ('east','Palm Sap Rack','sap-rack',-433.7,-644,.94,'collect_sap','Bamboo tubes hang beneath the shade.'),
        ('pan','Copper Pan','sugar-pan',-437,-644,1.05,'simmer_sap','Boil sap into sugar. The rice griddle is across the lane.'),
        ('bins','Sticky Rice','rice-bins',-440.3,-636,.92,'scoop_rice','A scoop of sticky rice for the griddle.'),
        ('griddle','Lane Griddle','salt-griddle',-437,-636,1.05,'make_sweet_rice','Glaze sticky rice or toast sesame seeds with palm sugar.'),
        ('merchant','Sugar Merchant','merchant',-433.7,-636,.5,'trade_sugar','The merchant buys sweet rice and palm sugar.')]:
        extra='alternatives: ["toast_sesame"], ' if key=='griddle' else ''
        objects.append(f'(id: "lane_{key}", name: "{name}", prefab: "{model}", position: {tup(x,0,z)}, '
                       f'yaw: {0. if z<-640 else 3.142}, collision_radius: {r}, {extra}interaction: Some("{action}"), '
                       f'examine: Some("{hint}")),')
    groups.append('["lane_west", "lane_east"],')
