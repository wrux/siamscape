"""Roadside mineral workshops. Balance and recipes live in gameplay.ron."""
from math import sin, cos, pi, atan2, hypot
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, lathe, box, save, save_with_cutaway, painted_face

# Key, field label, product, location of workshop, direction away from the road, palette.
SITES = [
    ('limestone','Limestone','plaster',6,-77,1,0,'e9dbac','a69976'),
    ('iron_sand','Iron Sand','iron_fitting',-122,-217,1,0,'d28453','883d2c'),
    ('silver','Silver','silver_wire',-262,-406,-1,0,'e1f5fc','7791ae'),
    ('coal','Coal','steel_fitting',-122,480,1,0,'566072','202032'),
    ('gold','Gold','gold_leaf',-494,-648,0,-1,'ffdf55','cb701d'),
    ('blue_ore','Blue Ore','blue_ingot',-250,-565,1,0,'46c7ff','244aab'),
    ('star_stone','Star Stone','inlaid_bell',-122,-601,1,0,'fb93bb','8c3d78'),
    ('temple_crystal','Temple Crystal','shrine_chime',109,-520,0,-1,'87ffcd','238675'),
]


def icon(key, light, dark, product=False):
    image=Image.new('RGBA',(32,32))
    draw=ImageDraw.Draw(image)
    ink='#221b26'
    def poly(points,c):
        draw.polygon(points,fill=c,outline=ink)
    if key=='work_hammer':
        draw.line((5,28,21,8),ink,6)
        draw.line((5,28,21,8),'#db8a48',3)
        poly([(10,7),(16,1),(30,13),(24,20)],dark)
        poly([(10,7),(16,1),(21,5),(15,11)],light)
    elif not product:
        for x,y,h in [(11,24,20),(21,25,15),(15,29,12)]:
            poly([(x-8,y-5),(x-4,y-h),(x+3,y-h-2),(x+8,y-6),(x+2,y)],dark)
            poly([(x-8,y-5),(x-4,y-h),(x+3,y-h-2),(x+1,y-6)],light)
            draw.line((x-4,y-h+1,x+2,y-h-1),'#fff5de')
    elif key in ('iron_fitting','steel_fitting','silver_wire'):
        for y in ([14,18,22] if key=='silver_wire' else [17]):
            draw.ellipse((3,y-10,29,y+9),dark,ink)
            draw.arc((5,y-8,27,y+7),165,324,light,3)
            draw.ellipse((10,y-4,22,y+3),(0,0,0,0),ink)
    elif key in ('inlaid_bell','shrine_chime'):
        draw.ellipse((12,2,20,10),light,ink)
        draw.ellipse((13,22,19,29),'#edaf38',ink)
        poly([(4,24),(9,18),(10,9),(16,6),(22,9),(23,18),(28,24)],dark)
        draw.line((13,11,11,19),light,3)
        draw.line((7,22,25,22),'#ffca57',2)
    elif key=='plaster':
        draw.ellipse((3,9,29,24),light,ink)
        poly([(2,16),(30,16),(24,26),(9,26)],'#bd6542')
        draw.line((5,18,27,18),'#ffbf6c',2)
    else:
        for y in (0,5,10):
            poly([(2,13+y),(17,5+y),(30,9+y),(30,14+y),(14,21+y),(2,18+y)],dark)
            poly([(2,13+y),(17,5+y),(30,9+y),(14,17+y)],light)
    image.save(OUT.parent/'ui'/f'{key}.png')


