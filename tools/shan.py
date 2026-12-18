"""A limestone saddle on the west road between the highlands and Popa."""
from math import cos, sin, pi
from random import Random
from forest import limb, tint
from geometry import face, foliage, lower, painted_face
from minerals import block
from terrain import blades

# Leave the sightline from the track to the white seams open.
CRAGS = [(-321,-659,0,.25),(-327,-655,1,1.72),(-315,-656,1,3.7),
         (-340,-650,1,2.64),(-295,-620,0,5.1),(-301,-622,1,4.8)]
PINES = [
    [(-336,-646),(-333,-651),(-332,-656),(-342,-656),(-346,-650),(-349,-645)],
    [(-311,-650),(-307,-646),(-302,-650),(-298,-646),(-292,-645)],
    [(-329,-630),(-325,-625),(-320,-628),(-315,-623),(-313,-631),
     (-308,-626),(-305,-632),(-300,-628),(-295,-633),(-290,-628)],
]
SEAMS = [(-325,-650),(-321,-652),(-317,-650)]


def limestone(index,register):
    rng=Random(773+index)
    radius,height=[(4.6,14),(3.25,8)][index]
    # Correlated flutes and ledges on neighbouring layers.
    count=27
    ribs=[rng.uniform(.8,1.04) for _ in range(count)]
    shades=[rng.uniform(.86,1.12) for _ in ribs]
    last=None
    for y,w,c in [(-.35,1.06,None),(.84,1,'706855'),(1.02,.96,'898170'),
                  (height*.38,.83,'a49c86'),(height*.41,.89,'807969'),
                  (height*.61,.8,'bfb6a2'),(height*.78,.67,'aba598'),
                  (height*.93,.49,'ccc5ab'),(height,.29,'868752')]:
        ring=[]
        for j,r in enumerate(ribs):
            a=2*pi*j/count
            d=radius*w*r*rng.uniform(.96,1.05)
            h=y+.054*y*sin(a*3+index)+.085*y*cos(a)
            ring.append((d*cos(a)+.06*y,h,d*sin(a)-.04*y))
        if last:
            for j in range(count):
                face(tint(c,shades[j]),last[j-1],ring[j-1],ring[j],last[j])
        last=ring
    for j in range(count):
        face('83904c',ring[j],ring[j-1],(.06*height,height,-.04*height))
    # Scree persists when the camera cuts through the cliff.
    for j in range(38):
        a=j*2.4
        x,z=radius*cos(a),radius*sin(a)
        foliage(rng,x,.11,z,rng.uniform(.24,.79),rng.choice(['918874','afa58e','6d665a']),5)
        blades(rng,x*1.12,-.06,z*1.12,.6,['918834','75772a','b7a656'])
    for j in range(13):
        a=j*2.4
        y=rng.choice([.39,.79,.96])*height
        d=radius*(1.04-.72*y/height)
        x,z=d*cos(a)+y*.06,d*sin(a)-y*.04
        limb((x-.8*cos(a),y-.6,z-.8*sin(a)),(x,y+.38,z),.14,.05,'564531')
        foliage(rng,x,y+.42,z,rng.uniform(.65,1.34),rng.choice(['426435','66823a','839243']),7)
    # Split vertical ribs expose older, darker beds under the chalk.
    for j in range(16):
        a=j*2.4
        d=radius*rng.uniform(.71,.87)
        block(rng,d*cos(a),-.15,d*sin(a),.86,.78,height*rng.uniform(.16,.66),
              ['8c8678','a19d91','afa895','c5bea3'],lean=.33,cap=.47)
    size=radius*2
    lower(f'shan-crag-{index}',1.2,f'(0.,0.,0.,{size}, {height+2}.,{size})',register)


