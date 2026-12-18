"""A southern railway market between the U-Taphao and the game fishing inlet."""
from math import cos, sin, pi
from random import Random
from geometry import box, lathe, face, verts, lamp, lower, gold, dark
from bagan import oval
from terrain import slab, blades
from river_town import channels

X,Z=-128,512
BANK=[(-38,-62),(-34,-62),(-27,-54),(-25,-44),(-18,-33),(-17,-24),
      (-22,-13),(-23,-6),(-23,14),(-21,26),(-14,35),(-11,47),(-15,57),
      (-14,64),(-23,64),(-24,57),(-20,47),(-22,39),(-30,28),(-33,18),
      (-31,6),(-31,-6),(-30,-15),(-26,-26),(-28,-34),(-34,-43),(-35,-52)]
RAIL=-14
CREAM='ffe3a4'
BRASS='df9d39'
IRON='303335'


def chart(draw,xy):
    pts=[xy(X+x,Z+z) for x,z in BANK]
    draw.polygon(pts,'#387f86','#507760')
    draw.line(pts+[pts[0]],'#a7b988',2)
    for side in (-1,1):
        draw.line([xy(X+RAIL+side,Z+t) for t in (-51,32)],'#624833',2)


def horizontal(c,x,y,z,profile,axis='z',n=16):
    """Turn a profile around the wheel axle (x) or the boiler (z)."""
    start=len(verts)
    lathe(c,0,0,0,profile,n)
    for j in range(start,len(verts)):
        u,v,w,*color=verts[j]
        verts[j]=(x+v,y-u,z+w,*color) if axis=='x' else (x+u,y-w,z+v,*color)


def wheels(z,r):
    for side in (-1,1):
        x=side*.88
        y=.12+r
        horizontal(IRON,x,y,z,[(-.13,r),(.13,r)],'x')
        horizontal('bca47d',x+side*.136,y,z,[(-.014,r*.96),(.014,r*.96)],'x')
        horizontal('632928',x+side*.16,y,z,[(-.018,r*.85),(.018,r*.85)],'x')
        for i in range(6):
            box('b6442c',x+side*.19,y,z,.08,r*1.65,.072,pitch=i*pi/6)
        horizontal(BRASS,x+side*.25,y,z,[(-.07,r*.25),(.07,r*.25)],'x',10)


def engine(register):
    # Green tank locomotive with a brass smokebox rim and a timber cab.
    for z in [-2.55,-.87,.81]: wheels(z,.79)
    wheels(2.38,.49)
    box(IRON,0,1.29,0,1.45,.54,6.56)
    box('893322',0,1.6,0,2.56,.18,6.71)
    horizontal('24463e',0,2.42,0,[(-1.42,.88),(2.14,.88)],n=24)
    horizontal(IRON,0,2.42,0,[(2.14,.9),(3.02,.9)],n=24)
    for z in [-1.21,-.25,.82,2.09,3.05]:
        horizontal(BRASS,0,2.42,z,[(-.044,.924),(.044,.924)],n=24)
    horizontal('232d30',0,2.42,3.09,[(0,.79),(.14,.73)],n=24)
    horizontal(BRASS,0,2.42,3.23,[(0,.22),(.07,.21)])
    lathe(IRON,0,3.22,2.53,[(0,.46),(.15,.28),(.94,.33),(1.09,.46),(1.21,.46)])
    lathe(BRASS,0,4.26,2.53,[(0,.46),(.09,.47)])
    lathe('c58736',0,3.22,.45,[(0,.46),(.12,.36),(.43,.36),(.61,.24),(.67,.05)])
    for side in (-1,1):
        box('276251',side*1.08,2.06,.02,.31,.7,2.79)
        box(BRASS,side*1.25,2.22,.02,.047,.06,2.72)
        box('225445',side*1.11,2.22,-2.32,.19,1.11,2.)
        box('ecac4b',side*1.21,2.64,-2.32,.047,.07,2.)
        for z in [-3.23,-2.29,-1.37]:
            box(dark,side*1.11,3.35,z,.15,1.63,.16)
        box('285c51',side*.66,4.17,-2.33,1.45,.18,2.55,roll=-side*.16)
        box('c2ae83',side*1.27,.83,-.87,.105,.14,3.54)
        horizontal(IRON,side*.94,1.,2.37,[(-.46,.26),(.46,.26)])
        horizontal(BRASS,side*.94,1.77,3.32,[(-.18,.175),(.05,.175)])
        horizontal('fff3b1',side*.94,1.77,3.38,[(0,.14),(.06,.14)])
    box(IRON,0,4.32,-2.31,.22,.14,2.6)
    box('b23e27',0,1.19,3.34,2.69,.37,.21)
    for i in range(-5,6):
        box(IRON,i*.216,.76,3.59,.105,.89,.11,pitch=-.61)
    lower('southern-engine',1.69,'(0.,0.,0.,2.7,3.4,6.8),(0.,3.4,-2.3,2.7,1.,2.5)',register)


