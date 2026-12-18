"""Bangkok to the Gulf, with a fictional western canal to the old island."""
from math import pi, sin, cos
from random import Random
import re
from crossings import HALF_LANE
from geography import banks, chart_water, coast, emit
from geometry import painted_face, foliage, lower
from forest import limb
from terrain import slab

# Follow the southwest edge of Ayutthaya.OUTER, then meet thonburi.BANK.
CANAL = [(-89,-47,-47),(-82,-55,-34),(-77,-59,-43),(-69,-67,-55),
         (-62,-72,-66)]
LOWER = [(61,-72,-65),(70,-78,-66),(84,-80,-67),(100,-73,-59),
         (115,-74,-61),(124,-76,-64),(132,-76,-64),(145,-82,-68),
         (161,-78,-63),(177,-81,-64),(194,-84,-68),(207,-79,-64),
         (220,-62,-46),(232,-48,-33),(243,-41,-26),(252,-40,-24),
         (260,-40,-24),(269,-39,-24),(275,-40,-22),(281,-41,-18),
         (284,-42,-13),(285,-45,-13)]
BRIDGES = [(128,-70,12),(256,-32,16)]


def chart(draw,xy):
    for path in [CANAL,LOWER]:
        draw.line([xy((l+r)/2,z) for z,l,r in path],'#357f86',6)


def channel(key,path,place,register,detail,blocked_rect):
    rng = Random(key)
    chart_water(detail,path)
    start = path[0][0]
    def tint(x,z):
        left,right = banks(path,z)
        # Preserve the deep channel at the two open joins and blend the
        # estuary into the existing Gulf shallows over the last eleven metres.
        distance = max(0,min(x-left,right-x))
        if key=='western-canal' and z<=-82:
            distance=max(0,x-left)
        teal = min(1,max(0,(z-273)/11))
        depth = min(1,distance/4.1)**.62
        if z>280:
            depth += (1-depth)*min(1,(z-280)/4)
        shimmer = 4*sin(x*2+z*.41)+3*sin(z*2.14-x*.72)
        return tuple(round(s+(a+(b-a)*teal-s)*depth+shimmer)
                     for s,a,b in zip((189,171,114),(48,121,124),(88,188,180)))
    for z in range(start,path[-1][0]):
        l,r = banks(path,z)
        a,b = banks(path,z+1)
        # Leave only the wooden decks open. At the delta merge into the
        # existing blocked Gulf and stop when the west bank reaches the sea.
        for n in range(4):
            t = z+n/4
            left,right = banks(path,t+.125)
            if z>=281:
                right = min(right,coast(t+.125)+.6)
            if right<=left:
                continue
            lo,hi = t,t+.25
            for bridge,_,_ in BRIDGES:
                if lo<bridge<hi+HALF_LANE:
                    hi=min(hi,bridge-HALF_LANE)
                elif bridge<=lo<bridge+HALF_LANE:
                    lo=bridge+HALF_LANE
            if hi>lo:
                blocked_rect(left,lo,right,hi)
        # Narrow the delta into the sloping Gulf shoreline instead of
        # extending a rectangular tongue of river over the sea.
        if z>=280:
            r=min(r,coast(z)+1)
            b=max(a,min(b,coast(z+1)+1))
        def point(left,right,i,row):
            x = left+(right-left)*i/16
            return x,.031+.002*sin(2*x+row),row
        for i in range(16):
            painted_face(tint,point(l,r,i,z),point(a,b,i,z+1),
                         point(a,b,i+1,z+1),point(l,r,i+1,z))
        for _ in range(3):
            mid,end = (l+a)/2,(r+b)/2
            x = rng.uniform(mid+.4,end-.7)
            slab(rng.choice(['6faaa3','8dbfa5','669b92']),x,z+.5,.38,.056,.038)
        if (z+1)%128==64 or z+1==path[-1][0]:
            centre=(start+z+1)/2
            emit(f'{key}-{start}',round(sum(banks(path,centre))/2),centre,register,place)
            start=z+1


