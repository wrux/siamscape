"""Ayutthaya's silk workshops beside the south bridge."""
from math import pi
from PIL import Image, ImageDraw
from geometry import OUT, box, gold, lathe, lamp, dark, wood, save, save_with_cutaway
from characters import body

BLUE, INK, SEA, CREAM = '3057ae', '152d62', '24b6b2', 'ffe6a1'


def loom():
    for x in [-1.23,1.23]:
        for z in [-.7,.7]:
            box(wood,x,1.06,z,.16,2.12,.16)
            for y in [.29,1.88]:
                box(gold,x,y,z,.18,.061,.18)
        for y in [.43,1.12,2.02]:
            box(dark,x,y,0,.15,.14,1.69)
    for y,z in [(.52,-.72),(.93,.72),(1.98,-.68)]:
        box('a96232',0,y,z,2.98,.18,.18)
    for i in range(-18,19):
        x=i*.055
        box(CREAM if i%3 else SEA,x,1.48,-.46,.023,1.1,.022,pitch=-.4)
        box(BLUE if i%2 else INK,x,1.003,.26,.056,.04,1.08)
    box(INK,0,.71,.845,2.05,.67,.05)
    for y in [.4,.5,.95,1.02]:
        box(gold,0,y,.878,2.06,.022,.014)
    for j in range(-4,5):
        x=j*.22
        for side,col,z in [(.146,SEA,.88),(.084,CREAM,.89),(.046,BLUE,.9)]:
            box(col,x,.724,z,side,side,.016,pi/4)
        for dx in [-.05,0,.05]:
            box(CREAM,x+dx,.315,.85,.018,.15,.025)
    box('e9a248',-.5,1.06,.33,.76,.067,.15)
    box(SEA,-.5,1.073,.33,.3,.08,.164)
    save('silk-loom')


def rack():
    for full in [False,True]:
        for x in [-1.27,1.27]:
            box(wood,x,1.08,0,.15,2.16,.15)
            box(dark,x,.09,0,.26,.18,.96)
            lathe(gold,x,2.16,0,[(0,.12),(.13,.01)])
        for y in [.32,1.94]:
            box('bc713f',0,y,0,3.06,.12,.14)
        palette=[SEA,CREAM,CREAM,CREAM,CREAM,BLUE] if full else [SEA,None,None,None,None,BLUE]
        for j,color in enumerate(palette):
            if not color: continue
            x=(j-2.5)*.39
            for k in range(-3,4):
                box(color if k%2 else ('e3ae5c' if color==CREAM else INK),
                    x+k*.042,1.4,.075,.044,1.26-.014*k*k,.096,.012*k)
            for y in [.929,1.76]:
                box('ab3637',x,y,.139,.354,.052,.035)
        save('silk-rack' if full else 'silk-empty')


def vat():
    for x,z,s in [(-.47,-.06,1),(.66,.16,.72)]:
        lathe('953f26',x,0,z,[(0,.41*s),(.24*s,.58*s),(.88*s,.65*s),(1.07*s,.55*s)],16)
        for y,r in [(.21,.58),(.87,.667),(1.06,.59)]:
            lathe('e39854',x,y*s,z,[(0,r*s),(.059*s,r*s)],16)
        lathe(INK,x,1.112*s,z,[(0,.53*s),(.01,.53*s)],16)
        for j in range(-3,4):
            box(BLUE,x+j*.116*s,1.13*s,z,.048*s,.015,.38*s,.05)
        box(wood,x+.23,1.4*s,z,.08,.82*s,.08,-.32)
        box(SEA,x-.22,.927*s,z+.53*s,.31*s,.52*s,.091,.065,-.28)
    save('river-vats')


def icons():
    for name,color,edge in [('raw-silk',CREAM,'bd712f'),('river-silk',SEA,INK),('river-sash',BLUE,INK)]:
        im=Image.new('RGBA',(144,144))
        d=ImageDraw.Draw(im)
        if name=='river-sash':
            d.rounded_rectangle((27,23,117,120),9,'#'+color,'#'+edge,6)
            for y in [32,42,98,108]:
                d.line((28,y,116,y),'#ffcf63',5)
            for x in [47,72,97]:
                d.polygon([(x,49),(x+13,70),(x,91),(x-13,70)],'#55ece3')
                d.ellipse((x-6,64,x+6,76),'#ffe9a8')
                d.line((x,114,x,134),'#f2ac46',6)
        else:
            for j in range(5):
                d.ellipse((17+j*11,13,83+j*11,130),outline='#'+edge,width=20)
                d.ellipse((17+j*11,13,83+j*11,130),outline='#'+color,width=11)
            d.rounded_rectangle((12,57,132,86),6,'#a42638','#56202e',4)
            d.line((15,69,130,69),'#ffcd59',5)
        im.rotate(-22).resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/f'ui/{name}.png')


