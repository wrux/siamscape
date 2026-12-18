"""Shared half-roads and low roadside planting, generated in local coordinates."""
from math import cos, sin, pi
from random import Random
from geometry import face, painted_face, lathe
from terrain import blades
from forest import leaflet, limb

# Earth, verge, foliage, flowers. A common buff surface joins the halves.
SOILS = {
    'plain': ('cfa771','90904e',['748d39','5c7937','a7ad46'],'ffbe44'),
    'coast': ('e1bf8c','ada971',['448044','89a44f','6a994c'],'ec8cc2'),
    'hill':  ('b87c58','8b824e',['4a733d','77a44c','567a43'],'ede4c5'),
    'dry':   ('dd9856','b18b50',['b6994c','bda856','998346'],'fbe090'),
}


def zone(x,z):
    if z>0: return 'coast'
    if x<=-320 and z<=-512: return 'dry'
    if z<=-448: return 'hill'
    return 'plain'


def verge_model(region):
    return 'wild-verge' if region=='plain' else 'wild-verge-'+region


def model(region,length):
    return f'track-{length}' if region=='plain' else f'track-{region}-{length}'


def trail(length,widths,region):
    rng=Random(region+str(length))
    earth,edge,*_=SOILS[region]
    soil,grass=bytes.fromhex(earth),bytes.fromhex(edge)
    # Shared endpoints also match when one half is rotated through 180 degrees.
    def section(t):
        fade=min(1,t/6,(length-t)/6)
        shift=fade*(.24*sin(t*.26)+.12*cos(t*.69))
        spread=1.38+.085*fade*sin(.51*t)
        left,right=[2.43+fade*(w-2.43) for w in widths[t%length]]
        xs=(-left-.62,-left,-1.78,-spread-.13,-spread+.13,-.65,
            .65,spread-.13,spread+.13,1.78,right,right+.62)
        rut=.47+fade*(.25*cos(.7*t)+.25*sin(.29*t))
        shade=(0,.86,1,.86-.27*rut,.86-.27*rut,1,1,.86-.27*rut,.86-.27*rut,1,.86,0)
        row=[]
        for x,s in zip(xs,shade):
            x+=shift
            grain=fade*(6*sin(.83*t+.4*x)+5*cos(t*2.1-x))
            if s:
                color=tuple(round(s*((1-fade)*base+fade*c)+grain)
                            for base,c in zip((205,165,112),soil))
            else:
                color=tuple(round((1-fade)*base+fade*g+grain)
                            for base,g in zip((108,133,72),grass))
            row.append(((x,-.032,t),color))
        return row

    a=section(0)
    for j in range(length):
        b=section(j+1)
        colors={(x,z):rgb for (x,_,z),rgb in a+b}
        for k in range(len(a)-1):
            painted_face(lambda x,z:colors[x,z],a[k][0],b[k][0],b[k+1][0],a[k+1][0])
        # Scattered chips feather the edge without creating additional scene entities.
        for n in range(14):
            z=j+rng.uniform(.1,.9)
            x=rng.uniform(-2.6,2.6) if n<7 else rng.choice([-1,1])*rng.uniform(2.42,3.31)
            w=rng.uniform(.025,.14)
            h=-.029+n*.00018
            c=rng.choice([earth,edge,'dfbd89','a88155'])
            face(c,(x-w,h,z),(x,h,z+w*.61),(x+w,h,z),(x+w*.6,h,z-w*.44))
        a=b


def verge(region):
    _,_,leaves,bloom=SOILS[region]
    rng=Random('verge-'+region)
    for j in range(9):
        x,z=rng.uniform(-.65,.65),j*1.16-4.64+rng.uniform(-.23,.23)
        # A low skirt of leaves joins each planting to the ground.
        for k in range(8):
            leaflet((x,-.068,z),k*2.4,.84,.068,.17,leaves[k%3])
        for _ in range(5):
            blades(rng,x+rng.uniform(-.46,.46),-.066,z+rng.uniform(-.55,.55),
                   rng.uniform(.25,.66),leaves)
        if j%3==0:
            lathe('89765d',x,-.068,z,[(0,.31),(.16,.24),(.24,.11)],6)
        if region=='dry':
            for k in range(5):
                p=(x+.32*cos(k*2.4),rng.uniform(.41,.84),z+.32*sin(k*2.4))
                limb((x,-.07,z),p,.016,.009,'b39549',3)
                lathe(bloom,*p,[(0,.018),(.14,.052),(.27,.005)],4)
        elif region=='hill':
            for k in range(5):
                a=k*2.4
                prev=(x,-.068,z)
                for i in range(1,6):
                    t=i/5
                    p=(x+.65*t*cos(a),-.068+.56*sin(t*2.1),z+.65*t*sin(a))
                    limb(prev,p,.014,.009,'73933e',3)
                    for s in [-1,1]:
                        leaflet(p,a+s*.91,.32-.17*t,.04,.048,leaves[k%3])
                    prev=p
        else:
            for k in range(9):
                leaflet((x,-.068,z),k*2.4,rng.uniform(.34,.73),rng.uniform(.24,.58),
                        .14 if region=='coast' else .078,leaves[k%3])
            for k in range(3):
                p=(x+.32*cos(2.4*k),rng.uniform(.32,.61),z+.32*sin(2.4*k))
                limb((x,-.068,z),p,.019,.014,leaves[0],4)
                for petal in range(5):
                    leaflet(p,petal*2*pi/5,.131,.074,.071,bloom)
                lathe('efae42',*p,[(0,.067),(.06,.046)],5)