def goods(register):
    for z in [-1.7,1.7]: wheels(z,.41)
    box(IRON,0,.93,0,2.46,.25,5.56)
    for i in range(5):
        c=['8e492b','a95732','8f442a'][i%3]
        for s in (-1,1):
            box(c,s*1.17,1.16+i*.225,0,.14,.21,5.37)
            box(c,0,1.16+i*.225,s*2.65,2.3,.21,.14)
    for s in (-1,1):
        for j in range(-2,3):
            box(IRON,s*1.26,1.57,j*1.28,.1,1.44,.12)
    rng=Random(180)
    for _ in range(65):
        x,z=rng.uniform(-.79,.79),rng.uniform(-2.34,2.34)
        oval(rng.choice(['30343b','43454a','282831']),x,2.05-.14*abs(x)+rng.random()*.29,z,.34,.27,.35,5)
    lower('coal-wagon',1.12,'(0.,0.,0.,2.6,2.6,5.5)',register)


def shutters(x,y,z,c):
    box('422b26',x,y,z,1.26,1.84,.12)
    for j in range(8):
        box(c,x,y-.74+j*.207,z+.1,1.16,.133,.14,pitch=.32)
    box(dark,x,y,z+.17,.068,1.82,.08)
    box(CREAM,x,y-.97,z,1.56,.16,.43)


def shophouse(register,name,c,trim):
    # Five-foot way with a colonnade, shaded upper windows and scalloped awning.
    box('a86b47',0,.13,0,5.98,.31,6.11)
    box(c,0,3.38,-.55,5.94,6.76,4.9)
    box(c,0,5.16,2.25,5.94,3.17,1.24)
    for y,w in [(3.5,.21),(6.67,.19),(7.36,.23)]:
        box(CREAM,0,y,2.86,6.,w,.46)
    for s in (-1,1):
        box(CREAM,s*2.78,3.46,2.67,.36,6.92,.41)
        for y in [.33,3.21,6.48]:
            box(trim,s*2.78,y,2.67,.44,.32,.51)
        box('73412c',0,7.03,s*1.48,5.95,.18,3.18,pitch=s*.26)
    box(c,0,7.06,2.76,5.94,.66,.26)
    for i in (-1,0,1):
        shutters(i*1.72,5.06,2.91,trim)
        box(dark,i*1.72,1.58,1.94,1.62,3.05,.2)
        for j in range(5):
            box(trim,i*1.72+.3*(j-2),1.58,2.06,.266,2.86,.11)
        box(CREAM,i*1.72,6.24,2.94,1.26,.16,.19)
    for i in range(12):
        shade=trim if i%2 else 'f4d59e'
        box(shade,(i-5.5)*.458,3.13,3.13,.458,.078,1.45,pitch=.29)
        box(shade,(i-5.5)*.458,2.82,3.79,.456,.24,.085)
    # Back lane windows and a smaller service door.
    for s in (-1,1):
        x=s*1.56
        box(dark,x,4.94,-3.04,1.45,1.92,.15)
        for j in range(8):
            box(trim,x,4.19+j*.21,-3.16,1.29,.13,.13,pitch=-.31)
        box(CREAM,x,3.94,-3.12,1.75,.17,.42)
        box(CREAM,s*2.74,3.47,-3.03,.24,6.65,.19)
    box(CREAM,0,3.44,-3.12,5.91,.16,.29)
    box(trim,0,1.54,-3.06,1.86,2.75,.21)
    for i in range(6):
        box(dark,(i-2.5)*.32,1.52,-3.18,.043,2.65,.06)
    box('794430',0,2.92,-3.39,2.43,.14,1.27,pitch=-.32)
    for s in (-1,1):
        lamp(s*2.31,2.32,3.33,.59)
    lower(name,1.,'(0.,0.,0.,6.,7.5,6.)',register)