def mangrove(register):
    rng=Random(521)
    # Prop roots fan from the low trunk into tidal mud.
    for i in range(11):
        a=i*2.4
        u,v=cos(a),sin(a)
        r=rng.uniform(.72,1.52)
        start=(0,rng.uniform(.74,1.33),0)
        bend=(u*r*.73,.56,v*r*.73)
        limb(start,bend,.126,.083,'674835',5)
        limb(bend,(u*r,-.17,v*r),.086,.052,'503d31',5)
        limb(bend,(u*r-.31*v,-.14,v*r+.31*u),.063,.032,'493c34',4)
    # Keep the trunk to the root junction in the cutaway.
    joint=(.055,1.41,0)
    limb((0,-.14,0),joint,.26,.19,'67503c')
    limb(joint,(.09,2.28,0),.19,.14,'67503c')
    for i in range(8):
        a=i*2.4
        y=2.15+i*.19
        d=1.54-i*.14
        tip=(cos(a)*d,y,sin(a)*d)
        limb((0,1.42,0),tip,.122,.046,'6a533e',5)
        foliage(rng,*tip,1.06,['325a40','437247','54833a','759539'][i//2],7)
    lower('tidal-mangrove',1.48,'(0.,0.,0.,5.7,4.6,5.7)',register)


def build(objects,districts,place,register,detail,blocked_rect,tup,groups):
    # Preserve existing IDs. Only retire decorative props covered by water.
    def covered(line):
        m = re.search(r'prefab: "([^"]+)", position: \(([^,]+),[^,]+,([^)]+)\)',line)
        if not m:
            return False
        kind,x,z = m[1],float(m[2]),float(m[3])
        if kind=='talus' and (x,z) in [(-69,-62),(-73,-59),(-68,61),(-72,58)]:
            return True
        if kind not in ('tree','palm','small_palm','banana-clump','wild-verge-coast',
                        'reed-bank','lotus','hill-laurel','river-shade'):
            return False
        pair=banks(CANAL,z) or banks(LOWER,z)
        return pair and pair[0]-1.25<x<pair[1]+1.25
    objects[:]=[line.replace('"country-1"','"bank-grass"')
                if 'position: (-128.0,0.0,128.0)' in line or 'position: (0.0,0.0,128.0)' in line
                else line for line in objects if not covered(line)]
    channel('western-canal',CANAL,place,register,detail,blocked_rect)
    channel('lower-phraya',LOWER,place,register,detail,blocked_rect)
    for z,x,width in BRIDGES:
        place('crossing-'+str(width),x,z,0,pi/2)
        detail.rect(x-width/2,z-2,x+width/2,z+2,'cd9848')
        for side in (-1,1):
            place('court_lamp',x+side*(width/2+1),z+3,.32)
    mangrove(register)
    rng=Random(622)
    for z in range(68,280,4):
        if abs(z-128)<7 or abs(z-256)<7: continue
        for side,x in enumerate(banks(LOWER,z)):
            if 260<z<275 and side: continue
            if z>=226 and rng.random()<.74:
                place('tidal-mangrove',x+(.48 if side else -.48),z,.55,rng.random()*6)
            elif rng.random()<.54:
                place('reed-bank',x,z,0,rng.random()*6)
            else:
                place('lotus',x+(-.7 if side else .7),z,0,rng.random()*6,.04)
    for x,z in [(-57,-78),(-62,-69),(-72,64),(-76,67),(-80,75),(-66,75),
                (-43,248),(-25,248),(-40,263),(-24,262),(-39,271),(-23,273)]:
        place('reed-bank',x,z,0,rng.random()*6)
    for x,z in [(-71,89),(-72,148),(-74,193),(-32,267)]:
        place('fruit_canoe',x,z,0,.21)
    for x,z in [(-17,248),(-16,265),(-17,274),(-58,230),(-83,136),(-84,120)]:
        kind='teak_home' if z in (120,248,274) else 'canal_stilt_house'
        place(kind,x,z,4.1,pi/2 if x<-50 else -pi/2)
        detail.rect(x-3,z-3,x+3,z+3,'864531')
    districts.insert(0,'(id: "pak_nam", name: "Pak Nam", bounds: (-44.,239.,-12.,282.), entry: (-22.,256.)),')
    for i,z in enumerate((265,270)):
        bank=banks(LOWER,z)[1]
        objects.append(f'(id: "estuary_crab_{i}", name: "Estuary Jetty", prefab: "jetty-mud_crab", position: {tup(bank+.15,0,z)}, yaw: 3.14159, interaction: Some("catch_mud_crab"), alternatives: ["borrow_crab_pot"], examine: Some("A crab pot hangs in the brackish water below the boards.")),')
    groups.append('["estuary_crab_0", "estuary_crab_1"],')
    objects.append('(id: "estuary_hearth", name: "Pak Nam Hearth", prefab: "rice-hearth", position: (-18.,0.,260.), yaw: 0., collision_radius: 1.1, interaction: Some("cook_mud_crab")),')