def standard():
    lathe(wood,0,0,0,[(0,.43),(.18,.45),(.32,.34),(.74,.26),(.81,.105),(4.2,.084)],12)
    lathe(gold,0,4.17,0,[(0,.16),(.14,.19),(.49,.012)],10)
    box('97532b',0,3.96,0,2.95,.093,.115)
    for s in [-1,1]:
        lamp(s*1.18,3.43,0,.7)
        box(gold,s*1.18,3.84,0,.023,.3,.023)
    box(INK,0,2.61,.14,1.46,2.76,.053)
    for s in [-1,1]:
        box(SEA,s*.592,2.61,.14,.155,2.73,.064)
        box(gold,s*.69,2.61,.14,.045,2.73,.07)
        for y in (1.33,1.42,3.8,3.88):
            box(gold,0,y,.14,1.43,.034,.081)
        for y in (1.92,2.61,3.3):
            for i,(c,w) in enumerate([(gold,.517),(BLUE,.45),(SEA,.34),(CREAM,.155)]):
                box(c,0,y,.14+s*(.045+.015*i),w,w,.018,pi/4)
    for i in range(-6,7):
        box(CREAM,.106*i,1.18,.14,.037,.274-.018*abs(i),.05)
    save_with_cutaway('river-standard',1.15)


def build(prefabs,objects,districts,place,dot,rect,tup):
    body(False,'river','ffecbc')
    loom()
    rack()
    vat()
    icons()
    standard()
    prefabs.extend([
        '(id: "river-standard", model: Some("models/river-standard.glb"), cutaway_model: Some("models/river-standard-low.glb"), sight_boxes: [(0.,1.1,0.,1.65,3.,0.43)], lamps: [(kind: Paper, position: (-1.18,3.43,0.), size: 0.7, lumens: 48000.), (kind: Paper, position: (1.18,3.43,0.), size: 0.7, lumens: 48000.)], parts: []),',
        '(id: "outfit-river", character: Some((head: Some("models/outfit-river-head.glb"), forearm: Some("models/cotton-wrap.glb"), foot: Some("models/sandals.glb"), body: "models/outfit-river.glb", arm: "models/outfit-river-arm.glb", thigh: "models/trousers.glb", shin: "models/calf.glb")), pick_size: Some((1.0,2.4,0.7)), parts: []),',
        '(id: "silk-rack", model: Some("models/silk-rack.glb"), depleted_model: Some("models/silk-empty.glb"), pick_size: Some((2.8,2.23,0.88)), parts: []),',
        '(id: "silk-loom", model: Some("models/silk-loom.glb"), pick_size: Some((2.86,2.1,1.86)), parts: []),',
        '(id: "river-vats", model: Some("models/river-vats.glb"), pick_size: Some((2.12,1.42,1.12)), parts: []),',
    ])
    districts.insert(0,'(id: "silk_landing", name: "Silk Landing", bounds: (-8.,-113.,8.,-97.), entry: (0.,-108.)),')
    for key,name,kind,x,z,r,yaw,action,detail in [
        ('sai','Sai','outfit-river',-2.35,-112.9,0,1.98,'talk_sai','A river of blue diamonds runs down the shoulder of her coat.'),
        ('silk_frame','Silk Rack','silk-rack',4.3,-109,1.17,-1.06,'take_silk','Pale skeins hang between two samples of dyed thread.'),
        ('indigo_vats','Indigo Vats','river-vats',4,-102.8,1.04,-1.85,'dip_silk','Blue flecks dot the rims of the earthenware jars.'),
        ('river_loom','River Loom','silk-loom',-4.4,-105.8,1.34,1.74,'weave_river','A shuttle rests on a row of blue and gold diamonds.'),
    ]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: {float(r)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(x,z,1.3,'ffdc57')
    for s in [-1,1]:
        place('court_lamp',3.7*s,-98.9,.44,-s*pi/2)
        place('banana-clump',6.35*s,-100.4,.6,s*1.2)
        dot(6.35*s,-100.4,1.7,'50743c')

        place('river-standard',5.6*s,-116,.53,-s*.47)
        place('river-standard',5.6*s,-135,.53,-s*.47)
        for z in (-122,-132,-105):
            x=s*(7.85 if z!=-105 else 9.25)
            place('tree',x,z,.84,s*1.1)
            dot(x,z,2.65,'487641')
        for z in (-117.07,-115,-106.5,-104.8,-135.85,-134.14):
            place('flower-pot',s*5.94,z,.38)
        for z in (-121.8,-133.7):
            place('banana-clump',s*5.88,z,.62,s*1.1)
