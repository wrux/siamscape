"""Harvestable tree models. The camera cutaway remains a living plant."""
from math import cos, sin, pi, hypot
from random import Random
from geometry import face, lathe, save


def tint(colour,factor):
    return ''.join(f'{min(255,round(n*factor)):02x}' for n in bytes.fromhex(colour))


def limb(start,end,r,tip,c,sides=6):
    x,y,z=[b-a for a,b in zip(start,end)]
    length=hypot(x,y,z)
    h=hypot(x,z)
    u=(z/h,0,-x/h) if h else (1,0,0)
    v=(y*u[2]/length,(z*u[0]-x*u[2])/length,-y*u[0]/length)
    def ring(p,r):
        return [tuple(a+r*(b*cos(i*2*pi/sides)+d*sin(i*2*pi/sides))
                      for a,b,d in zip(p,u,v)) for i in range(sides)]
    base,top=ring(start,r),ring(end,tip)
    for i in range(sides):
        face(c,base[i-1],base[i],top[i],top[i-1])
    face(c,*top)


def trunk(name,bark,radius,profile):
    """Use identical buttress roots and bark facets across all three states."""
    rng=Random(name)
    n=13
    widths=[rng.uniform(.88,1.1) for _ in range(n)]
    colours=[tint(bark,rng.uniform(.73,1.09)) for _ in range(n)]
    previous=None
    for y,r in profile:
        ring=[(radius*r*w*cos(i*2*pi/n),y,radius*r*w*sin(i*2*pi/n))
              for i,w in enumerate(widths)]
        if previous:
            for i,c in enumerate(colours):
                face(c,previous[i-1],ring[i-1],ring[i],previous[i])
        previous=ring
    for i in range(n):
        face(bark,(0,y,0),ring[i],ring[i-1])
    for j in range(6):
        a=j*pi/3+rng.random()*.35
        d=radius*rng.uniform(1.93,2.54)
        limb((0,.405,0),(d*cos(a),-.017,d*sin(a)),radius*.65,.051,bark,5)


def stump(name,bark,radius):
    rng=Random(name)
    trunk(name,bark,radius,[(-.09,1.5),(.28,1.08),(.49,1.)])
    # The cut face has concentric sapwood rings. Chips stay within the roots.
    for j,c in enumerate(['f4c78c','c2804c','e9aa69','b77140','df9752']):
        r=radius*(.86-.17*j)
        lathe(c,0,.491+.004*j,0,[(0,r),(.006,r)],13)
    for i in range(13):
        a=i*2.4
        d=rng.uniform(.48,.81)
        x,z=d*cos(a),d*sin(a)
        face('efbe80',(x,.012,z),(x+.022,.025,z+.06),(x+.107,.019,z-.026))
    save(name+'-stump')


def leaflet(p,a,length,rise,width,c):
    """A folded leaf, visible from above and from ground level."""
    x,y,z=p
    dx,dz=cos(a),sin(a)
    mid=(x+.46*length*dx,y+.59*rise+.08*length,z+.46*length*dz)
    end=(x+length*dx,y+rise,z+length*dz)
    for s in (-1,1):
        side=(mid[0]-s*dz*width,mid[1]-.52*width,mid[2]+s*dx*width)
        colour=c if s==1 else tint(c,.82)
        for points in ((p,mid,side),(mid,end,side)):
            face(colour,*points)
            face(colour,*points[::-1])


def needles(rng,p,a,size,c):
    """Bundles of outward facing sprays on the last growth of a branch."""
    for j in range(8):
        angle=a+j*2.4
        leaflet(p,angle,rng.uniform(.42,1)*size,rng.uniform(-.12,.69)*size,
                size*.12,tint(c,rng.uniform(.85,1.22)))