def sign(register):
    # Round enamel fish medallion for the exposed end walls.
    horizontal(dark,0,0,0,[(0,1.56),(.12,1.56)],n=24)
    horizontal('efbd61',0,0,0,[(.12,1.46),(.16,1.46)],n=24)
    horizontal('165459',0,0,0,[(.16,1.32),(.18,1.32)],n=24)
    oval('ffcc67',.17,0,.18,.91,.53,.104,14)
    for s in (-1,1):
        oval('e78240',-.81,s*.22,.2,.29,.28,.081)
        oval('d5ecd0',-.4,s*.79,.2,.43,.044,.04)
    oval('1c322d',.67,.09,.28,.095,.095,.06)
    for x in (-.21,.03,.27):
        box('c66b31',x,0,.28,.073,.64,.044,roll=.33)
    register('fish-medallion')


def depot(register):
    # Platform parallel to the tracks, with a clock over both gables.
    box('c6a073',0,.06,0,5.7,.24,12.62)
    for s in (-1,1):
        for j in range(-2,3):
            box('2a6759',s*2.28,1.98,j*2.91,.23,3.96,.24)
            box(CREAM,s*2.28,.48,j*2.91,.37,.85,.34)
            box('42634a',s*1.83,3.58,j*2.91,.14,1.6,.14,roll=s*.88)
        box('854430',s*1.58,4.54,0,3.68,.21,13.13,roll=-s*.51)
        for i in range(-15,16):
            box('b76239',s*1.58,4.67,i*.43,3.72,.11,.074,roll=-s*.51)
        face(CREAM,(-s*3.1,3.79,s*6.19),(s*3.1,3.79,s*6.19),(0,5.47,s*6.19))
        box('265243',0,3.79,s*6.2,6.53,.23,.24)
        for t in (-1,1):
            box('316051',t*1.59,4.6,s*6.36,3.78,.23,.25,roll=-t*.51)
        horizontal(dark,0,4.44,s*6.37,[(-.08,.72),(.08,.72)],n=24)
        horizontal('ffe8b1',0,4.44,s*6.48,[(-.05,.63),(.05,.63)],n=24)
        for i in range(12):
            a=i*pi/6
            box(dark,.53*sin(a),4.44+.53*cos(a),s*6.545,.042,.105,.02,roll=-a)
        box(dark,0,4.64,s*6.58,.063,.45,.046)
        box(dark,s*.143,4.52,s*6.58,.37,.072,.046,roll=s*.49)
        for j in (-1,1):
            lamp(j*1.94,3.12,s*6.05,.77)
    box('714230',0,5.46,0,.34,.18,13.48)
    box('d49760',0,1.85,0,2.75,3.55,5.28)
    for s in (-1,1):
        shutters(s*.68,1.98,2.68,'245948')
        box(CREAM,s*1.45,1.43,0,.38,.13,5.33)
        for j in (-1,1):
            box('244036',s*1.41,2.1,j*1.3,.16,1.18,1.51)
            for k in (-1,0,1):
                box('95593a',s*1.53,2.12,j*1.3+k*.44,.1,1.24,.08)
    lower('junction-hall',1.55,'(0.,0.,0.,3.2,4.,5.5),(0.,3.4,0.,6.5,2.2,13.)',register)


def counter(register,cooked):
    # Iced fish laid in shallow wooden trays under a teal canvas canopy.
    for s in (-1,1):
        for t in (-1,1):
            box(dark,s*1.86,1.69,t*.77,.15,3.5,.15)
        box('b37c45',0,.53,s*.74,3.75,.87,.11)
        box('91522a',0,1.26,s*.89,4.13,.38,.09)
        for i in range(13):
            c=('b84e2c' if cooked else '278277') if i%3 else 'fbe4ab'
            box(c,(i-6)*.36,3.53,s*.73,.362,.1,1.62,pitch=s*.35)
            box(c,(i-6)*.36,3.12,s*1.47,.36,.34,.09)
        lamp(s*1.74,2.57,1,.6)
    box('c99058',0,1.01,0,4.2,.21,1.85)
    for j in (-2,0,2):
        box('92572c',j,1.27,0,.08,.36,1.8)
    if cooked:
        for x in (-1.47,-.55,.55,1.47):
            for z in (-.41,.41):
                lathe('f5dda6',x,1.13,z,[(0,.27),(.2,.39),(.24,.41)],12)
                lathe('9b3527',x,1.37,z,[(0,.35),(.04,.34)],12)
                for j in range(5):
                    a=j*2.4
                    oval('63914c' if j%2 else 'eca53f',x+.18*cos(a),1.42,z+.18*sin(a),.096,.08,.1,6)
    else:
        fresh_fish()
    lower('supper-counter' if cooked else 'catch-counter',1.65,'(0.,2.7,0.,4.8,1.2,3.)',register)


