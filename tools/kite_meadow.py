"""Kite makers on the south road. The flying models pivot at the reel."""
from math import cos, pi, sin
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, box, face, gold, dark, lathe, rim, save, wood

cream, jade, rose, amber = 'fff0ba', '11998b', 'e33f53', 'ffb52b'


def paper(c, *pts):
    face(c, *pts)
    face(c, *reversed(pts))


def sail(name, color, accent):
    # A bowed, five-pointed star with a raised spine and gold edge binding.
    # The bridle knot is the origin. Wind moves the entire rigid sail.
    def pt(i, scale=1):
        a = i*pi/5
        r = (1.55 if i == 0 else 1.33) if i%2 == 0 else .69
        x, y = r*sin(a)*scale, r*cos(a)*scale
        return x, y, -.49*y-.24*scale
    for i in range(10):
        for a, b, c in [(1,.92,amber),(.92,.85,dark),(.85,.38,color if i%2 else accent),
                        (.38,.29,cream),(.29,0,amber if i%2 else rose)]:
            paper(c, pt(i,a),pt(i+1,a),pt(i+1,b),pt(i,b))
    for side in [-1,1]:
        x,y,z = pt(side*4)
        for i in range(13):
            u,v,w = x+side*.085*cos(i*.71), y-.135, z+.13
            paper([color,accent,cream][i//3%3], (x-.055,y,z),(x+.055,y,z),
                  (u+.055,v,w),(u-.055,v,w))
            x,y,z = u,v,w
    save(name)


def post(name, loaded):
    for s in [-1,1]:
        box(wood,s*.43,.57,0,.14,1.19,.14)
        for y in [.17,.85,1.12]:
            box(gold,s*.43,y,0,.165,.065,.165)
        lathe(amber,s*.43,1.17,0,[(0,.11),(.13,.08),(.25,0)],7)
    box(dark,0,.95,0,1.29,.1,.1)
    for i in range(-4,5):
        r = .33 if abs(i)==4 else (.26 if loaded else .11)
        box(rim if abs(i)==4 else cream,i*.08,.95,0,.076,r*1.65,r*1.65,pitch=i*.3)
    box(wood,0,.36,0,.91,.32,.1)
    box(jade if loaded else rose,0,.36,.056,.79,.23,.02)
    for x in [-.24,0,.24]:
        box(amber,x,.36,.077,.12,.12,.025,roll=pi/4)
    save(name)


def workshop():
    for s in [-1,1]:
        for z in [-.49,.49]:
            box(dark,s*.94,.41,z,.14,.85,.14)
        box(wood,s*1.08,1.22,-.52,.105,2.52,.105)
        lathe(gold,s*1.08,2.46,-.52,[(0,.13),(.16,.08),(.28,0)],8)
    for i in range(7):
        box(rim if i%2 else wood,0,.8,(i-3)*.19,2.47,.12,.18)
    for i in range(12):
        x = (i-5.5)*.23
        c = [rose,rose,amber,cream,amber,rose][i%6]
        box(c,x,2.32,-.31,.231,.06,.98,pitch=.28)
        paper(c,(x-.115,2.2,.16),(x+.115,2.2,.16),(x,1.93,.16))
    for i in range(5):
        box([cream,rose,jade,cream,amber][i],-.37,.88+i*.027,0,.81,.024,.75)
    for x,c in [(.32,rose),(.65,jade),(.98,amber)]:
        lathe(dark,x,.86,.24,[(0,.095),(.09,.14),(.21,.135)],8)
        lathe(c,x,1.07,.24,[(0,.12),(.02,.12)],8)
    for i in range(8):
        box('e9c375',.59,.89,-.45+i*.055,.92,.05,.046)
    save('kite-workshop')


def flowers():
    rng=Random(247)
    for i in range(44):
        x,z = rng.uniform(-2,2),rng.uniform(-.61,.61)
        h = rng.uniform(.21,.51)
        lathe('63943e',x,-.07,z,[(0,.11),(h,.022)],5)
        lathe(rng.choice([amber,rose,cream]),x,h-.09,z,[(0,.075),(.1,.14),(.16,.07)],7)
    save('kite-flowers')


def icon():
    image=Image.new('RGBA',(64,64))
    draw=ImageDraw.Draw(image)
    for x in [19,45]:
        line=[(x,39),(x+4,48),(x-2,56),(x+1,62)]
        draw.line(line,fill='#3b201b',width=6)
        draw.line(line,fill='#f7694d',width=3)
    pts=[(32,3),(39,19),(61,20),(45,32),(50,49),(32,39),(14,49),(19,32),(3,20),(25,19)]
    draw.polygon(pts,fill='#fcba29')
    for i,a in enumerate(pts):
        draw.polygon([a,pts[i-1],(32,27)],fill='#'+(rose if i%2 else amber))
    draw.line(pts+[pts[0]],fill='#371f21',width=3,joint='curve')
    draw.polygon([(32,18),(40,27),(32,36),(24,27)],fill='#129d91',outline='#fff0ba',width=2)
    image.save(OUT.parent/'ui'/'paper-kite.png')


def build(prefabs,objects,districts,place,rect,dot,tup):
    icon()
    workshop()
    flowers()
    post('kite-reel',True)
    post('kite-empty',False)
    box('e5c592',0,.5,0,.021,1,.021)
    save('kite-line')
    sail('kite-scarlet',rose,amber)
    sail('kite-jade',jade,cream)
    for name in ['kite-workshop','kite-flowers']:
        extra = 'pick_size: Some((2.5,2.4,1.4)),' if name=='kite-workshop' else ''
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra} parts: []),')
    for color in ['jade','scarlet']:
        reach = '(0.,4.1,-3.5)' if color == 'jade' else '(0.,3.5,-3.2)'
        tether = f'(line: "models/kite-line.glb", from: (0.,1.25,-1.5), to: {reach}, seconds: 2.4, start_pitch: -0.62)'
        part=f'(model: "models/kite-{color}.glb", pivot: (0.,1.,0.), radians: (0.063,0.14,0.085), period: 5.6, tether: Some({tether}))'
        prefabs.append(f'(id: "soaring-{color}", model: Some("models/kite-empty.glb"), idle_parts: [{part}], parts: []),')
        prefabs.append(f'(id: "launch-{color}", model: Some("models/kite-reel.glb"), depleted_model: Some("models/kite-empty.glb"), recovery_parts: [{part}], pick_size: Some((1.5,1.6,1.)), parts: []),')
    districts.insert(0,'(id: "kite_meadow", name: "Kite Meadow", bounds: (-21.,117.,21.,140.), entry: (0.,128.)),')
    for x,z in [(-15,122),(-11,118),(8,119),(15,129),(-14,137),(11,136)]:
        place('palm',x,z,.78,x*.57)
        dot(x,z,2.7,'3b763f')
    for s in [-1,1]:
        place('soaring-jade' if s<0 else 'soaring-scarlet',s*7,122,.62,-s*.48 if s<0 else .56)
        for x,z in [(4.6,120),(7.4,130),(4.7,135),(12,125)]:
            place('kite-flowers',s*x,z,0,s*.16)
            dot(s*x,z,1,'efa142')
    for x,z in [(-3.4,131),(-3.4,121),(3.4,121),(8.4,127)]:
        place('court_lamp',x,z,.43,pi/2 if x<0 else -pi/2)
    place('rice-granary',-12,128,3.12,.65)
    rect(-15,125,-9,131,'b76d35')
    for key,name,kind,x,z,yaw,radius,action,detail in [
        ('fon','Fon','outfit-marigold',-2.3,126.6,.85,0,'talk_fon','A paper star is tucked into her sash.'),
        ('kite_buyer','Chom','merchant',-3,129,.8,0,'trade_kites','Chom buys frames and finished pieces for the festival.'),
        ('kite_table','Kite Workshop','kite-workshop',4.5,126,-.65,1.15,'bind_kite','Strips of bamboo and three pots of lacquer.'),
        ('kite_paper','Meadow Paper Screen','saa-rack',6.6,128,-.97,1.19,'lift_paper','A sheet of mulberry paper dries in the wind.'),
        ('kite_bamboo','Meadow Bamboo','bamboo',-6.3,128.5,0,.79,'cut_bamboo','Thin stems for a light frame.'),
        ('kite_west','West Kite Reel','launch-scarlet',-3.6,124,.23,.55,'fly_kite','A full spool means the scarlet line is free.'),
        ('kite_east','East Kite Reel','launch-jade',3.6,123,-.23,.55,'fly_kite','A full spool means the jade line is free.'),
    ]:
        extra = ''
        if key == 'kite_table':
            extra = ' alternatives: ["make_bamboo_pins", "make_rain_ribs", "make_festival_kite", "make_padauk_canopy", "make_spirit_glider", "borrow_work_hammer"],'
        if key == 'kite_bamboo':
            extra = ' alternatives: ["borrow_hatchet"],'
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(radius)}, interaction: Some("{action}"),{extra} examine: Some("{detail}")),')
        dot(x,z,1.2,'ffd45b')
