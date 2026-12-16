"""Carvers' Grove in Lamphun. Tree crowns, coppiced stumps and workshop displays."""
from math import sin, cos, pi
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, face, box, lathe, lamp, foliage, save, wood, dark, rim, gold, verts

red, cream, jade = 'ba3827','ffe1a0','218879'


def branch(a,b,width,color):
    x,y,z=a
    u,v,w=b
    for i in range(7):
        def point(x,y,z,r,j):
            return (x+r*cos(j*2*pi/7),y,z+r*sin(j*2*pi/7))
        face(color,point(x,y,z,width,i),point(u,v,w,width*.58,i),
             point(u,v,w,width*.58,i+1),point(x,y,z,width,i+1))


def low_tree(name, bark, colors, radius):
    # Living shoots distinguish an obscuring tree from a felled one.
    rng=Random(name)
    lathe(bark,0,-.1,0,[(0,radius*1.6),(.48,radius),(1.05,radius*.84)],9)
    for i in range(7):
        x,z=cos(i*2.4),sin(i*2.4)
        branch((0,.48,0),(.86*x,.02,.86*z),radius*.55,bark)
        if i%2==0:
            branch((0,.56,0),(.45*x,.88,.45*z),.09,bark)
            foliage(rng,.45*x,.88,.45*z,.32,colors[i//3])
    foliage(rng,0,.98,0,.4,colors[2])
    save(name+'-low')


def tree_sight(model, height, width):
    base=1.6 if model=='wood-pine' else round(height*.65-width*.23,2)
    return (f'cutaway_model: Some("models/{model}-low.glb"), '
            f'sight_boxes: [(0.,0.,0.,0.8,{float(height)},0.8),'
            f'(0.,{base},0.,{width},{round(height+1.6-base,2)},{width})], ')


def tree(teak):
    rng=Random(38 if teak else 62)
    name='grove-teak' if teak else 'paper-mulberry'
    bark='744534' if teak else '96603e'
    colors=['35654c','508145','80a949'] if teak else ['69982f','92bb40','b9cf56']
    h=4.6 if teak else 3.15
    radius=.39 if teak else .26
    low_tree(name,bark,colors,radius)
    for standing in [False,True]:
        lathe(bark,0,-.1,0,[(0,radius*1.6),(.42,radius),(.63,radius*.92)],9)
        for i in range(7):
            a=2*pi*i/7
            def root(r,y,d=0):
                return cos(a+d)*r,y,sin(a+d)*r
            face(wood,root(radius,.46),root(radius,.01,-.5),root(radius,.01,.5))
            for side in (-1,1):
                pts=[root(radius,.46),root(radius,.01,.5*side),root(.9,.025)]
                face(wood if side<0 else bark,*(pts if side>0 else reversed(pts)))
        if not standing:
            for j,c in enumerate([cream,rim,'efb868',wood]):
                lathe(c,0,.53,0,[(0,radius*(.87-.21*j)),(.008*(j+1),radius*(.87-.21*j))],9)
            for i in range(12):
                box(rim if i%2 else cream,rng.uniform(-.8,.8),.04,rng.uniform(-.7,.7),.12,.02,.06,roll=i)
            save(name+'-stump')
            continue
        lathe(bark,0,0,0,[(.49,radius*.94),(h*.62,radius*.72),(h,.11)],9)
        for i in range(7):
            a=i*2.4
            r=(1.14 if teak else .83)*rng.uniform(.84,1.16)
            x,z=r*cos(a),r*sin(a)
            y=h*(.67+i*.061)
            branch((0,y-1.14,0),(x,y,z),.16,bark)
            foliage(rng,x,y,z,r*.93,colors[i//3])
            foliage(rng,x*.92,y+.36,z*.92,r*.78,colors[min(2,i//3+1)])
            for j in range(6):
                b=j*pi/3
                xx,zz=x+.86*r*cos(b),z+.86*r*sin(b)
                lathe(cream if teak else 'aa2740',xx,y-.08,zz,[(0,.027),(.09,.07),(.15,.02)],5)
        foliage(rng,0,h*1.14,0,r*1.18,colors[2])
        save(name)


def elephant(y):
    for x in [-.27,.27]:
        for z in [-.18,.18]:
            lathe(wood,x,y,z,[(0,.117),(.36,.095)],8)
            lathe(gold,x,y+.045,z,[(0,.122),(.048,.122)],8)
    lathe(rim,0,y,0,[(.22,.31),(.39,.48),(.66,.43),(.8,.27)],10)
    lathe(jade,0,y+.48,0,[(0,.486),(.21,.427)],10)
    lathe(gold,0,y+.51,0,[(0,.488),(.04,.48)],10)
    lathe(rim,-.41,y,0,[(.39,.19),(.61,.32),(.88,.2),(.94,.1)],9)
    for s in [-1,1]:
        box(wood,-.32,y+.67,s*.29,.32,.39,.07,roll=.38)
        box(dark,-.598,y+.7,s*.218,.064,.064,.064)
    branch((-.59,y+.64,0),(-.83,y+.31,0),.145,rim)
    branch((-.83,y+.31,0),(-1.,y+.48,0),.09,rim)


def workstations():
    for x in [-1.12,1.12]:
        for z in [-.48,.48]:
            box(dark,x,.41,z,.15,.85,.15)
        box(wood,x,1.48,-.57,.14,3,.14)
        lamp(x,2.17,-.58,.89)
    box(gold,0,2.92,-.56,2.78,.12,.18)
    for i in range(13):
        box(red if i%2 else jade,(i-6)*.195,2.71,-.56,.19,.34,.09)
    for j in range(7):
        box(rim if j%2 else wood,0,.84,(j-3)*.19,2.76,.14,.18)
    elephant(.92)
    for i,c in enumerate([red,jade,gold]):
        lathe(c,.91,.93,(i-1)*.39,[(0,.13),(.18,.17),(.22,.12)],8)
    save('carving-table')
    lathe(wood,0,0,0,[(0,1.04),(.13,1.17),(.93,.96),(1.,1.07)],12)
    for y,r in [(.17,1.18),(.8,1.03)]:
        lathe(dark,0,y,0,[(0,r),(.09,r)],12)
    lathe('dec489',0,1,0,[(0,.92),(.02,.92)],12)
    for x in [-.59,.59]:
        box(rim,x,1.54,0,.085,.1,1.34,pitch=.62)
        box(wood,x,1.44,-.47,.1,.91,.11)
        box(wood,x,1.09,.48,.1,.21,.11)
    box(cream,0,1.54,0,1.12,.06,1.32,pitch=.62)
    for z in [-.52,.52]:
        box(wood,0,1.55+.71*z,-z,1.26,.12,.09)
    for j in range(8):
        z=(j-3.5)*.117
        box('e8c384',0,1.58-.71*z,z,1.09,.013,.017,pitch=.62)
    save('paper-vat')
    for full in [False,True]:
        for j,c in enumerate([dark,rim,red,gold]):
            box(c,0,.14+j*.25,0,2.8-j*.25,.27,1.84-j*.17)
        for x in [-1.14,1.14]:
            box(red,x,1.62,-.55,.17,3.23,.17)
            lamp(x,2.52,-.39,.85)
        for i in range(6):
            box(gold if i%2 else red,0,3.04+i*.16,-.49,3.35-i*.5,.19,1.85-i*.21)
        lathe(gold,0,3.98,-.49,[(0,.19),(.23,.1),(.6,0)])
        if full: elephant(1.04)
        save('elephant-shrine' if full else 'grove-shrine')
    for lit in [False,True]:
        for i in range(10):
            a=i*pi/5
            lathe('72574a',.76*cos(a),0,.76*sin(a),[(0,.27),(.29,.24),(.38,.16)],7)
        for z in [-.3,0,.3]:
            box(dark,0,.18,z,1.13,.23,.21)
        if lit:
            start=len(verts)
            for i in range(7):
                lathe('ffac26' if i%2 else 'f75e16',.33*cos(i),.25,.33*sin(i),[(0,.17),(.28,.23),(.64+.19*sin(i*2),0)],6)
            lathe('fff08a',0,.28,0,[(0,.25),(.6,.24),(1.06,0)],8)
            save('grove-fire',glow_from=start)
        else: save('grove-embers')


def icons():
    ink='#321f23'
    for name in ['mulberry-wood','teak-log','teak-elephant']:
        im=Image.new('RGBA',(64,64))
        d=ImageDraw.Draw(im)
        if name=='teak-elephant':
            for x in [22,45]:
                d.rounded_rectangle((x,34,x+11,58),3,fill='#ac5931',outline=ink,width=3)
                d.rectangle((x+2,50,x+9,53),fill='#ffc34f')
            d.ellipse((14,10,61,48),fill='#c46f33',outline=ink,width=3)
            d.polygon([(29,10),(46,10),(49,29),(39,39),(28,31)],fill='#169d93',outline='#ffd357',width=3)
            d.line([(14,26),(10,45),(4,40)],ink,11)
            d.line([(14,26),(10,45),(4,40)],'#d27a35',6)
            d.ellipse((6,9,32,35),fill='#e89049',outline=ink,width=3)
            d.ellipse((20,11,34,31),fill='#ad5428',outline=ink,width=2)
            d.ellipse((11,20,15,24),fill=ink)
        else:
            for x,y,r in ([(18,46,14)] if name=='teak-log' else [(12,39,8),(24,49,8),(13,52,8)]):
                for j in range(28,-1,-1):
                    d.ellipse((x+j-r,y-j-r,x+j+r,y-j+r),fill='#a05632',outline=ink,width=2)
                for dy in [-5,2,7]:
                    d.line((x+7,y+dy,x+30,y+dy-23),'#dc8a47',2)
                d.ellipse((x-r,y-r,x+r,y+r),fill='#ffce80',outline=ink,width=3)
                d.ellipse((x-r//2,y-r//2,x+r//2,y+r//2),outline='#aa532f',width=2)
            if name=='mulberry-wood':
                d.polygon([(26,29),(18,17),(26,3),(36,12),(34,21),(50,17),(43,30)],fill='#9acc37',outline=ink,width=2)
                d.ellipse((34,22,42,34),fill='#c22b45',outline=ink,width=2)
        im.save(OUT.parent/'ui'/(name+'.png'))


def build(prefabs,objects,districts,place,dot,tup):
    tree(False)
    tree(True)
    workstations()
    icons()
    rng=Random(762)
    # Coarse ground cover softens the straight edge of the town paving.
    for i in range(32):
        x,z=rng.uniform(-1.6,1.6),rng.uniform(-.55,.55)
        for j,c in enumerate(['4b7537','88a045','abb643']):
            a=i+j*2.1
            u,w=cos(a),sin(a)
            h=rng.uniform(.24,.6)
            pts=[(x,0,z),(x+.22*u-.09*w,h*.62,z+.22*w+.09*u),
                 (x+h*u,h,z+h*w),(x+.22*u+.09*w,h*.62,z+.22*w-.09*u)]
            face(c,*pts)
            face(c,*reversed(pts))
        if i%3==0:
            lathe('ffb12c',x,.28,z,[(0,.04),(.08,.1),(.15,.04)],6)
    save('grove-grass')
    prefabs.append('(id: "grove-grass", model: Some("models/grove-grass.glb"), parts: []),')
    for x,z in [(-281,-389),(-285,-391),(-287,-387),(-289,-380),(-284,-377),(-282,-375),(-276,-392),(-271,-393)]:
        place('grove-grass',x,z,0,rng.uniform(-1,1))
    districts.insert(0,'(id: "carvers", name: "Carvers\' Grove", bounds: (-291.,-395.,-268.,-375.), entry: (-278.,-384.)),')
    for model,empty,size in [
        ('grove-teak','grove-teak-stump',(1.6,4.7,1.6)),
        ('paper-mulberry','paper-mulberry-stump',(1.6,3.2,1.6)),
        ('grove-shrine','elephant-shrine',(2.9,3.6,1.9)),
        ('grove-embers','grove-fire',(2.,1.,2.)),
        ('carving-table',None,(2.8,2.8,1.4)),
        ('paper-vat',None,(2.1,1.8,2.1))]:
        extra=f'depleted_model: Some("models/{empty}.glb"), ' if empty else ''
        if model in ('grove-teak','paper-mulberry'):
            extra+=tree_sight(model,size[1],5.0 if model=='grove-teak' else 3.6)
        if model=='grove-embers':
            extra+='recovery_lamps: [(kind: Flame, position: (0.,0.76,0.), size: 0.8, lumens: 36000.)], '
        if model in ['grove-shrine','carving-table']:
            extra+='lamps: ['+','.join(f'(kind: Flame, position: ({x},2.36,-0.48), size: 0.45, lumens: 12000.)' for x in [-1.12,1.12])+'], '
        prefabs.append(f'(id: "{model}", model: Some("models/{model}.glb"), {extra}pick_size: Some({tup(*size)}), parts: []),')
    def station(key,name,kind,x,z,r,action,hint,yaw=0,alternative=None):
        extra=f'alternatives: ["{alternative}"], ' if alternative else ""
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, yaw: {float(yaw)}, collision_radius: {float(r)}, interaction: Some("{action}"), {extra}examine: Some("{hint}")),')
        dot(x,z,1.6,'508145' if r < 1 else 'ffdc57')
    for i,(x,z) in enumerate([(-282,-387),(-286,-389),(-287,-379),(-282,-377)]):
        station(f'mulberry_{i}','Paper Mulberry','paper-mulberry',x,z,.7,'cut_mulberry','The inner bark makes fine writing paper.',i*1.4,'borrow_hatchet')
    for i,(x,z) in enumerate([(-277,-392),(-271,-391),(-272,-377)]):
        station(f'teak_{i}','Golden Teak','grove-teak',x,z,.84,'gather_teak','At Woodcutting 5, take logs to the carving table.',i*1.7,'borrow_hatchet')
    station('grove_vat','Paper Vat','paper-vat',-279,-388,1.1,'pulp_mulberry','A fine screen lifts paper from a bath of mulberry pulp.')
    station('grove_table','Carving Table','carving-table',-274,-387,1.24,'carve_elephant','A small teak elephant stands among the lacquer pots.',-.3,'bind_tiger')
    station('grove_fire','Grove Hearth','grove-embers',-280,-380,1.,'light_mulberry','Burn mulberry wood here for Firemaking experience.')
    station('grove_altar','Elephant Shrine','grove-shrine',-269,-383,1.37,'offer_elephant','Leave a carved teak elephant for the travellers who follow.',-1.35)
    for x,z in [(-284,-391),(-276,-378),(-270,-388),(-288,-383),(-274,-391)]:
        place('kite-flowers',x,z,0,x*.13)
