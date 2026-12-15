"""Leaf-folding benches and candle floats on the southeast Sukhothai pond."""
from math import cos, sin, pi
from PIL import Image, ImageDraw
from geometry import OUT, dark, wood, gold, rim, box, lathe, lamp, face, save, verts

leaf, lime, jade, pink, cream = '24774d', '9ccb49', '0f594b', 'f05289', 'fff1b9'


def float_basket(x, y, z, scale, lit=False):
    def ring(c, profile):
        lathe(c,x,y,z,[(h*scale,r*scale) for h,r in profile],16)
    ring(jade,[(0,.48),(.16,.65),(.25,.6)])
    ring(gold,[(.1,.61),(.14,.64)])
    ring('f5ad21',[(.25,.5),(.31,.46)])
    for i in range(16):
        a = i*pi/8
        def point(h, r, da=0):
            return x+scale*r*cos(a+da), y+h*scale, z+scale*r*sin(a+da)
        for h,r,c,d in [(.6,.8,leaf,lime),(.55,.49,pink,'ffa5bb')]:
            crest = point(h,r)
            rib = point(.31,r*.96)
            for s,col in [(-1,c),(1,d)]:
                pts = [point(.14,r*.74),point(.27,r*.84,s*.26),crest,rib]
                face(col,*pts)
                face(col,*reversed(pts))
    ring(cream,[(.31,.095),(.86,.082)])
    ring(dark,[(.86,.02),(.94,.02)])
    if lit:
        flame = len(verts)
        ring('ff8022',[(.9,.04),(1.,.14),(1.17,.085),(1.36,0)])
        ring('fff594',[(.94,.11),(1.02,.145),(1.17,0)])
        return flame


def models():
    flame = float_basket(0,0,0,1,True)
    save('candle-float', glow_from=flame)
    for full in [False, True]:
        for x in [-.98,.98]:
            for z in [-.4,.4]:
                box(dark,x,.37,z,.14,.76,.14)
                box(gold,x,.18,z,.16,.06,.16)
            box(wood,x,1.46,-.54,.12,3,.12)
            lamp(x,2.32,-0.51,.75)
        box(rim,0,2.86,-.54,2.52,.12,.14)
        for i in range(9):
            x = (i-4)*.2
            box([pink,cream,gold][i%3],x,2.7-.012*(16-(i-4)**2),-.54,.17,.17,.08,roll=pi/4)
        for j in range(6):
            box(wood if j%2 else rim,0,.82,(j-2.5)*.19,2.56,.14,.18)
        for k in range(5):
            box([leaf,lime,jade][k%3],-.66,.93+.05*k,0,.92,.052,.64,roll=.04*k)
        if full:
            float_basket(.49,.91,0,.82)
        save('leaf-bench' if full else 'leaf-rest')
    for active in [False,True]:
        for i in range(9):
            box(wood if i%2 else rim,0,.17,(i-2)*.28,2.36,.18,.27)
        for x in [-1.04,1.04]:
            for z in [-.54,1.59]:
                lathe(dark,x,-.26,z,[(0,.14),(1.09,.14)],8)
                lathe(gold,x,.69,z,[(0,.15),(.09,.15)],8)
                lathe('cc4f37',x,.83,z,[(0,.08),(.08,.18),(.16,.12),(.26,0)],8)
        if active:
            for x in [-1.04,1.04]:
                lathe(cream,x,1.02,1.59,[(0,.06),(.25,.06)])
        save('float-pier-lit' if active else 'float-pier')


def icon():
    image = Image.new('RGBA',(64,64))
    draw = ImageDraw.Draw(image)
    ink = '#30202c'
    draw.ellipse((6,28,58,58),fill='#'+jade,outline=ink,width=3)
    draw.ellipse((8,28,56,46),fill='#'+gold,outline=ink,width=2)
    draw.rectangle((28,17,36,39),fill='#'+cream,outline=ink,width=2)
    draw.polygon([(31,1),(39,12),(37,19),(26,19),(25,12)],fill='#ff9621',outline=ink,width=2)
    draw.ellipse((29,10,34,16),fill='#ffff96')
    for i in range(5):
        x = 8+i*12
        y = 41-2*(i-2)**2
        draw.polygon([(x-8,y),(x-6,y-13),(x+8,y),(x,y+10)],fill='#'+pink,outline=ink,width=2)
        draw.polygon([(x-7,y+2),(x+1,y-5),(x+8,y+2),(x,y+14)],fill='#'+lime,outline=ink,width=2)
        draw.line((x,y,x,y+10),fill='#'+leaf,width=3)
    image.save(OUT.parent/'ui'/'krathong.png')


def build(prefabs, objects, districts, place, dot, tup):
    models()
    icon()
    lights = ','.join(f'(kind: Paper, position: ({x},2.32,-0.51), size: 0.75, lumens: 38000.)' for x in [-.98,.98])
    flames = ','.join(f'(kind: Flame, position: ({x},1.36,1.59), size: 0.33, lumens: 48000.)' for x in [-1.04,1.04])
    prefabs.append(f'(id: "leaf-bench", model: Some("models/leaf-bench.glb"), depleted_model: Some("models/leaf-rest.glb"), lamps: [{lights}], pick_size: Some((2.5,2.8,1.24)), parts: []),')
    part = '(model: "models/candle-float.glb", pivot: (0.,0.08,2.9), lamps: [(kind: Flame, position: (0.,1.07,0.), size: 0.6, lumens: 23000., reflection: true)], travel: Some((1.4,0.,7.6)), radians: (0.058,0.24,0.08), period: 4.6)'
    prefabs.append(f'(id: "float-pier", model: Some("models/float-pier.glb"), depleted_model: Some("models/float-pier-lit.glb"), recovery_parts: [{part}], recovery_lamps: [{flames}], pick_size: Some((2.5,1.4,2.6)), parts: []),')
    districts.insert(0,'(id: "lotus_landing", name: "Lotus Landing", bounds: (-115.,-253.,-102.,-232.), entry: (-111.,-247.)),')
    for key,name,kind,x,z,yaw,radius,action,detail in [
        ('nok_landing','Nok','outfit-marigold',-112.8,-246.8,1.5,0,'talk_nok','A loop of jasmine hangs from her wrist.'),
        ('leaf_west','West Leaf Bench','leaf-bench',-114,-250,.38,1.13,'fold_float','Folded banana leaves surround a bed of marigolds.'),
        ('leaf_east','East Leaf Bench','leaf-bench',-106,-250,-.38,1.13,'fold_float','A fresh candle means the table is ready.'),
        ('lotus_pier','Candle Landing','float-pier',-111,-244.65,0,1.06,'launch_float','A short teak pier points towards the far bank.'),
    ]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(radius)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(x,z,1.1,'ffcf4c')
    for x,z in [(-115,-253),(-104,-253),(-103,-245)]:
        place('banana-clump',x,z,.62,x*.25)
        dot(x,z,1.6,'457735')
    for x in [-113.4,-108.6]:
        place('flower-pot',x,-244.8,.36)
