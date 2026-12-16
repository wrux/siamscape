"""Shared meshes and placement for the rice road south of Chiang Mai."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, lathe, box, face, lamp, save, save_with_cutaway, gold, wood, dark, rim


def paddy(ripe):
    rng = Random(42+ripe)
    # The border is a low earthen bund. Open lanes between plots remain walkable.
    box('916637',0,0,0,12,.18,10)
    box('729693' if not ripe else '908d48',0,.09,0,11.6,.04,9.6)
    for s in [-1,1]:
        box('979647',s*5.87,.155,0,.28,.19,10)
        box('999847',0,.155,s*4.88,11.6,.19,.26)
    if ripe:
        save('golden-paddy')
        for cut in (False, True):
            stalks(rng, True, cut)
            save('rice-stubble' if cut else 'rice-patch')
    else:
        stalks(rng, False, False)
        save('green-paddy')


def stalks(rng, ripe, cut):
    for i in range(10 if ripe else 20):
        for j in range(8 if ripe else 15):
            x=(i-(4.5 if ripe else 9.5))*.55+rng.uniform(-.09,.09)
            z=(j-(3.5 if ripe else 7))*(.57 if ripe else .61)+rng.uniform(-.1,.1)
            h=rng.uniform(.79,1.17) if ripe else rng.uniform(.36,.68)
            if cut:
                h=rng.uniform(.2,.33)
            for k in range(4):
                a=k*pi/2+rng.uniform(-.42,.42)
                u,v=cos(a),sin(a)
                color=rng.choice(['a99533','ceaa33','c3b840'] if ripe else ['649932','97ba3d','7ea933'])
                blade=[(x-.097*v,.11,z+.097*u),(x+.097*v,.11,z-.097*u),(x+.28*u,h,z+.28*v)]
                face(color,*blade)
                face(color,*reversed(blade))
            if ripe and not cut:
                # A drooping head of grain catches the light above each clump.
                # A horizontal flag leaf keeps the stalk visible from overhead.
                face('ebc24b',(x-.17,h-.14,z+.04),(x+.24,h+.08,z+.15),(x+.09,h+.04,z-.12))
                face('ffdc6a',(x-.08,h-.2,z),(x+.26,h+.1,z+.09),(x+.14,h+.18,z))
                face('e7b345',(x+.14,h+.18,z),(x+.26,h+.1,z+.09),(x-.08,h-.2,z))



def granary():
    # Raised timber frame, woven split bamboo, steep layered thatch, drying quilts.
    for x in [-2,0,2]:
        for z in [-1.48,1.48]:
            box(dark,x,1.8,z,.24,3.8,.24)
            lathe('a17b54',x,0,z,[(0,.29),(.35,.24)],8)
            lathe(rim,x,1,z,[(0,.4),(.12,.34)],10)
    for i in range(14):
        box([rim,wood][i%2],0,1.42,(i-6.5)*.307,4.93,.18,.30)
    for j in range(16):
        for s in [-1,1]:
            c=['c78a46','e0a85c','b97b40'][j%3]
            box(c,2*s,1.55+.131*j,0,.12,.126,3)
            box(c,0,1.55+.131*j,1.46*s,4,.126,.12)
    for z in [-1.56,1.56]:
        for x in [-2,-.82,.82,2]:
            box(wood,x,2.64,z,.17,2.35,.15)
    box(dark,0,2.5,1.6,1.42,2,.14)
    for i in range(7):
        box(wood,(i-3)*.186,2.48,1.71,.176,1.86,.09)
    for y in [1.78,3.16]:
        box(rim,0,y,1.78,1.44,.115,.1)
    for s in [-1,1]:
        for i in range(5):
            box(rim,0,.15+i*.28,(3.13-i*.27)*s,1.54,.24,.34)
        for x,c in [(1.52,'ac2830'),(-1.52,'19635b')]:
            box(c,x,1.47,2.16*s,1.1,1.35,.048)
            for y in [.93,1.05,1.94,2.02]:
                box('ffce6b',x,y,2.192*s,1.1,.052,.026)
            box('efad43',x,1.5,2.19*s,.49,.49,.02,roll=pi/4)
            box(c,x,1.5,2.21*s,.28,.28,.02,roll=pi/4)
            box(wood,x,2.19,2.16*s,1.37,.11,.11)
            for t in [-.61,.61]:
                box(dark,x+t,1.82,2.16*s,.086,.84,.086)
        face('9e602f',(-2*s,3.57,1.5*s),(2*s,3.57,1.5*s),(0,5.13,1.5*s))
        for i in range(9):
            box(['af6a30','d29746','d8a555'][i%3],s*(2.66-i*.316),3.42+i*.21,0,.61,.19,5.26-i*.06,roll=-s*.59)
        lamp(2.04*s,3.,1.97,.68)
    box(dark,0,5.29,0,.36,.23,5.06)
    save_with_cutaway('rice-granary',2.28)


def grain(full):
    for x,z,h in [(-.43,-.26,1.26),(.39,-.21,1.04),(0,.39,.79)]:
        lathe('af7135',x,0,z,[(0,.32),(.24,.43),(h-.09,.39),(h,.45)],14)
        for i in range(7):
            r=.43-i*.005
            lathe('dfaa58',x,.23+i*(h-.28)/7,z,[(0,r),(.044,r)],14)
        lathe('744125',x,h,z,[(0,.46),(.076,.46)],14)
        lathe('492916',x,h+.076,z,[(0,.395),(.01,.395)],14)
        if full:
            lathe('fff1bf',x,h+.09,z,[(0,.39),(.12,.29),(.17,.08)],12)
            for i in range(8):
                box('e0bf85',x+.23*sin(i),h+.22,z+.23*cos(i),.12,.04,.05,roll=.12*i)
    save('rice-bins' if full else 'rice-empty')


def hearth():
    for x in [-1.21,1.21]:
        box(dark,x,.78,0,.14,1.7,.14)
        box(gold,x,1.52,0,.19,.07,.19)
    for z in [-.48,.48]:
        box('974731',0,.17,z,2.4,.4,.22)
        for i in range(8):
            box('ce7344',(i-3.5)*.3,.43,z,.284,.133,.245)
    box('472323',0,.21,0,2.26,.4,.81)
    for i in range(12):
        x=(i-5.5)*.17
        box('f05821',x,.43,.13*sin(i),.135,.09,.37,roll=i)
    box('41251b',0,1.19,0,2.5,.11,.11)
    for i in range(7):
        x=(i-3)*.29
        lathe(['636926','98913b','715129'][i%3],x,.4,.18,[(0,.13),(.98,.13)],10)
        for y in [.63,1.26]:
            lathe('c9964a',x,y,.18,[(0,.14),(.056,.14)],10)
        lathe('fff4ca',x,1.38,.18,[(0,.108),(.04,.096)],10)
    save('rice-hearth')


def icons():
    for name in ['sticky-rice','khao-lam']:
        im=Image.new('RGBA',(128,128))
        draw=ImageDraw.Draw(im)
        line='#331f13'
        if name=='sticky-rice':
            draw.polygon([(11,44),(117,44),(99,107),(32,107)],'#ba6d2d',line,5)
            for y in [74,85,96]:
                draw.line((15+y//6,y,112-y//6,y),'#f8ba5a',5)
            draw.ellipse((8,19,120,73),'#efae66',line,5)
            draw.ellipse((17,15,111,62),'#fff2cb',line,4)
            for i in range(12):
                x,y=56+30*cos(i*1.6),34+13*sin(i*2.3)
                draw.ellipse((x,y,x+13,y+5),'#dab780')
        else:
            for x,y in [(23,22),(66,12),(47,37)]:
                draw.rectangle((x,y,x+39,y+70),'#717d29',line,5)
                draw.rectangle((x+8,y,x+15,y+64),'#c2ba51')
                draw.rectangle((x-1,y+50,x+40,y+60),'#d7903c',line,3)
                draw.ellipse((x,y-8,x+39,y+18),'#fff2cd',line,4)
                draw.ellipse((x+12,y+1,x+18,y+8),'#7d473a')
        im.resize((64,64),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/(name+'.png'))



def lane_edges():
    rng=Random(219)
    def patch(x,z,w,d,y,c):
        pts=[]
        for i in range(7):
            a=i*2*pi/7
            pts.append((x+w*cos(a)*rng.uniform(.91,1.08),y,z-d*sin(a)*rng.uniform(.92,1.05)))
        face(c,*pts)
    for s in [-1,1]:
        for j in range(51):
            z=j-16
            x=s*rng.uniform(2.6,3.1)
            patch(x,z,.74,1.16,-.061+j*.00032,'958046')
            for k in range(4):
                patch(x+s*rng.uniform(0,1.1),z+rng.random(),rng.uniform(.04,.17),.09,-.043+k*.001,'bf9958')
    for i,(x,z,w,d) in enumerate([(-4,-9,2.8,6.2),(-5,-2,4.1,4.8),(-9,2,6,1.43),
                                  (-14,2,5.7,4.6),(4,-9,2.2,2.8),(-4,9,2.75,2.8),
                                  (8,15,6.7,1.94),(14,15,5.7,5.6)]):
        patch(x,z,w,d,-.024+i*.002,'aa894f')
        patch(x,z,w*.85,d*.82,-.023+i*.002,'bc985f')
        for j in range(28):
            a=rng.uniform(0,2*pi)
            patch(x+w*.74*sin(a),z+d*.76*cos(a),.12,.06,-.006+j*.00025,rng.choice(['d5b877','977742']))
    for i in range(138):
        x=rng.choice([-1,1])*rng.uniform(5.6,7.7)
        z=rng.uniform(-16,32)
        if (x<0 and -1<z<5) or (x>0 and 12<z<18): continue
        for j in range(6):
            u,v=cos(j),sin(j)
            a=(x+.12*v,-.066,z-.12*u)
            b=(x-.12*v,-.066,z+.12*u)
            c=(x+.25*u,rng.uniform(.19,.57),z+.25*v)
            color=rng.choice(['8b9d31','778e32','507630'])
            face(color,a,b,c)
            face(color,b,a,c)
        if i%4==0:
            lathe('ffd247' if i%3 else 'f2a580',x,.33,z,[(0,.065),(.1,.134),(.13,.053)],6)
    save('rice-path')


def cart():
    for i in range(8):
        box(wood if i%2 else rim,(i-3.5)*.19,1,0,.186,.14,2.78)
    for s in [-1,1]:
        box(dark,.59*s,.86,.85,.12,.14,4.92)
        for z in [-1.26,0,1.26]:
            box(wood,.76*s,1.37,z,.1,1,.09)
        for i in range(4):
            box('c88842',.78*s,1.13+i*.19,0,.08,.12,2.71)
        for i in range(16):
            a=pi*i/8
            box(dark,s*.94,.83+.79*cos(a),.79*sin(a),.14,.13,.327,pitch=a)
            box(rim,s*.94,.83+.38*cos(a),.38*sin(a),.1,.73,.056,pitch=a)
        box(gold,s*1.04,.83,0,.16,.18,.18)
    box(wood,0,.83,0,2.08,.26,.26)
    for z in [-.88,0,.88]:
        lathe('d1a863',0,1.05,z,[(0,.37),(.47,.48),(.73,.36),(.84,.11),(.96,.16)],10)
        lathe('8e3b20',0,1.86,z,[(0,.13),(.045,.14)],10)
    save('rice-cart')


def build(prefabs, objects, districts, place, blocked_rect, rect, dot, tup):
    for ripe in (True,False):
        paddy(ripe)
        grain(ripe)
    lane_edges()
    cart()
    granary()
    hearth()
    icons()
    for name,extra in [
        ('rice-cart',''),('rice-path',''),('golden-paddy',''),('green-paddy',''),
        ('rice-bins','depleted_model: Some("models/rice-empty.glb"), pick_size: Some((1.82,1.6,1.74)),'),
        ('rice-hearth','pick_size: Some((2.56,1.6,1.2)), lamps: [(kind: Flame, position: (0.,0.7,-0.25), size: 0.32, lumens: 32000.)],'),
        ('rice-granary','cutaway_model: Some("models/rice-granary-low.glb"), sight_boxes: [(0.,0.,0.,5.,3.6,4.6),(0.,3.5,0.,4.6,1.7,4.8)], lamps: [(kind: Paper, position: (2.04,3.,1.97), size: 0.68, lumens: 75000.),(kind: Paper, position: (-2.04,3.,1.97), size: 0.68, lumens: 75000.)],'),
    ]:
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra} parts: []),')
    X,Z=-256,-448
    place('rice-path',X,Z)
    place('rice-cart',X+5,Z-13,1.43,pi)
    rect(X+4,Z-15,X+6,Z-12,'ad6835')
    districts.insert(0,'(id: "rice_lane", name: "Rice Road", bounds: (-293.,-464.,-233.,-414.), entry: (-256.,-458.)),')
    for i,(x,z) in enumerate([(-14,-10),(-28,-10),(-28,2),(-28,14),(-14,16),(-14,28),(14,-10),(14,2),(14,28)]):
        ripe=i in (0,2,3,5,7)
        u,v=X+x,Z+z
        place('golden-paddy' if ripe else 'green-paddy',u,v)
        if not ripe:
            blocked_rect(u-6,v-5,u+6,v+5)
        rect(u-6,v-5,u+6,v+5,'a38439')
        rect(u-5,v-4,u+5,v+4,'d5b344' if ripe else '95af47')
    for kind,x,z,yaw,r in [('rice-granary',-14,2,pi/2,3.12),('teak_home',14,15,-pi/2,4.36),
                            ('teak_home',-28,28,0,4.36)]:
        place(kind,X+x,Z+z,r,yaw)
        rect(X+x-3,Z+z-3,X+x+3,Z+z+3,'985235')
    for x,z in [(-7,6.2),(6,13),(-19,9),(21,-2),(-21,-14),(-6,31),(21,7),(-6,16),(6,26),(-20,33),(-36,5),(-36,17)]:
        place('tree',X+x,Z+z,.85,x*.2)
        dot(X+x,Z+z,3,'395737')
    for s in [-1,1]:
        for z in [-15,5,20,34]:
            place('court_lamp',X+s*3.5,Z+z,.44,-s*pi/2)
    def station(key,name,kind,x,z,yaw,r,action,detail):
        point=tup(X+x,0,Z+z)
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {point}, yaw: {yaw}, collision_radius: {r}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(X+x,Z+z,1.6,'ffce44')
    station('nim','Nim','florist',-3.5,-12,1.2,0.,'talk_nim','Rice husks cling to the brim of her hat.')
    for i,(x,z) in enumerate([(-4,-8),(-4,9)]):
        station('grain_'+str(i),'Sticky Rice','rice-bins',x,z,1.3,.92,'take_rice','The top layer is still warm from the sun.')
    for i,(x,z) in enumerate([(4,-9),(6,-6),(4,1),(4,11),(6,18)]):
        station('culm_'+str(i),'Bamboo','bamboo',x,z,0.6*i,.79,'cut_bamboo','The hollow sections are just right for roasting rice.')
    for i,(x,z) in enumerate([(-4,-3),(4,15)]):
        station('hearth_'+str(i),'Bamboo Hearth','rice-hearth',x,z,1.57 if x<0 else -1.57,1.14,'roast_rice','Bamboo tubes crackle above the coals.')
