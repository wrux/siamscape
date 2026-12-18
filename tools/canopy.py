"""Non-harvestable vegetation. Keep crowns compatible with the existing camera cutaways."""
from math import sin, cos, pi
from random import Random
import re
from geometry import face, lathe, save, verts
from forest import limb, leaflet, tint, trunk
from terrain import blades


def palm(name,h):
    rng=Random(name)
    scale=h/7.7
    # Root flare, slender ringed shaft and old leaf bases under the crown.
    def centre(t):
        return (.045*h*(t+.17*sin(2*pi*t)),t*h,.068*sin(t*pi))
    base=centre(0)
    lathe('775943',0,0,0,[(-.12,.43),(.12,.347),(.45,.238)],9)
    for i in range(20):
        t=i/20
        end=centre(t+.05)
        radius=.223-.075*t+.056*t**9
        limb(base,end,radius,radius-.009,tint('9b7855',rng.uniform(.87,1.08)),9)
        limb(base,centre(t+.006),radius+.012,radius,'644b39',9)
        base=end
    for j in range(8):
        a=j*2.4
        d=rng.uniform(.37,.56)
        limb((0,.27,0),(d*cos(a),-.04,d*sin(a)),.11,.032,'76533c',4)
    for j in range(6):
        a=j*2.4
        p=(base[0]+.29*cos(a),h-.38,.29*sin(a))
        limb((base[0],h-.55,0),(p[0],h+.03,p[2]),.14,.068,'756534',5)
        lathe(rng.choice(['9eac39','a99535','868f33']),*p,
              [(-.23,.068),(-.056,.174),(.126,.153),(.21,.071)],6)
    for j in range(15):
        # Older fronds arch below the crown. Inner spears are shorter and upright.
        age=j/14
        a=j*2.4+rng.uniform(-.16,.16)
        u,v=cos(a),sin(a)
        length=(1.13+2.64*age**.57)*scale*rng.uniform(.93,1.035)
        bend=rng.uniform(-.3,.3)
        colour=tint(['94ac43','669334','437c39','396837','857337'][j//4 if j<14 else 4],
                    rng.uniform(.92,1.09))
        def pt(t,w=0,down=0):
            d=t*length
            offset=w+bend*t*t
            rise=scale*(t*(3.53-.98*age)-t*t*(1.86+2.39*age))
            return (base[0]+u*d-v*offset,h+rise-down,v*d+u*offset)
        # A continuous rib carries separated pointed leaflets.
        for i in range(6):
            limb(pt(i/6),pt((i+1)/6),.059-.008*i,.051-.008*i,'869742',3)
        for side in (-1,1):
            for i in range(13):
                t=.107+i*.064
                size=sin(t*pi)**.67*rng.uniform(.88,1.12)
                spread=(.37+.31*age)*size*scale
                drop=(.19+.48*age)*size*scale
                root=pt(t)
                shoulder=pt(t+.058)
                ridge=pt(t+.083,side*spread*.54,drop*.21)
                tip=pt(t+.145*size,side*spread,drop)
                for pts,c in [((root,shoulder,ridge),colour),
                              ((root,ridge,tip),tint(colour,.81)),
                              ((ridge,shoulder,tip),tint(colour,1.08))]:
                    face(c,*pts)
                    face(c,*pts[::-1])
    # Preserve the root and shaft rings with a compressed green crown.
    low=[v for i in range(0,len(verts),3)
         if max(p[1] for p in verts[i:i+3])<=1.13
         for v in verts[i:i+3]]
    save(name)
    verts.extend(low)
    for k in range(11):
        leaflet(centre(.12 if h>6 else .19),k*2.4,.71-.025*k,.07+.048*k,.133,
                ['71903f','4f7935','92a34a'][k%3])
    save(name+'-low')


def cluster(rng,x,y,z,r,depth,colour):
    """Layered crowns with shaded undersides, broken lobes and exposed leaf sprays."""
    n=9
    rim=[rng.uniform(.74,1.15) for _ in range(n)]
    ripple=[rng.uniform(-.21,.19) for _ in range(n)]
    def point(i,s,t):
        a=i*2*pi/n
        return (x+r*s*rim[i]*cos(a),y+depth*(t+s*ripple[i]),z+r*s*rim[i]*sin(a))
    for i in range(n):
        c=tint(colour,rng.uniform(.86,1.1))
        a,b=point(i,1,0),point(i-1,1,0)
        p,q=point(i,.59,.54),point(i-1,.59,.54)
        l,m=point(i,.76,-.29),point(i-1,.76,-.29)
        face(tint(c,.74),m,l,(x,y-depth*.39,z))
        face(tint(c,.85),b,a,l,m)
        face(c,b,q,p,a)
        face(tint(c,1.1),q,(x,y+depth*.71,z),p)
        # Small irregular fans extend from the rim instead of floating above it.
        angle=i*2*pi/n
        for j in range(3):
            t=angle+.79*(j-1)
            dx,dz=cos(t),sin(t)
            size=r*rng.uniform(.22,.42)
            tip=(a[0]+size*dx,a[1]+rng.uniform(-.37,.15),a[2]+size*dz)
            mid=(a[0]+.48*size*dx,(a[1]+tip[1])*.5+.077,a[2]+.48*size*dz)
            wing=(mid[0]-.14*dz,mid[1]-.086,mid[2]+.14*dx)
            other=(mid[0]+.14*dz,mid[1]-.086,mid[2]-.14*dx)
            face(c,a,wing,tip,other)
            face(tint(c,.78),other,tip,wing,a)
    return [point(i,1,0) for i in range(n)]


# Height, lateral extent of branches, depth of crown, bark and foliage.
TREES={
    'blossom-tree': (6.8,2.34,1.58,'71462f',['446f34','69913e','82a441']),
    'river-shade':  (7.2,2.22,1.71,'644835',['285c3c','387848','6e983d']),
    'dry-canopy':   (5.9,2.56,.91,'785338',['62662e','86883b','a2a145']),
    'ridge-evergreen': (10.6,2.08,1.21,'6f4930',['214436','3e7751','8aad51']),
    'hill-laurel':  (8.3,1.71,1.92,'634636',['254b35','356545','659040']),
}


def crown(name,low=False):
    h,reach,depth,bark,colours=TREES[name]
    rng=Random(name)
    upper=[(.85,.74),(1.16,.27)] if low else [(1.18,.91),(2.54,.76),(h*.65,.38)]
    trunk(name,bark,.4,[(-.125,1.46),(.27,1.06),*upper])
    for j in range(8):
        a=j*2.4
        blades(rng,.56*cos(a),-.081,.56*sin(a),rng.uniform(.27,.59),colours)
    if low:
        for j in range(17):
            leaflet((0,.67+.029*j,0),2.4*j,.86-.028*j,.25+.01*j,.146,colours[j//6])
        return
    if name=='ridge-evergreen':
        # A forked leader with gaps between the lower whorls. Keep the
        # uppermost leaves off-axis so neighbouring trees turn differently.
        fork=(0,h*.58,0)
        for j in range(3):
            a=j*2.4
            tip=(cos(a)*.89,h-j*.84,sin(a)*.89)
            limb(fork,tip,.175,.064,bark,7)
            cluster(rng,*tip,1.24,depth,colours[2 if j==0 else 1])
        for j in range(11):
            a=2.4*j
            y=3.42+j*.41
            d=reach*(1.19-.026*j)*rng.uniform(.84,1.12)
            joint=(d*.53*cos(a),y+.72,d*.53*sin(a))
            limb((0,min(y,h*.64),0),joint,.15,.092,bark)
            for side in (-1,1):
                b=a+.32*side
                end=(d*cos(b),y+1.1+.23*side,d*sin(b))
                limb(joint,end,.09,.03,bark,5)
                cluster(rng,*end,1.23-.035*j,depth*.82,colours[(j+1)//5])
        return
    for i in range(8):
        a=2.4*i+rng.uniform(-.18,.18)
        d=reach*rng.uniform(.72,1.02)
        y=h-depth*(1.41-.136*i)+rng.uniform(-.19,.19)
        elbow=(d*.44*cos(a+.22),y-.86,d*.44*sin(a+.22))
        limb((0,2.17+i*.205,0),elbow,.189,.12,bark)
        end=(d*cos(a),y,d*sin(a))
        limb(elbow,end,.134,.054,tint(bark,1.11))
        fringe=cluster(rng,*end,1.45,depth,colours[i//4])
        twig=(d*1.16*cos(a+.43),y+.41,d*1.16*sin(a+.43))
        limb(elbow,twig,.082,.028,bark,5)
        cluster(rng,*twig,.87,depth*.61,colours[1])
        if name=='blossom-tree':
            for k in range(4):
                p=fringe[(round(a*9/(2*pi))+k-1)%9]
                for j in range(5):
                    leaflet(p,j*1.257,.226,.133,.093,'fab0a0' if j%2 else 'ffdfbf')
                lathe('f6ad43',*p,[(0,.06),(.11,.08)],5)
        elif name=='river-shade' and i%2==0:
            start=twig
            for k in range(6):
                stop=(start[0]+.062*sin(k*2),start[1]-.325,start[2]+.045*cos(k))
                limb(start,stop,.026,.021,'536331',3)
                leaflet(stop,a+(-1)**k,.25,-.202,.102,'6e913a')
                start=stop
    for j in range(4):
        a=2.4*j
        cluster(rng,.92*cos(a),h-.5+.11*j,.92*sin(a),1.55,depth,colours[2])


def blossom():
    crown('blossom-tree')
    save('blossom-tree')
    crown('blossom-tree',low=True)
    save('blossom-tree-low')


def regional(objects,register,ridges):
    for name in TREES:
        if name=='blossom-tree':
            continue
        crown(name)
        canopy=[v[:3] for v in verts if v[1]>1.7 and max(abs(v[0]),abs(v[2]))>.5]
        x,y,z=zip(*canopy)
        w,d=2*max(map(abs,x))+.06,2*max(map(abs,z))+.06
        register(name,f'sight_boxes: [(0.,{min(y)-.03:.2f},0.,{w:.2f},{max(y)-min(y)+.06:.2f},{d:.2f}),'
                 f'(0.,0.,0.,1.,{min(y)+.1:.2f},1.)], cutaway_model: Some("models/{name}-low.glb"), ')
        crown(name,low=True)
        save(name+'-low')
    # Resolve after the geography passes that clear provisional scenery.
    # Key by coordinates to keep existing placements stable when districts change.
    for i,row in enumerate(objects):
        m=re.search(r'prefab: "(tree|small_palm|palm)", position: \(([^,]+),([^,]+),([^)]+)\)',row)
        if not m or 'interaction: Some' in row:
            continue
        kind=m[1]
        x,y,z=map(float,m.groups()[1:])
        roll=Random(str((x,z))).random()
        if any(max(abs(x-u),abs(z-v))<=r+4 for u,v,r,_,_ in ridges):
            replacement='ridge-evergreen' if roll<.35 else ('hill-laurel' if roll<.83 else 'tree')
        elif x<=-320 and z<=-512:
            replacement='dry-canopy' if kind=='tree' else 'sugar-fan'
        elif y>0 or z<-448:
            replacement='hill-laurel' if roll<.69 else 'tree'
        elif kind=='tree' and roll<(.86 if z>0 else .64):
            replacement='river-shade'
        else:
            continue
        label={'ridge-evergreen':'Ridge Evergreen','hill-laurel':'Hill Laurel','dry-canopy':'Dry Woodland Tree','sugar-fan':'Fan Palm',
               'river-shade':'River Shade Tree','tree':'Flowering Tree'}[replacement]
        row=re.sub('name: "(Tree|Palm|Small Palm)"',f'name: "{label}"',row)
        objects[i]=row.replace(f'prefab: "{kind}"',f'prefab: "{replacement}"')
