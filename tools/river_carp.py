"""Teak feeding decks and orbiting river carp at Chiang Rai."""
from math import sin, cos, pi
from geometry import box, dark, face, gold, lamp, lathe, rim, save, wood

cream, red, jade = 'fff1c8', 'b83421', '16776d'


def carp(angle, radius, scale, back, patch):
    # Local +X is tangent to the clockwise swim path around the prefab pivot.
    def point(x, y, z):
        u, v = scale*x, radius + scale*z
        return u*cos(angle)+v*sin(angle), scale*y, v*cos(angle)-u*sin(angle)

    def fin(colour, *coords):
        pts = [point(*p) for p in coords]
        face(colour, *pts)
        face(colour, *reversed(pts))

    rings = [(-.52,.05),(-.35,.11),(-.12,.18),(.13,.2),(.32,.155),(.46,.08),(.49,0)]
    for j, (x, r) in enumerate(rings):
        ring = [point(x, r*cos(i*pi/5), .82*r*sin(i*pi/5)) for i in range(10)]
        if j:
            for i in range(10):
                c = cream if 4 <= i <= 6 else patch if j in (2,5) else back
                face(c, last[i-1], last[i], ring[i], ring[i-1])
        last = ring
    for side in (-1, 1):
        fin(patch, (-.44,0,0),(-.76,.2*side,.04),(-.66,0,0))
        fin(back, (.17,.02,.1*side),(-.04,.05,.32*side),(-.09,0,.1*side))
        for colour, size, z in [(cream,.07,.109),('22172b',.046,.119)]:
            lathe(colour,*point(.31,.075,z*side),[(0,size*scale),(.065*scale,0)],8)
        for k in range(4):
            x = -.17-.18*k
            z = side*(.23+.09*k)
            fin('b2f6e9',(x,.018,z),(x-.15,.018,z+side*.055),(x-.12,.018,z))
    fin(patch,(-.34,.08,0),(-.19,.29,0),(.12,.16,0))


def deck(lookout, active):
    for i in range(8):
        box(wood if i%2 else rim,0,.14,.62-.245*i,2.18,.15,.236)
    for x in [-.96,.96]:
        for z in [-1.,.53]:
            lathe(dark,x,-.35,z,[(0,.12),(.94,.12)],8)
            lathe(gold,x,.48,z,[(0,.14),(.07,.14)],8)
            lathe(jade if lookout else red,x,.59,z,[(0,.08),(.11,.15),(.24,0)],8)
        if lookout:
            box(red,x,1.37,-1,.13,2.42,.13)
            lamp(x,1.92,-1,.86)
        box(dark,x,.48,-.25,.1,.09,1.58)
    if lookout:
        for side in (-1,1):
            box(jade,.61*side,2.61,-1,1.36,.18,.36,roll=.16*side)
            box(gold,.61*side,2.72,-1,1.36,.06,.38,roll=.16*side)
        lamp(0,2.04,-1,.94)
    else:
        box(red,0,.67,-1,1.86,.13,.35)
    y = .22 if lookout else .735
    lathe(gold,0,y,-.91,[(0,.2),(.14,.34),(.18,.34)],12)
    lathe(jade,0,y,-.91,[(.18,.28),(.19,.28)],12)
    if active:
        lathe('ffbc21' if lookout else red,0,y+.19,-.91,[(0,.18),(.2,.28),(.33,.18),(.48,0)],8)
    elif not lookout:
        lathe(cream,0,y+.19,-.91,[(0,.27),(.1,.2),(.14,0)],10)
    save(('carp-arch' if lookout else 'carp-deck') + ('-active' if active else ''))


if __name__ == '__main__':
    for lookout in [False, True]:
        for active in [False, True]:
            deck(lookout, active)
    carp(0,1.04,1.09,'ff6422',cream)
    carp(2.15,.77,.85,cream,'ea331c')
    carp(4.4,1.,.95,'f34112','ffb433')
    save('carp-shoal')
    carp(0,1.,1.85,'ffd42a','f99111')
    save('carp-golden')
