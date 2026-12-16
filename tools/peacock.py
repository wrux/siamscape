"""Hatyai's fan makers and the peacock on the canal bank."""
from math import sin, cos, pi
from PIL import Image, ImageDraw
from geometry import OUT, box, face, lathe, save, gold, dark, wood

# Shared pattern for the bird's train, workshop sample and pack icons.
eye = [('ffcd4b',1), ('54c1ae',.75), ('235ad1',.56), ('122242',.33)]

def plume(x,y,z,a,length,width):
    def point(u,v,d=0):
        return (x+u*cos(a)+v*sin(a), y-u*sin(a)+v*cos(a), z+d)
    def silk(color,*points):
        # Thin feathers must remain visible from both sides as the camera orbits.
        face(color,*points)
        face(color,*reversed(points))

    for side in (-1,1):
        for i in range(8):
            def edge(j):
                f=j/8
                return point(side*width*sin(pi*f)**.65, length*f)
            silk('2ed7a2' if side==1 else '129678',point(0,length*i/8,.04),edge(i),edge(i+1),point(0,length*(i+1)/8,.04))
        for i in range(2,6):
            h=length*i/9
            silk('7ab772',point(0,h,.05),point(side*width*.85,h+length*.14,.045),point(0,h+.023,.05))
    for i,(color,r) in enumerate(eye):
        for sign in (1,-1):
            face(color,*(point(width*.65*r*cos(t*pi/6),length*(.755+.138*r*sin(t*pi/6)),sign*(.055+.005*i))
                         for t in range(0,12*sign,sign)))

def train(x,y,z,scale,n):
    for i in range(-n,n+1):
        a=i*1.28/n
        plume(x,y,z-.008*abs(i),a,scale*(1-.18*abs(a)),scale*.81/n)

def peacock(full):
    # River stones, toes, breast, swept neck and tiny crest.
    for x,y,z,r in [(0,0,0,.72),(-.68,0,.16,.36),(.53,0,-.13,.5)]:
        lathe('857568',x,y,z,[(0,r),(.27,r*.91),(.44,r*.48)],8)
    train(0,.84,-.18,2.04,8)
    for s in (-1,1):
        box('b88034',s*.12,.58,.16,.046,.38,.045)
        box(gold,s*.12,.455,.24,.065,.04,.23)
        lathe('1a716b',s*.19,.73,.09,[(0,.06),(.23,.18),(.48,.08)])
    lathe('09477b',0,.66,.18,[(0,.13),(.2,.31),(.42,.29),(.64,.13)])
    lathe('127f9e',0,1.04,.33,[(0,.22),(.35,.108),(.56,.117),(.63,.168),(.77,.13),(.81,.04)])
    for s in (-1,1):
        lathe('ffeabf',s*.123,1.67,.381,[(0,.041),(.068,.042)])
        lathe('182234',s*.14,1.683,.403,[(0,.032),(.042,.032)])
    for i in range(-1,2):
        box(dark,.056*i,1.91,.32,.018,.21,.018,roll=-i*.51)
        lathe('42b9ae',.106*i,1.99,.32,[(0,.038),(.08,.05)])
    tip=(0,1.64,.68)
    face('ffbd4e',(-.09,1.72,.44),(.09,1.72,.44),tip)
    face('c68732',(-.09,1.72,.44),tip,(0,1.61,.44),(.09,1.72,.44))
    if full:
        for i in range(3):
            plume(.19,.14,.81+i*.085,.67+i*.24,1.15,.18)
    save('peacock' if full else 'peacock-rest')

def workshop():
    for x in (-1,1):
        for z in (-.44,.44):
            box(wood,x,.54,z,.18,1.08,.18)
            box(gold,x,.23,z,.2,.06,.2)
    box(dark,0,.92,0,2.5,.24,1.16)
    box('b2532d',0,1.09,0,2.66,.13,1.28)
    box('ab2826',0,.92,0,1.3,.54,1.33)
    for s in (-1,1):
        box(gold,0,.7,s*.674,1.3,.052,.025)
        for j in range(-3,4):
            box('ffcf68',j*.175,.91,s*.674,.106,.106,.02,roll=pi/4)
        lathe('ac6932',s*.98,1.16,0,[(0,.15),(.31,.21),(.36,.175)])
        for i in range(-1,2):
            plume(s*.98,1.45,.03*i,i*.41,.59,.11)
    train(0,1.31,0,1.14,5)
    lathe(gold,0,1.16,0,[(0,.1),(.28,.12)])
    save('fan-table')

def trail():
    lathe('c58c55',0,.022,0,[(0,1.26),(.119,1.08)],11)
    for i in range(3):
        x,z=.77-i*.64,(-1)**i*.23
        for j in (-1,0,1):
            a=j*.63
            u,v=x-.46*cos(a),z+.46*sin(a)
            face('391c18',(x+.05,.17,z+.077),(x+.05,.17,z-.077),(u,.17,v))
        lathe('391c18',x,.149,z,[(0,.12),(.022,.091)],8)
    plume(-.55,.15,-.54,-.54,1.07,.19)
    save('bird-trail')

def icons():
    for name,n in [('shed-plumes',1),('dance-fan',4)]:
        im=Image.new('RGBA',(128,128))
        d=ImageDraw.Draw(im)
        d.line((64,75,64,120),'#e7a231',11)
        for i in sorted(range(-n,n+1),key=abs,reverse=True):
            a=i*(.4 if n==1 else .31)
            w=19 if n==1 else 11
            def point(u,v):
                return (64+u*cos(a)+v*sin(a),102+u*sin(a)-v*cos(a))
            length=96-abs(a)*32
            d.polygon([point(w*cos(t*pi/12),length*(1+sin(t*pi/12))/2) for t in range(24)],
                      '#1f9f87','#122f35',3)
            d.line((point(0,2),point(0,length*.72)),'#b7df8b',3)
            x,y=point(0,length*.73)
            for color,r in eye:
                h=w*r*.84
                d.ellipse((x-h,y-h,x+h,y+h),'#'+color)
        d.ellipse((52,91,76,110),'#da522b','#ffc456',4)
        im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/f'{name}.png')

def build(prefabs,objects,dot,tup):
    icons()
    trail()
    workshop()
    peacock(True)
    peacock(False)
    for name,size,extra in [('bird-trail',(2.1,.77,1.55),''),
                            ('fan-table',(2.65,2.37,1.38),''),
                            ('peacock',(2.75,2.62,1.7),'depleted_model: Some("models/peacock-rest.glb"),')]:
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), pick_size: Some({tup(*size)}), {extra} parts: []),')
    for key,name,kind,x,z,r,yaw,action,detail in [
        ('naree','Naree','outfit-jade',-126,524,0,-2.29,'talk_fan','Gold thread glints on her dancing cuffs.'),
        ('market_prints','Bird Tracks','bird-trail',-132,522,0,0,'read_prints','Three long toes point towards the canal.'),
        ('canal_bird','Peacock','peacock',-149,521,.85,.58,'find_plumes','A peacock spreads his train in the shade of a palm.'),
        ('fan_table','Fan Bench','fan-table',-124,522,1.18,-.55,'make_fan','A silk binding holds the feathers in an arc.'),
    ]:
        extra = ''
        if key == 'fan_table':
            extra = ' alternatives: ["make_teak_frame", "make_ceremonial_fan", "borrow_work_hammer"],'
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(r)}, interaction: Some("{action}"),{extra} examine: Some("{detail}")),')
        dot(x,z,1.42,'ffdc57')