def fresh_fish():
    for i in range(8):
        x=(i-3.5)*.49
        oval('669298' if i<4 else 'cc8453',x,1.33,.08,.2,.19,.56,8)
        oval('dae2cb',x,1.38,-.45,.19,.06,.24,6)
        for s in (-1,1):
            oval('e3b166',x+s*.114,1.34,-.59,.11,.078,.2,6)
            oval('1c2322',x+s*.105,1.45,.42,.044,.043,.045,5)



def street(register,detail):
    rng=Random(1917)
    tiles=set()
    for l,t,r,b in [(-3,-44,3,44),(-23,-3,40,3),(-11,-22,8,19),(-8,19,9,30),
                    (-21,6,-8,12),(15,-33,19,33),(19,-16,33,17),(32,-32,36,32),
                    (3,-27,33,-23),(3,23,33,27),(-50,-2,-31,2),(-42,-21,-38,17)]:
        tiles.update((x,z) for x in range(l,r) for z in range(t,b))
        detail.rect(X+l,Z+t,X+r,Z+b,'bd9864')
    for x,z in sorted(tiles):
        c=rng.choice(['ba8a60','bc895b','c9956b','b9865d'])
        if x in (-3,2) or z in (-3,2): c='9e5734'
        slab(c,x,z,.98,.984,-.009)
    # The rails sit almost flush with the street at both level crossings.
    for z in range(-51,32):
        crossing=abs(z)<4 or 5<=z<=12
        if not crossing: slab('7a6c59',RAIL-1.61,z,3.22,1,-.012)
        box('955d3b' if crossing else '6f4832',RAIL,.005,z,2.83,.052,.95 if crossing else .33)
    for s in (-1,1):
        box('4b4339',RAIL+s*.88,.055,-9.5,.19,.098,83)
        box('b3997c',RAIL+s*.88,.111,-9.5,.112,.032,83)
        for z in (-50,31):
            box('4c3727',RAIL+s*.84,.47,z,.21,.99,.21)
            box('962e23',RAIL,.9,z,2.76,.34,.21)
        detail.rect(X+RAIL+s*.88-.33,Z-51,X+RAIL+s*.88+.33,Z+32,'665143')
    for x,z in [(-20,6),(-18,13),(-21,-8),(-45,13),(-39,22),(-39,-17),
                (20,-20),(24,20),(37,18),(38,-17),(-6,35),(-21,-36)]:
        for _ in range(24):
            u,v=x+rng.uniform(-1.45,1.45),z+rng.uniform(-1,1)
            blades(rng,u,-.05,v,rng.uniform(.32,.72),['4f792b','9ea642','6f8c31'])
    register('junction-street')