def scree(register):
    rng=Random(55)
    # Narrow footpath fans out over the spoil at the three deposits.
    last=None
    for i,width in enumerate([6,7,7.6,7.4,7,6.8,6.2,5.4,3.3,2,1.48,1.4,1.6,2]):
        z=i-15
        row=[(width*j/8+.42*sin(i*.8)+rng.uniform(-.18,.18),-.044,z)
             for j in range(-8,9)]
        if last:
            def soil(x,z):
                weight=min(1,max(0,(abs(x)-width*.72)/(width*.28)))
                grain=8*sin(x*5+z*2)+5*cos(x*8-z)
                return tuple(a+(b-a)*weight+grain for a,b in zip((183,152,108),(104,132,71)))
            for j in range(16):
                painted_face(soil,last[j],row[j],row[j+1],last[j+1])
        last=row
        for _ in range(round(width*4)):
            x=rng.uniform(-width,width)
            size=rng.uniform(.04,.23) if i<7 else rng.uniform(.02,.09)
            block(rng,x,-.065,z+rng.random(),size,size*.81,.05+size*.45,
                  ['92887c','b3a992','d2c6a9'],sides=4)
    register('shan-scree')


def meadow(register):
    rng=Random(513)
    for _ in range(85):
        x,z=rng.uniform(-3,3),rng.uniform(-2,2)
        h=rng.uniform(.25,.67)
        blades(rng,x,-.06,z,h,['81943e','b4af4d','849048','c5b961'])
        if rng.random()<.28:
            limb((x,-.06,z),(x+.12,h,z),.022,.014,'708234',4)
            for j in range(5):
                a=j*2*pi/5
                u,v=.12*cos(a),.12*sin(a)
                face('ffce35',(x+.12,h,z),(x+.12+u-.52*v,h+.06,z+v+.52*u),
                     (x+.12+u+.52*v,h+.06,z+v-.52*u))
    register('shan-meadow')


def build(objects,districts,place,register,detail,tup,groups):
    districts.append('(id: "shan_ridge", name: "Shan Ridge", bounds: (-353.,-665.,-285.,-613.), entry: (-321.,-640.)),')
    for i in range(2):
        limestone(i,register)
    for x,z,i,yaw in CRAGS:
        r=[4.6,3.25][i]
        place(f'shan-crag-{i}',x,z,r,yaw,name='Limestone Bluff')
    scree(register)
    place('shan-scree',-321,-640)
    detail.draw.line([detail.xy(-321,-642),detail.xy(-321,-652)],'#be9b68',5)
    detail.draw.ellipse([detail.xy(-328,-655),detail.xy(-314,-648)],'#ad976e')
    meadow(register)
    rng=Random(933)
    for x,z in [(-329,-646),(-333,-647),(-313,-645),(-307,-650),(-300,-646),
                (-325,-631),(-318,-631),(-314,-626),(-308,-630),(-303,-626),
                (-299,-633),(-291,-634),(-344,-646),(-336,-653)]:
        place('shan-meadow',x,z,yaw=rng.random()*pi)
    for k,sites in enumerate([SEAMS,*PINES]):
        name,model,action,tool,r=(
            ('Khasi Pine','wood-pine','cut_pine','hatchet',.9) if k else
            ('Limestone Deposit','seam-limestone','mine_limestone','pickaxe',1.15))
        ids=[]
        for j,(x,z) in enumerate(sites):
            ident=f'shan_{action}_{k}_{j}'
            ids.append(f'"{ident}"')
            objects.append(f'(id: "{ident}", name: "{name}", prefab: "{model}", position: {tup(x,0,z)}, '
                           f'yaw: {rng.random()*2*pi:.3f}, interaction: Some("{action}"), '
                           f'alternatives: ["borrow_{tool}"], collision_radius: {r}),')
            if k:
                place(f'forest-floor-pine-{j%3}',x,z,yaw=rng.random()*2*pi)
            else:
                detail.rect(x-1,z-1,x+1,z+1,'877467')
        groups.append('['+', '.join(ids)+'],')
