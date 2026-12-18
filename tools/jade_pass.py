"""Limestone gate and a silk-workers' clearing on the western approach to Luang Prabang."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw
from bagan import loft, oval
from geometry import OUT, box, foliage, lathe, lower, save
from terrain import slab

JADE='139c8b'
DARK='16404d'
GOLD='f5b93e'
CREAM='fff1c1'
RED='e34532'
BLUE='244378'
Z=-540


def guardian(register):
    # The coiled guardian moves as one duelist around its chest pivot.
    for i in range(24):
        a=i*pi/12
        oval(JADE if i%3 else GOLD,.69*cos(a),-.84+i*.009,.45*sin(a)-.09,.22,.18,.2,8)
    loft(JADE,[(.46,-.82,0,.28,.24),(.36,-.54,-.1,.32,.24),
               (-.2,-.25,-.12,.33,.26),(-.26,.18,-.14,.41,.29),(0,.46,0,.38,.28)])
    for j in range(7):
        t=j/6
        oval(CREAM,.32*cos(t*pi),-.57+t*.88,.116,.23,.094,.08,8)
    for s in (-1,1):
        for i in range(4):
            x=s*(.42+.07*i)
            y=.33-i*.16
            loft(GOLD,[(x*.64,y-.23,-.14,.19,.13),(x,y,-.09,.21,.11),
                       (x+s*.29,y+.26,-.3,.014,.012)],8)
            oval(RED,x,y,-.001,.13,.078,.041,8)
    oval(DARK,0,.34,.44,.4,.17,.48)
    oval(RED,0,.38,.5,.37,.11,.45)
    oval(JADE,0,.57,.07,.54,.42,.53)
    oval(JADE,0,.54,.56,.43,.18,.43)
    for s in (-1,1):
        oval(DARK,.17*s,.67,.8,.067,.042,.065,8)
        oval(DARK,.33*s,.71,.424,.17,.18,.105)
        oval(GOLD,.33*s,.71,.47,.132,.13,.106)
        oval('291629',.32*s,.71,.567,.04,.097,.025,8)
        box(GOLD,.36*s,.87,.38,.39,.071,.14,roll=s*.44)
        lathe(CREAM,.29*s,.27,.74,[(0,.001),(.19,.062)],7)
    for i in range(3):
        z=.19-i*.31
        loft(RED,[(0,.78,z,.18,.15),(0,.99,z-.1,.12,.15),
                  (0,1.4-.11*i,z-.43,.012,.012)],9)
        oval(GOLD,0,.95,z+.035,.097,.116,.038,8)
    save('jade-guardian')
    lathe(DARK,0,0,0,[(0,1.05),(.12,1.04),(.18,.88),(.34,.83)],12)
    lathe(GOLD,0,.34,0,[(0,.85),(.07,.91),(.12,.84)],12)
    lathe('296c73',0,.46,0,[(0,.81),(.022,.78)],12)
    for i in range(8):
        a=i*pi/4
        lathe(CREAM,.58*cos(a),.48,.58*sin(a),[(0,.105),(.02,.1)],4)
    register('jade-pool','depleted_model: Some("models/jade-pool.glb"), pick_size: Some((2.1,2.92,2.05)), '
             'idle_parts: [(model: "models/jade-guardian.glb", duelist: true, pivot: (0.,1.61,0.), '
             'radians: (0.046,0.23,0.035), period: 3.7)], ')


def mantle():
    # A woven stepped S, repeated in the backpack icon.
    design=['...r....','..rrr...','.wwwwww.','.w....w.','.www....','...ww...','....www.','.w....w.','.wwwwww.','....r...']
    box(BLUE,0,1.218,-.255,.58,.89,.072,pitch=.12)
    for s in (-1,1):
        box(GOLD,.285*s,1.21,-.267,.049,.91,.084,pitch=.12)
        box(JADE,.225*s,1.62,-.04,.14,.075,.37)
    for i in range(9):
        lathe(GOLD if i%2 else RED,(i-4)*.065,.661,-.31,[(0,.028),(.146,.021)],6)
    image=Image.new('RGBA',(144,144))
    draw=ImageDraw.Draw(image)
    draw.polygon([(17,9),(127,9),(119,128),(25,128)],'#'+GOLD,'#241926',6)
    draw.rectangle((31,19,113,115),'#'+BLUE)
    for j,row in enumerate(design):
        for i,c in enumerate(row):
            if c=='.': continue
            color=CREAM if c=='w' else RED
            box(color,(i-3.5)*.06,1.56-j*.076,-.26-j*.0092,.061,.078,.02,pitch=.12)
            draw.rectangle((32+i*10,19+j*9,42+i*10,28+j*9),'#'+color)
    save('naga-mantle')
    def icon(key):
        image.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/(key+'.png'))
    icon('naga-mantle')
    image=Image.new('RGBA',(144,144))
    draw=ImageDraw.Draw(image)
    for inset,color in [(0,'261a30'),(7,GOLD),(14,DARK),(22,JADE),(32,'64edd4')]:
        draw.polygon([(72,4+inset),(131-inset,58),(114-inset,106-inset//2),
                      (72,139-inset),(30+inset,106-inset//2),(13+inset,58)],'#'+color)
    draw.polygon([(72,37),(90,69),(72,96),(54,69)],'#'+CREAM)
    icon('jade-scale')


def arch(register,rng):
    # Separate the overhang from the columns, so only the roof cuts away under the camera.
    for i in range(13):
        x=rng.uniform(-2.2,2.2)
        z=rng.uniform(-3.8,3.8)
        r=rng.uniform(1.3,2.36)
        h=rng.uniform(7.8,14.6)
        # Strata taper towards the canopy. Horizontal lips catch the light.
        for j,(bottom,top) in enumerate([(0,.19),(.19,.44),(.44,.56),(.56,.84),(.84,1.)]):
            u=x+.32*sin(i+j)
            v=z+.27*cos(j)
            w=r*(1.09-.105*j)
            loft(rng.choice(['776d68','94867b','afa593','6a6965','b5ac95']),
                 [(u,h*bottom-.22,v,w,w),(u+.12,h*top-.19,v-.1,w*.93,w*.95),
                  (u,h*top,v,w*.71,w*.7),(u,h*top+.12,v,.01,.01)],7)
            if j in (1,3):
                foliage(rng,u-w*.77,h*top-.14,v,.58,'537144')
        foliage(rng,x,h+.19,z,r*.89,rng.choice(['417146','588440','819645']))
    # Keep a low foundation visible when the tall rock hides the player.
    for z in (-3,-1,1,3):
        loft('665e54',[(0,-.2,z,3.65,1.93),(0,.49,z,3.55,1.77),
                       (0,.69,z,3.16,1.52),(0,.74,z,.02,.02)],9)
    for i in range(6):
        z=rng.uniform(-3,3)
        for j in range(rng.randint(5,11)):
            oval('557b40' if j%2 else '829343',-3.31+.08*sin(j),5.3-.31*j,z,.12,.26,.14,6)
    lower('karst-pillar',1.,'(0.,0.,0.,6.9,10.8,10.1)',register)
    for i in range(15):
        x=rng.uniform(-6,6)
        z=rng.uniform(-1.8,1.8)
        y=6.4+1.5*cos(x*pi/12)
        loft('877d70' if i%2 else 'a59b88',[(x,y-1,z,.1,.14),(x,y,z,1.89,2.2),
             (x,y+2.5,z,2.5,2.23),(x,y+3.1,z,1.78,1.7),(x,y+3.3,z,.02,.02)],7)
        foliage(rng,x,y+3,z,1.83,'487037' if i%2 else '678947')
    for j in range(24):
        x=rng.uniform(-5,5)
        z=rng.uniform(1.5,2.6)
        y=rng.uniform(5.4,7.23)
        lathe('d6c5a6',x,y,z,[(0,.028),(8.55-y,.38)],6)
        for i in range(6):
            oval('36603b' if i%2 else '719240',x+.12*sin(i),10.1-.37*i,z+.88,.13,.32,.15,6)
    register('karst-arch','sight_boxes: [(0.,5.,0.,13.,6.8,7.8)], ')


def spring(register,rng):
    # A pair of stepped falls feed the pool. The thin streams and foam move
    # independently of the stone so their bases remain inside the basin.
    for j in range(-5,6):
        x=j*1.21
        h=6.1 if abs(j)<2 else rng.uniform(7.5,11)
        for i in range(4):
            y=h*i/4
            z=-.5*i+rng.uniform(-.21,.21)
            loft(rng.choice(['6f7268','928976','756657']),
                 [(x,y-.32,z,1.23,1.38),(x,y+h/4,z,.93,1.14),
                  (x,y+h/4+.19,z,.01,.01)],7)
            if abs(j)>1:
                foliage(rng,x,y+h/4,z+1.02,rng.uniform(.5,1.2),'447549')
    for i in range(14):
        x=i*.2-1.3
        c=rng.choice(['87ccc9','bde7d9','4eacb2','77bfbd'])
        loft(c,[(x,.02,2.57,.18,.2),(x,3.04,1.75,.16,.16),(x,3.29,1.24,.19,.78),
                (x,5.87,.55,.17,.26),(x,6.34,.06,.18,.45),(x,6.32,-1.36,.14,.39)],7)
    register('karst-falls','sight_boxes: [(0.,0.,0.,13.,8.,3.5)], ')
    for i in range(60):
        x=rng.uniform(-1.7,1.7)
        oval(rng.choice(['e6fff5','cfe5dd','a9ded8']),x,rng.uniform(.02,.26),rng.uniform(-.4,.39),.24,.18,.2,7)
    save('spring-foam')
    for i in range(11):
        x=rng.uniform(-1.4,1.4)
        loft('dbf8f1',[(x,-3.,.84,.04,.05),(x,-1.32,.44,.056,.07),(x,.08,.04,.06,.08)],6)
    save('spring-rills')
    for j in range(5):
        slab(['376964','28797b','29868a','389698','68aaa1'][j],-5,j,10,1,.04)
    for i in range(110):
        slab('8ac8be',rng.uniform(-4.8,4.4),rng.uniform(.05,4.92),rng.uniform(.1,.4),.052,.05)
    register('spring-basin','idle_parts: ['
             '(model: "models/spring-foam.glb", pivot: (0.,0.1,2.6), radians: (0.14,0.04,0.073), period: 1.13),'
             '(model: "models/spring-rills.glb", pivot: (0.,3.06,1.89), radians: (0.018,0.032,0.022), period: 1.85)], ')


def build(objects,districts,place,register,detail,blocked_rect,tup,groups):
    rng=Random(608)
    guardian(register)
    mantle()
    arch(register,rng)
    spring(register,rng)
    for x in range(-9,10):
        for z in range(-12,28):
            if abs(x)>2 and z>-2: continue
            color=rng.choice(['ae966f','bca379','b39773','b59f79'])
            if z<=-2 and (abs(x)==9 or z in (-12,-2)):color='776150'
            slab(color,x-.5,z,1,1,.018)
    for x in (-4,4):
        for i in range(16):
            a=pi*i/8
            lathe(JADE if i%2 else GOLD,x+2*cos(a),.02,-8+2*sin(a),[(0,.36),(.013,.35)],4)
    register('scale-court')
    place('scale-court',0,Z)
    detail.rect(-9,Z-14,9,Z-1,'bfa474')
    detail.road(0,Z-2,0,-512)
    for s in (-1,1):
        for x,z in [(8,4),(8,-1),(8,-15)]:
            u=x*s
            place('karst-pillar',u,Z+z,0,pi if s<0 else 0)
            blocked_rect(u-3.6,Z+z-5,u+3.6,Z+z+5)
            detail.dot(u,Z+z,4.5,'827a65')
        for z in (9,20,-3):
            place('court_lamp',s*3.35,Z+z,.49)
        for x,z in [(6,13),(9,18),(10,-24),(12,-8),(5,-27)]:
            place('banana-clump',s*x,Z+z,.62,rng.random()*6)
            detail.dot(s*x,Z+z,2.5,'456646')
    place('karst-arch',0,Z+1)
    place('karst-falls',0,Z-17)
    place('spring-basin',0,Z-17)
    blocked_rect(-5,Z-20,5,Z-12)
    detail.rect(-5,Z-17,5,Z-12,'378989')
    for x in (-3.6,3.6):
        place('lotus',x,Z-13,0,rng.random()*pi,.05)
        place('reed-bank',x,Z-14,0,rng.random()*pi)
    def station(key,name,kind,x,z,action,r,yaw,text,extra=''):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,Z+z)}, '
                       f'yaw: {yaw}, collision_radius: {r}, interaction: Some("{action}"), '
                       f'examine: Some("{text}"), {extra}),')
    for s,key in [(-1,'west'),(1,'east')]:
        station('jade_'+key,'Jade Serpent','jade-pool',s*4,-8,'challenge_jade',1.06,
                -s*.78,'An emerald spirit coils above the stone pool. Its crest ripples in the breeze.')
    groups.append('["jade_west","jade_east"],')
    for i,z in enumerate((10,15,20)):
        station(f'pass_lime_{i}','Limestone Deposit','seam-limestone',-8,z,'mine_limestone',1.15,
                i*.5,'A pale seam exposed by rain.','alternatives: ["borrow_pickaxe"],')
    groups.append('["pass_lime_0","pass_lime_1","pass_lime_2"],')
    station('jade_loom','Crest Loom','silk-loom',7,21,'weave_mantle',1.22,-1.57,
            'A stepped serpent pattern. Bring a Jade Scale from the arch and Blue Silk from Kham.')
    station('pass_silk','Kham','outfit-marigold',6,16,'trade_island_silk',.52,-1.57,
            'Kham supplies the crest weavers with Blue Silk.')
    districts.insert(0,'(id: "jade_pass", name: "Jade Pass", bounds: (-13.,-562.,16.,-514.), entry: (0.,-521.)),')