def build(objects,districts,place,register,detail,blocked_rect,tup):
    def put(k,x,z,r=0,yaw=0,y=0):
        place(k,X+x,Z+z,r,yaw,y)
        if k in ('palm','small_palm','longan','tree','banana-clump'):
            detail.dot(X+x,Z+z,2.75,'456833')
        elif r>2.6:
            detail.rect(X+x-3,Z+z-2.5,X+x+3,Z+z+2.5,'864531')
    def structure(k,x,z,w,d,yaw=0):
        put(k,x,z,0,yaw)
        blocked_rect(X+x-w/2,Z+z-d/2,X+x+w/2,Z+z+d/2)
        detail.rect(X+x-w/2,Z+z-d/2,X+x+w/2,Z+z+d/2,'864531')
    def seller(key,name,x,z,yaw,action,description,kind="merchant"):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", '
                       f'position: {tup(X+x,0,Z+z)}, yaw: {yaw}, collision_radius: 0.5, '
                       f'interaction: Some("{action}"), examine: Some("{description}")),')
    rng=Random(1917)
    chart(detail.draw,detail.xy)
    channels(list(zip(BANK,BANK[1:]+BANK[:1])),X,Z,blocked_rect,rng,north_road=False)
    register('utaphao')
    put('utaphao',0,0)
    put('crossing-8',-27,0,0,pi/2)
    detail.rect(X-31,Z-2,X-23,Z+2,'cc9553')
    put('talus',-36,-62,2.1)
    for x,z in [(-30,-49),(-26,-34),(-19,-22),(-30,-12),(-23,-6),(-23,7),
                (-32,14),(-30,25),(-22,34),(-18,36),(-12,46),(-20,50),(-24,56)]:
        put('reed-bank',x,z,0,rng.random()*pi)
    for x,z in [(-30,-44),(-20,-26),(-28,-16),(-30,16),(-24,23),(-20,38),(-18,57)]:
        put('lotus',x,z,0,rng.random()*pi,.018)
    put('fruit_canoe',-26,11,0,-.11)
    put('flower_canoe',-25,-9,0,-.28)
    street(register,detail)
    put('junction-street',0,0)
    engine(register)
    goods(register)
    depot(register)
    counter(register,False)
    counter(register,True)
    sign(register)
    for k,c,t in [('jade','a5ccc0','287263'),('ochre','efbd72','84362b'),('rose','db8c74','295d6b')]:
        shophouse(register,'arcade-'+k,c,t)
    structure('southern-engine',RAIL,-11,2.83,7.54)
    for z in (-17.65,-23.35): structure('coal-wagon',RAIL,z,2.69,5.56)
    structure('junction-hall',-8.25,-14,3.22,5.55)
    # Keep the covered platform walkable between its wooden posts.
    for x in (-10.53,-5.97):
        for z in (-19.82,-16.91,-14,-11.09,-8.18):
            blocked_rect(X+x-.19,Z+z-.19,X+x+.19,Z+z+.19)
    seller('yard_clerk','Freight Clerk',-6,-12.66,1.57,'trade_coal',
           'The clerk buys coal and metal fittings beside the waiting locomotive.')
    for i,z in enumerate([-18,-12,-6,6,12,18,30]):
        structure('arcade-'+['jade','ochre','rose'][i%3],11,z,6.1,5.96,-pi/2)
    for z,yaw in [(-3,0),(3,pi),(-21,pi),(21,0)]:
        put('fish-medallion',11,z,0,yaw,3.4)
    for i,x in enumerate([-6,0,6]):
        structure('arcade-'+['ochre','rose','jade'][i],x,36,5.96,6.1,pi)
    for x,z,yaw in [(-48,9,pi/2),(-48,-7,pi/2),(-45,-20,pi/2),(-38,30,0),
                    (26,-31,0),(26,32,pi),(3,48,pi),(17,47,pi)]:
        put('canal_stilt_house',x,z,4.1,yaw)
    for x,z,yaw in [(25,-6,0),(25,6,pi),(25,-13,0),(25,13,pi)]:
        structure('catch-counter' if z<0 else 'supper-counter',x,z,4.04,1.91,yaw)
    seller('inlet_fishmonger','Som the Fishmonger',25,-4.34,0.0,'trade_gulf',
           'The blue trays hold the morning catch from the four jetties to the east.','fisher')
    seller('inlet_cook','Chai the Cook',25,4.34,3.14,'trade_gulf_food',
           'He buys cooked seafood from the pier hearths.','outfit-marigold')
    for k,x,z,yaw in [('herb_stall',-6,19,pi),('saffron_stall',-6,27,0),
                      ('market_stall',-41,11,pi/2),('market_stall',17,-34,0)]:
        put(k,x,z,3.1,yaw)
    for x,z in [(-20,12),(-20,5),(-20,-5),(-34,4),(-34,-5),(-45,21),
                (5,-22),(5,21),(16,-16),(17,8),(18,20),(31,-21),(31,18),
                (40,-21),(40,0),(40,21),(31,39),(22,39),(-9,44),(4,56)]:
        put('palm',x,z,.8,rng.random()*6)
    for x,z in [(-22,-45),(-40,-35),(-37,-27),(-38,-14),(-56,14),(-43,26),
                (-32,37),(-28,47),(-7,-33),(-8,-41),(7,-44),(17,-26),
                (32,-34),(33,29),(13,40),(9,53),(-8,53),(34,50)]:
        put(rng.choice(['banana-clump','tree','longan']),x,z,.74,rng.random()*6)
    for x,z in [(-4,-5),(-4,-23),(-4,4),(4,4),(4,-5),(4,16),(-11,5),
                (-17,5),(-21,-3),(-33,3),(17,-4),(31,-4),(31,4),(17,4)]:
        put('court_lamp',x,z,.38,pi/2 if x<0 else -pi/2)
    for key,name,area,entry in [
        ('junction','Hat Yai Junction',(-19,-27,-4,-4),(-12,-5)),
        ('fish_market','Morning Fish Market',(16,-18,35,18),(25,1)),
    ]:
        l,t,r,b=area
        x,z=entry
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(X+l,Z+t,X+r,Z+b)}, entry: {tup(X+x,Z+z)}),')
