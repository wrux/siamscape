"""Rock shelves, wave-cut cliffs and forested islands on the southern route."""
from math import cos, sin, pi
from random import Random
from geometry import face, foliage, lower
from forest import tint
from bagan import loft


# Heights along the ridge from west to east. The smaller skerry also occurs
# at river crossings, so sea foam belongs only on the offshore variants.
PROFILES = {
    'coral-stack': (3, 8, 13, 11, 6, 4, 2),
    'coral-skerry': (1.7, 2.1, 3.2, 4, 3.5, 2.3, 1.9),
    'gulf-saddle': (5, 13, 10, 5, 7, 11, 3),
    'gulf-ridge': (2, 3, 4, 6, 8, 9, 4),
}
OFFSHORE = {331:'gulf-saddle',313:'gulf-ridge',377:'gulf-ridge',
            407:'gulf-saddle',426:'gulf-ridge',459:'gulf-saddle',535:'gulf-ridge'}


def cliff(rng,x,z,h,w,lean,base,cap):
    # Vertical seams follow the same jutting faces through the tidal notch.
    facets = [(rng.uniform(.81,1.13),rng.uniform(.78,1.09)) for _ in range(9)]
    last = None
    for y,r,colour in [(-.24,1.08,'374444'),(.46,.91,'515c57'),
                       (.68,.86,'70685a'),(.87,1.04,'c3b697'),
                       (.86+.22*(h-.86),1.,base),(.86+.63*(h-.86),.92,base),
                       (.86+.88*(h-.86),.77,cap),(h,.46,cap)]:
        row = []
        for i,(scale,shade) in enumerate(facets):
            a = i*2*pi/len(facets)
            t = max(0,(y-.86)/(h-.86))
            d = w*r*scale*rng.uniform(.94,1.06)
            row.append((x+d*cos(a)+lean*t,y+t*rng.uniform(-.18,.18),z+.78*d*sin(a)))
        if y == .46:
            # Close each shelf in the cutaway. Slight differences in height
            # keep intersecting shelves from fighting for the same pixels.
            for i,(px,py,pz) in enumerate(row):
                row[i] = (px,py+.046*sin(x+z),pz)
            face('887e68',*row[::-1])
        if last:
            for i,(_,shade) in enumerate(facets):
                face(tint(colour,shade*rng.uniform(.94,1.06)),last[i-1],row[i-1],row[i],last[i])
        last = row
    face(cap,*last[::-1])
    if h<2.1:
        return
    # Slanted ribs and staggered ledges interrupt the long vertical faces.
    # Use a local seed so a change to one ledge cannot move another spine.
    chips = Random((x+7)*17+z)
    for i in range(7):
        a = i*2.4
        u,v = cos(a),sin(a)*.78
        if x*u*.72+z*v < .55:  # buried between adjacent rock spines
            continue
        def point(t,d,rad):
            cx = x+lean*t+w*(d*u+.23*(t-.5)*v)
            cz = z+w*(d*v-.23*(t-.5)*u)
            return cx,.86+t*(h-.86),cz,rad,rad*.83
        t = chips.uniform(.18,.81)
        r = chips.uniform(.29,.58)
        c = tint(base,chips.uniform(.71,1.15))
        loft(c,[point(.0,.64,.03),point(.13,.91,r*1.19),point(t,.91,r),
                point(t+.084,.73,r*.63),point(t+.15,.41,0)],5)
        if i%2:
            loft(tint(cap,1.13),[point(t-.14,.64,.04),point(t-.03,.97,r*1.13),
                                 point(t,1.,r),point(t+.03,.55,0)],5)
        else:
            px,py,pz,_,_ = point(t,.95,0)
            foliage(chips,px,py,pz,r*1.35,chips.choice(['657d37','476737','778941']),4)



def island(name,rng,register):
    detail = Random(name)
    ridge = PROFILES[name]
    small = name=='coral-skerry'
    for i in range(17):
        # Seven joined spines, then five flanking ledges on each shore.
        if i<7:
            x,z = (i-3)*1.28,detail.uniform(-.34,.34)
            height = ridge[i]
        else:
            j = (i-7)%5
            x,z = (j-2)*1.61,(1 if i<12 else -1)*detail.uniform(1.85,2.38)
            height = ridge[j+1]*detail.uniform(.37,.71)
        h = max(1.38,height*rng.uniform(.91,1.07))
        w = rng.uniform(1.48,1.84) if i<7 else rng.uniform(1.27,1.66)
        lean = rng.uniform(-.53,.53)
        base = rng.choice(['938374','766f68','a6907b','a99f8d','83796c'])
        cap = rng.choice(['988c73','817763','998b71','74685d','756956'])
        cliff(detail,x,z,h,w,lean,base,cap)
        # Climbing greenery breaks up the light faces beneath the crown.
        colour = rng.choice(['48703c','3e673b','72933e','335d3d'])
        foliage(rng,x+lean,h-.06,z,w*.83,colour,7)
        for j in range(3):
            a = j*2.4+i
            u,v = cos(a),sin(a)
            px,pz = x+lean*.82+w*.67*u,z+w*.52*v
            foliage(detail,px,h-.19,pz,w*.47,tint(colour,detail.uniform(.9,1.23)),5)
            if h>3 and j!=1:
                length = detail.uniform(.17,.46)*h
                for k in range(3):
                    t = k*.23
                    xx,zz = px+w*u*(.11+t*.66),pz+w*v*(.09+t*.54)
                    loft(tint(colour,1-.32*t),
                         [(xx,h-length*(1-t),zz,.025,.025),
                          (xx,h-.46,zz,.22,.21),(px,h-.12,pz,.28,.28)],4)
    # Detached blocks at the foot keep the coastline irregular from above.
    for i in range(24):
        a = i*2.4
        x,z = 4.86*cos(a),3.23*sin(a)
        w = detail.uniform(.32,.87)
        loft(detail.choice(['71695c','515650','878479']),
             [(x,-.13,z,w,w),(x,.38,z,.84*w,.77*w),
              (x+.19,.4+.68*w,z,0,0)],6)
        face('797565',*((x+.84*w*cos(j*pi/3),.38,z+.77*w*sin(j*pi/3))
                         for j in reversed(range(6))))
    if name in OFFSHORE.values():
        for i in range(53):
            a = 2*pi*i/53
            b = a+detail.uniform(.05,.125)
            radius = detail.uniform(.96,1.06)
            def point(t,r):
                return (6.1*r*cos(t),.052,4.5*r*sin(t))
            face('b9e9da',point(a,radius),point(b,radius),
                 point(b,radius+.03),point(a,radius+.044))
    lower(name,.53,f'(0.,0.,0.,14.,{6 if small else max(ridge)+3}.,10.)',register)


def build(register,rng):
    # Preserve the shared material sequence for the later town meshes.
    for name in PROFILES:
        island(name,rng if name.startswith('coral-') else Random(name+'-stone'),register)


if __name__=='__main__':
    from geometry import save
    build(lambda name,extra:save(name),Random(4803))
