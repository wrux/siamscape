"""Shared meshes and placement for the rice road south of Chiang Mai."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw
from terrain import blades
from forest import leaflet
from geometry import OUT, lathe, box, face, painted_face, lamp, save, save_with_cutaway, gold, wood, dark, rim


def paddy(ripe):
    # Shared across plots. Keep the same 12 x 10 footprint and clear the paths.
    rng = Random(912 + ripe)
    def water(x,z):
        f=.5+.22*sin(1.7*z+.4*x)+.19*cos(x+z)+.09*cos(3*z)
        deep, shallow=((94,115,77),(161,159,84)) if ripe else ((49,115,116),(115,176,152))
        # Shadow along the waterline, with lighter sky reflected in the centre.
        rim=min(1.,max(0.,min(5.68-abs(x),4.68-abs(z))))
        return [round((a+(b-a)*f)*(.65+.35*rim)) for a,b in zip(deep,shallow)]
    for i in range(16):
        for j in range(16):
            # End under the crest so the water never sticks through the bank.
            x,z=(i-8)*.725,(j-8)*.6
            painted_face(water,(x,.114,z),(x,.114,z+.6),(x+.725,.114,z+.6),(x+.725,.114,z))
    # Broken glints in the shallows. A few gaps in the rows expose open water.
    for i in range(76):
        x,z=rng.uniform(-5.1,5.1),rng.uniform(-4.45,4.45)
        w=rng.uniform(.1,.45)
        y=.118+i*.00007
        c=rng.choice(['d0c174','b2ae63'] if ripe else ['a7d5b4','82c5ae','c0e2c9'])
        face(c,(x-w,y,z),(x+.08,y,z+.029),(x+w,y,z),(x,y,z-.035))
    # Continuous sloping earth banks, capped with clumps of grass and small flowers.
    for side in range(4):
        span=6 if side%2==0 else 5
        def bank(t,y,d):
            u=t*(span-d)
            v=11-span-d
            return [(u,y,v),(v,y,-u),(-u,y,-v),(-v,y,u)][side]
        last=None
        count=span*4
        for i in range(count+1):
            t=i*2/count-1
            corner=i in (0,count)
            h=.21 if corner else rng.uniform(.17,.25)
            d=.26 if corner else .27+.055*sin(8*t)+rng.uniform(-.045,.045)
            row=[bank(t,-.069,0),bank(t,h*.65,d*.42),bank(t,h,d),
                 bank(t,h*.81,d+.13),bank(t,.058,d+.26)]
            if last:
                turf=['9ba846','a3b24c','88a143'] if not ripe else ['aba343','c0ac4b','aba84b']
                for k,c in enumerate([rng.choice(['736335','88643b','795730']),
                                      rng.choice(turf),rng.choice(turf),'694d2e']):
                    face(c,last[k],row[k],row[k+1],last[k+1])
            last=row
            if not corner and rng.random()<.83:
                x,y,z=bank(t,h-.064,d)
                blades(rng,x,y,z,min(d*1.46,rng.uniform(.19,.47)),['82a13e','718733','bdc452'])
                if i%3==0:
                    for k in range(6):
                        leaflet((x,y,z),k*2.4,min(.34,d*.98),rng.uniform(.06,.31),.084,'67923e')
                if i%5==0:
                    for k in range(3):
                        a=k*2*pi/3
                        x1,z1=x+.05*cos(a),z+.05*sin(a)
                        y1=y+.19+.023*k
                        blade('ffe082' if k==0 else 'fff0c5',(x1-.06,y1,z1),(x1,y1+.06,z1+.06),
                              (x1+.06,y1,z1),(x1,y1+.02,z1-.06))
    if ripe:
        save('golden-paddy')
        for stage in ('rice-patch','rice-stubble','rice-shoots'):
            stalks(stage)
            save(stage)
    else:
        stalks('green-paddy')
        save('green-paddy')


def blade(c,*points):
    face(c,*points)
    face(c,*reversed(points))


def stalks(stage):
    green=stage=='green-paddy'
    ripe=stage=='rice-patch'
    cut=stage=='rice-stubble'
    if ripe:
        # A shallow mat of leaf litter belongs to the standing crop. Its
        # geometry catches clicks through the gaps and clears with the grain.
        def litter(x,z):
            shade=round(13*sin(x*2.8+z)+10*cos(z*3.1-x))
            return (132+shade,117+shade,53+shade)
        for i in range(10):
            for j in range(8):
                x,z=(i-5)*.55,(j-4)*.56
                painted_face(litter,(x,.131,z),(x,.131,z+.56),
                             (x+.55,.131,z+.56),(x+.55,.131,z))
                a=.7*sin(i*5+j)
                u,v=.22*cos(a),.22*sin(a)
                x+=.27
                z+=.28
                face('b39b48',(x-u,.137,z-v),(x-.032,.137,z+.055),
                     (x+u,.137,z+v),(x+.032,.137,z-.055))
    nx,nz=(20,16) if green else (10,8)
    for i in range(nx):
        for j in range(nz):
            # Identical spacing and seed across standing grain, stubble and regrowth.
            rng=Random(700+i*31+j)
            x=(i-(nx-1)*.5)*.535+rng.uniform(-.065,.065)
            z=(j-(nz-1)*.5)*.55+rng.uniform(-.075,.075)
            if green and (i in (5,13) or (i+j*3)%29==0):
                continue
            wave=sin(x*1.6+z*.82)
            h=rng.uniform(.86,1.0)+.09*wave
            if not ripe:
                h*=.31 if cut else .59
            leaves=['af922d','c2a737','d4b43b','939d32'] if ripe else (
                ['a78038','c8a853'] if cut else ['4a902e','85b737','a5c939','5e9f32'])
            for k in range(3 if cut else 6):
                a=k*2.4+rng.uniform(-.32,.32)
                u,v=cos(a),sin(a)
                color=rng.choice(leaves)
                r=.039 if cut else .053
                left,right=(x-r*v,.078,z+r*u),(x+r*v,.078,z-r*u)
                if cut:
                    blade(color,left,right,(x+.09*u,h,z+.09*v))
                    continue
                # Alternate upright blades with bent outer leaves in each tuft.
                if k%2:
                    blade(color,left,right,(x+.19*u,h*rng.uniform(.86,1.05),z+.19*v))
                else:
                    mid=(x+.13*u,h*.72,z+.13*v)
                    l=(mid[0]-r*v,mid[1],mid[2]+r*u)
                    rgt=(mid[0]+r*v,mid[1],mid[2]-r*u)
                    blade(color,left,right,rgt,l)
                    blade(color,l,rgt,(x+.32*u,h*rng.uniform(.63,.95),z+.32*v))
            if ripe:
                for k in range(3):
                    a=2.09*k+wave
                    u,v=cos(a),sin(a)
                    # Lower leaves overlap neighbouring tufts as the crop fills out.
                    crown=h*rng.uniform(.64,.92)
                    root=(x,h*.32,z)
                    left=(x+.21*u-.068*v,crown,z+.21*v+.068*u)
                    right=(x+.21*u+.068*v,crown,z+.21*v-.068*u)
                    tip=(x+.39*u,crown-.19,z+.39*v)
                    blade(leaves[k],root,left,right)
                    blade('d2b13e',right,left,tip)
                # Grain hangs from the neck of a tapered stem. Each tuft leans
                # with the neighbouring row, with a little independent variation.
                angle=.6*wave+rng.uniform(-.8,.8)
                u,v=cos(angle),sin(angle)
                def seed(t,w,y):
                    return (x+t*u-w*v,y,z+t*v+w*u)
                neck=seed(.125,0,h)
                blade('dcaf39',seed(0,-.026,.078),seed(0,.026,.078),neck)
                for k in range(4):
                    t=.125+.07*k
                    y=h+.042-.021*(k-1)**2
                    tip=seed(t+.088,0,h+.042-.021*k*k)
                    left=seed(t+.034,.078,y-.031)
                    right=seed(t+.034,-.078,y-.031)
                    face('ffe27b',neck,left,tip)
                    face('f5be3c',neck,tip,right)
                    face('c58128',neck,right,tip,left)
                    neck=tip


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
    rng=Random(831)
    for z in [-.48,.48]:
        box('522b23',0,.19,z,2.38,.44,.196)
        for row in range(3):
            # Half bricks at the ends on alternate courses.
            edges=[-1.2]+[i*.3+.15*(row%2) for i in range(-3-row%2,4)]+[1.2]
            for left,right in zip(edges,edges[1:]):
                clay=rng.choice(['98452d','a54a30','bb5a35','c4663d'])
                box(clay,(left+right)/2,.05+.177*row,z,right-left-.014,.163,.219+.012*row)
    box('41221c',0,.19,0,2.26,.4,.81)
    for i in range(14):
        x=(i-6.5)*.153
        for side in [-1,1]:
            z=side*.21
            box('ed501b',x,.435,z,.155,.1,.32)
            box(rng.choice(['382526','623024','9e371a']),x,.49,z,.126,.103,.254,roll=sin(i)*.28)
            box('ffab36',x,.55,z+.07*sin(i),.081,.021,.09)
    box('41251b',0,1.19,0,2.5,.11,.11)
    for i in range(7):
        x=(i-3)*.29
        r=rng.uniform(.109,.132)
        top=rng.uniform(1.32,1.53)
        lathe('49261a',x,.4,.18,[(0,r),(.22,r*1.04),(.31,r)],9)
        lathe(['838730','b29342','788238'][i%3],x,.71,.18,[(0,r),(top-.71,r)],9)
        for y in [.71,top-.13]:
            lathe('d8ae5f',x,y,.18,[(0,r),(.024,r*1.1),(.052,r)],9)
        lathe('ffebbd',x,top,.18,[(0,r*.83),(.034,r*.74),(.05,.042)],9)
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


def cart(covered=False):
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
    if covered:
        # Bamboo hoops carry a two-tone indigo cloth. Leave both ends open.
        for z in (-1.25,1.25):
            for side in (-1,1):
                box(wood,.79*side,2.02,z,.07,1.46,.07)
            box(rim,0,2.74,z,2.35,.08,.09)
        for i in range(11):
            c=['266a79','31828b','ffdb8b','c66039','fae1a3','31828b'][i%6]
            z=(i-5)*.28
            for k in range(8):
                a=(k-3.5)*.28
                box(c,1.24*sin(a),2.31+1.24*cos(a),z,.356,.048,.282,-a)
            for side in (-1,1):
                x=side*1.12
                box(c,x,2.71,z,.05,.31,.282)
                blade(c,(x,2.56,z-.14),(x,2.56,z+.14),(x,2.44,z))
        save('harvest-cart')
    else:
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
        ('rice-hearth','mesh_pick: true, pick_size: Some((2.56,1.6,1.2)), lamps: [(kind: Flame, position: (0.,0.7,-0.25), size: 0.32, lumens: 32000.)],'),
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