def yard():
    """Local +X leads from the road to the rock face, with the merchant at -Z."""
    rng=Random(63)
    def soil(x,z):
        # Charcoal at the kiln, pale stone dust at the face, ragged grass edge.
        r=hypot((x-1.55)/5.65,z/6.4)
        c=(101,81,64) if hypot(x,z)<1.55 else (161,132,98) if x<2.4 else (145,123,105)
        t=min(1,max(0,(r-.72)*3.65))
        noise=9*sin(7*x+z)+5*cos(6*z-x)
        return tuple(int(a*(1-t)+b*t+noise) for a,b in zip(c,(126,135,82)))
    last=None
    for k in range(12):
        ring=[]
        for i in range(40):
            a=2*pi*i/40
            r=k/11*rng.uniform(.94,1.05)
            ring.append((1.55+5.65*r*cos(a),.034,6.4*r*sin(a)))
        if last:
            for i in range(40):
                painted_face(soil,last[i-1],last[i],ring[i],ring[i-1])
        last=ring
    for i in range(110):
        x,z=rng.uniform(-2,6),rng.uniform(-4,4)
        r=rng.uniform(.04,.19) if x>2 else rng.uniform(.025,.078)
        lathe(rng.choice(['836e5b','b59771','574743','c6ab82']),x,.032,z,[(0,r),(r*.55,.68*r)],5)
    for x in (-1.45,1.45):
        lathe('794025',x,0,-4.2,[(0,.115),(3.17,.082)],8)
        for y in (.14,2.36,2.89):
            lathe('e1ac58',x,y,-4.2,[(0,.126),(.08,.126)],8)
        lathe('a93e21',x,2.06,-4.2,[(0,.08),(.11,.174),(.34,.174),(.43,.08)],8)
        lathe('f3b94d',x,2.21,-4.2,[(0,.18),(.1,.18)],8)
    box('65301e',0,2.77,-4.2,3.8,.16,.16)
    for i in range(13):
        x=(i-6)*.285
        c=['214d50','286963','dbaf63','286963'][i%4]
        box(c,x,2.82,-4.24,.288,.066,1.88,0,.28)
        box(c,x,2.45,-3.34,.286,.28,.055)
        box('f1bc59',x,2.31,-3.34,.285,.045,.056)
    for x,z in [(-1.08,-3.7),(1.12,-3.7),(1.58,-3.18)]:
        lathe('af6b30',x,.03,z,[(0,.31),(.56,.43)],12)
        for y in (.1,.25,.4,.54):
            lathe('e4a857',x,y,z,[(0,.314+y*.22),(.037,.32+y*.22)],12)
        for i in range(9):
            a=i*2.4
            lathe(['63595b','493d39','80736a'][i%3],x+.23*cos(a),.52,z+.23*sin(a),[(0,.16),(.13,.13),(.21,.04)],6)
    save_with_cutaway('mineral-yard',2.02)


def build(prefabs,objects,districts,dot,tup):
    icon('work_hammer','#e6e0ce','#647382')
    box('9a5d39',0,0,0,0.065,0.65,0.065)
    box('495165',0,0.28,0,0.38,0.16,0.17)
    for side in (-1,1):
        box('bbc6c8',side*0.19,0.28,0,0.06,0.18,0.19)
    save('work-hammer')
    yard()
    prefabs.append('(id: "mineral-yard", model: Some("models/mineral-yard.glb"), cutaway_model: Some("models/mineral-yard-low.glb"), sight_boxes: [(0.,2.29,-4.2,3.8,0.94,2.)], parts: []),')
    groups=[]
    for key,name,product,x,z,u,v,light,dark in SITES:
        objects.append(f'(id: "yard_{key}", name: "{name} Works", prefab: "mineral-yard", position: {tup(x,0,z)}, yaw: {atan2(-v,u)}),')
        icon(key,'#'+light,'#'+dark)
        icon(product,'#b3ccde' if key=='coal' else '#'+light,'#'+dark,True)
        for i in range(6):
            a=i*2.4
            cx,cz=cos(a)*.64,sin(a)*.59
            h=.85+i*.085
            lathe(['756965','887c76','5e5554'][i%3],cx,0,cz,[(-.15,.53),(.39,.66),(.64,.6),(h,.31)],7)
            for j in range(3):
                b=a+j*2.094
                tip=.55 if key in ('star_stone','temple_crystal') else .28
                lathe([light,dark,light][j],cx+.17*cos(b),h-.06,cz+.17*sin(b),
                      [(0,.17),(.14,.15),(tip-j*.046,.04)],5)
        save('seam-'+key)
        prefabs.append(f'(id: "seam-{key}", model: Some("models/seam-{key}.glb"), depleted_model: Some("models/spent-ore.glb"), pick_size: Some((2.4,1.7,2.4)), parts: []),')
        for i,s in enumerate((-1,1)):
            pos=tup(x+4*u+s*2*v,0,z+4*v-s*2*u)
            objects.append(f'(id: "seam_{key}_{i}", name: "{name} Deposit", prefab: "seam-{key}", position: {pos}, interaction: Some("mine_{key}"), alternatives: ["borrow_pickaxe"], collision_radius: 1.15),')
        groups.append(f'["seam_{key}_0", "seam_{key}_1"],')
        objects.append(f'(id: "forge_{key}", name: "{name} Kiln", prefab: "kiln", position: {tup(x,0,z)}, interaction: Some("make_{product}"), alternatives: ["borrow_work_hammer"], collision_radius: 1.15),')
        objects.append(f'(id: "buyer_{key}", name: "{name} Merchant", prefab: "merchant", yaw: {atan2(-v,u)}, position: {tup(x+3.5*v,0,z-3.5*u)}, interaction: Some("trade_{key}"), collision_radius: 0.55),')
        districts.insert(0,f'(id: "works_{key}", name: "{name} Works", bounds: {tup(x-7,z-7,x+7,z+7)}, entry: {tup(x-2*u,z-2*v)}),')
        dot(x,z,2,light)
    return groups