def sapling(name,bark,colours,radius):
    rng=Random(name)
    trunk(name,bark,radius,[(-.09,1.5),(.28,1.08),(.49,1.),(.82,.53),(1.28,.09)])
    for j in range(7):
        a=j*2.4
        h=.6+j*.101
        d=.49-.055*j
        end=(d*cos(a),h+.15,d*sin(a))
        limb((0,h-.16,0),end,.069,.022,bark,5)
        if name=='wood-pine':
            needles(rng,end,a,.355,colours[min(2,j//3)])
        else:
            for i in range(5):
                leaflet(end,a+1.33*i,rng.uniform(.21,.37),rng.uniform(.02,.21),
                        .092,colours[min(2,(j+i%2)//3)])
    save(name+'-low')


def pine(name,bark,colours,h):
    rng=Random(369)
    trunk(name,bark,.36,[(-.09,1.5),(.28,1.08),(.49,1.),(2.4,.81),(4,.62),(h,.15)])
    # Interrupted bark ridges on the exposed lower trunk.
    for j in range(38):
        a=j*2.4
        y=rng.uniform(.62,2.83)
        d=.339-.032*y
        limb((d*cos(a),y,d*sin(a)),((d-.009)*cos(a),y+rng.uniform(.12,.38),(d-.009)*sin(a)),
             .036,.012,tint(bark,rng.choice([.6,1.24])),4)
    for j in range(17):
        a=j*2.4
        y=2.27+j*.21
        reach=(1.44-.76*(j/16)**2)*rng.uniform(.8,1.15)
        elbow=(reach*.48*cos(a),y+.21,reach*.48*sin(a))
        limb((0,y,0),elbow,.117,.073,bark)
        for k in (-1,0,1):
            b=a+.84*k
            d=reach*rng.uniform(.42,.67)
            end=(elbow[0]+d*cos(b),y+rng.uniform(.39,.87),elbow[2]+d*sin(b))
            limb(elbow,end,.073,.021,bark,5)
            size=rng.uniform(.48,.74)
            colour=colours[min(2,(j+abs(k))//7)]
            # Dense inner bough beneath a broken outline of lighter needles.
            x,t,z=end
            lathe(colour,x,t,z,[(-size*.24,size*.19),(0,size*.76),(.29*size,.5*size),(.42*size,.09)],6)
            needles(rng,end,b,size,tint(colour,1.16))
            if k==0 and j%2==0:
                lathe('784634',x,t-.26,z,[(0,.028),(.11,.089),(.23,.053)],6)
    needles(rng,(0,h,0),0,.64,colours[-1])


def floor_patch(kind,variant):
    """Small broken-edged mats of duff under a stand, independent of tree state."""
    from geometry import painted_face
    from terrain import blades
    rng=Random(kind+str(variant))
    pine_floor=kind=='pine'
    if pine_floor:
        base='876338'
        litter=['c08442','c99c53','985c31','d6bb7e']
        greens=['437346','57944d','80aa4a']
    elif kind=='dry':
        base='946432'
        litter=['ce7b2a','eaad39','ab5724','c2a248']
        greens=['718334','92a43d','b7b345']
    else:
        base='686135'
        litter=['ae813e','b09a49','995825','d6a85b']
        greens=['487535','699337','91ac4d']
    def colour(x,z):
        k=min(1,max(0,(hypot(x,z)-.5)/1.49))
        d=sin(5*x+z)*7+sin(5*z)*6
        return tuple((1-k)*a+k*b+d for a,b in zip(bytes.fromhex(base),(107,138,71)))
    rings=[]
    for r,y in [(.52,-.016),(1.12,-.03),(1.87,-.06)]:
        ring=[]
        for i in range(19):
            a=i*2*pi/19
            d=r*rng.uniform(.78,1.21)
            ring.append((d*cos(a),y+rng.uniform(-.004,.004),d*sin(a)))
        if rings:
            for i in range(19):
                painted_face(colour,rings[i-1],rings[i],ring[i],ring[i-1])
        else:
            for i in range(19):
                painted_face(colour,(0,-.012,0),ring[i],ring[i-1])
        rings=ring
    for j in range(58):
        a=j*2.4
        d=rng.uniform(.55,2.19)
        x,z=d*cos(a),d*sin(a)
        b=rng.random()*2*pi
        u,v=cos(b),sin(b)
        w=.016 if pine_floor else rng.uniform(.039,.092)
        length=rng.uniform(.12,.31)
        c=rng.choice(litter)
        end=(x+length*u,-.005,z+length*v)
        p=(x-length*.36*u,-.01,z-length*.36*v)
        face(c,p,(x-w*v,.014,z+w*u),end)
        face(tint(c,.78),p,end,(x+w*v,.014,z-w*u))
    for i in range(18):
        a=rng.uniform(0,2*pi)
        d=rng.uniform(.95,2.05)
        x,z=d*cos(a),d*sin(a)
        blades(rng,x,-.06,z,rng.uniform(.16,.43),greens)
    # Pairs of leaflets on arching fronds. Keep the central reach clear.
    for i in range(3):
        a=2.4*i+rng.random()
        x,z=1.42*cos(a),1.42*sin(a)
        for j in range(5):
            b=j*1.257+a
            length=rng.uniform(.36,.63)
            def frond(t):
                return (x+cos(b)*length*t,-.045+length*(1.77*t-1.37*t*t),z+sin(b)*length*t)
            for k in range(5):
                p=frond(k*.2)
                q=frond((k+1)*.2)
                for s in (-1,1):
                    tip=(q[0]-s*sin(b)*(.14-.02*k),q[1]+.05,q[2]+s*cos(b)*(.14-.02*k))
                    c=greens[(j+k//2)%3]
                    face(c,p,q,tip)
                    face(c,p,tip,q)
    if pine_floor:
        for j in range(4):
            a=j*1.59
            lathe('73482f',1.12*cos(a),-.04,1.12*sin(a),[(0,.046),(.09,.095),(.17,.071),(.21,.023)],6)


def forest_floor(objects,register,place):
    # Author one reusable mesh per habitat and variation, outside the
    # interactable hierarchy so leaves never extend a tree's pick surface.
    import re
    rng=Random(761)
    patches=set()
    for row in tuple(objects):
        m=re.search(r'prefab: "(wood-[^"]+|paper-mulberry|grove-teak)", position: \(([^,]+),([^,]+),([^)]+)\)',row)
        if not m:
            continue
        model=m[1]
        kind='pine' if model=='wood-pine' else ('dry' if model in ('wood-padauk','wood-tamarind') else 'green')
        variant=rng.randrange(3)
        key=f'forest-floor-{kind}-{variant}'
        if key not in patches:
            floor_patch(kind,variant)
            register(key)
            patches.add(key)
        place(key,float(m[2]),float(m[4]),yaw=rng.random()*2*pi,y=float(m[3]))
