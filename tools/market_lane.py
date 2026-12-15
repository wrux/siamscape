"""Rebuild the market paving and festival strings with python3 tools/market_lane.py."""
from math import pi, cos, sin, atan2, hypot
from random import Random
from geometry import face, box, lathe, save, dark, gold, wood

rng = Random(871)
# The mortar bed sits below the slabs. Vary one clipped corner and the stone
# flakes on each tile. All the floor faces share a single vertex-painted mesh.
def slab(x, z, w, d, palette):
    y = .063
    a, b = w / 2 - .016, d / 2 - .016
    chip = rng.choice([.018, .03, .08, .13])
    face(rng.choice(palette), (x-a,y,z-b), (x-a,y,z+b),
         (x+a-chip,y,z+b), (x+a,y,z+b-chip), (x+a,y,z-b))
    for _ in range(rng.randrange(4)):
        u, v = x+rng.uniform(-.7,.7)*a, z+rng.uniform(-.7,.7)*b
        r = rng.uniform(.025,.085)
        face(rng.choice(palette), (u-r,y+.003,v), (u,y+.003,v+r*.6), (u+r,y+.003,v-r*.2))

stones = ['a79277','b3a185','aa957b','ac967b','b5a387','9f8b73','aa987f']
clay = ['925338','a56343','8e5137','a05a3b','99563a']
for i in range(37):
    z = (i-18)*1.5
    for j in range(6):
        slab((j-2.5)*1.5,z,1.5,1.5,stones)
    for s in (-1,1):
        for j in range(3):
            for k in (-1,1):
                slab(s*(5.25+j*1.5),z+.375*k,1.5,.75,clay)
        for dx,color in [(-.08,'624631'),(.08,'d29a58')]:
            box(color,4.5*s+dx,.05,z,.15,.046,1.495)
        # Lozenge borders set into the two sides of the thoroughfare.
        x = 4.08*s
        for radius,y,c in [(.276,.069,'805037'),(.19,.073,'d7ad69'),(.107,.077,'724532')]:
            face(c,(x-radius,y,z),(x,y,z+radius),(x+radius,y,z),(x,y,z-radius))
# Inlaid brass and blue-green stone rosette at the centre of the lane.
def polar(a,r,y):
    return (sin(a)*r,y,cos(a)*r)
for i in range(48):
    a,b = i*pi/24,(i+1)*pi/24
    for r,t,c in [(0,1.82,'53645a'),(1.82,1.94,'cc9f59'),(1.94,2.15,('874930','a9643f')[i%2]),(2.15,2.21,'664330')]:
        face(c,polar(a,r,.071),polar(a,t,.071),polar(b,t,.071),polar(b,r,.071))
for i in range(12):
    a = i*pi/6
    for s,c in [(-1,'d99b47'),(1,'f2cb76')]:
        pts = [polar(a,.28,.078),polar(a+s*.226,.97,.078),polar(a,1.75,.078)]
        face(c,*(pts if s<0 else pts[::-1]))
lathe('bd773b',0,.072,0,[(0,.42),(.01,.42)],12)
lathe('ffdc8a',0,.082,0,[(0,.29),(.01,.29)],12)
save('market-stonework')

# Anchor each garland to the ridge beams on opposite sides of the lane.
for x in (-8,8):
    lathe(wood,x,4.3,0,[(0,.098),(2.25,.085)],8)
    lathe(gold,x,6.31,0,[(0,.15),(.18,.16),(.48,.01)],8)
def height(x):
    return 5.08+1.27*(x/8)**2
for i in range(32):
    x = -8+i*.5
    y,dy = height(x),height(x+.5)-height(x)
    box(dark,x+.25,y+dy*.5,0,hypot(.5,dy)+.02,.046,.045,atan2(dy,.5))
for i in range(-4,5):
    x = i*1.72
    y = height(x)-.67
    box(dark,x,y+.53,0,.037,.4,.037)
    shade = ['ec6030','f6ac32','ce3223','ff9435'][i%4]
    lathe(shade,x,y,0,[(-.39,.154),(-.29,.285),(-.07,.353),(.14,.34),(.30,.262),(.39,.14)],10)
    for s in (-1,1):
        lathe(gold,x,y+s*.38,0,[(-.045,.193),(.044,.193)],10)
        lathe('ab4626',x,y+s*.21,0,[(-.016,.331),(.016,.331)],10)
    lathe('ffe097',x,y,0,[(-.047,.36),(.047,.36)])
    lathe('cb3820',x,y-.44,0,[(-.27,.076),(-.056,.028),(0,.055)],7)
    if i<4:
        u=x+.86
        h=height(u)
        for offset,colour in [(0,'20726b' if i%2 else 'a13322'),(.1,'f4c763')]:
            w=.28-offset
            pts=[(u-w,h,.01+offset*.1),(u+w,h,.01+offset*.1),(u,h-.6+offset*2,.13+offset*.1)]
            face(colour,*pts)
            face(colour,*[(a,b,c-.02-offset*.2) for a,b,c in pts[::-1]])
save('festival-lights')
