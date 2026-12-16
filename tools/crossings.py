"""Carved river crossings. Local +Z runs along the deck, +X across it."""
from math import cos, sin, pi, hypot
from random import Random
from geometry import box, face, lathe, save, dark, gold, verts

# Lacquer, shadow, enamel, teak boards
FINISH = {
    8: ('14897a', '10483f', 'cb3c24', ('ab6941','b37a49','be8556','a56636')),
    12: ('b93f25', '712825', '12887a', ('995337','ab6041','be7650','a7683f')),
    16: ('296ca0', '1b3957', 'd84b29', ('a17250','99643e','b38351','ab734a')),
}
light = 'ffd677'
HALF_LANE = 2.51


def carving(x, sign, sections, colours):
    """Sweep an elliptical cross section through a profile of (z, y, rx, ry)."""
    last = None
    for j, (z, y, rx, ry) in enumerate(sections):
        a, b = sections[max(0,j-1)], sections[min(len(sections)-1,j+1)]
        dz, dy = b[0]-a[0], b[1]-a[1]
        length = hypot(dz,dy)
        ring = []
        for i in range(8):
            u, v = rx*cos(i*pi/4), ry*sin(i*pi/4)/length
            ring.append((x+sign*u, y+dz*v, sign*(z-dy*v)))
        if last:
            for i in range(8):
                face(colours[i],last[i-1],last[i],ring[i],ring[i-1])
        else:
            face(colours[0], *reversed(ring))
        last = ring
    face(colours[0],*last)


def naga(x, sign, end, body, shade, gem):
    # The gilt throat bracket joins the raised neck to the post cap.
    carving(x,sign,[
        (end,.92,.16,.14),(end,1.04,.19,.15),
        (end-.075,1.17,.17,.12),(end-.235,1.31,.135,.11)],
        [gold,light,gold,light,gold,light,gold,light])
    # Flared throat, brow and upturned snout. Gold runs under the jaw.
    carving(x,sign,[
        (end-1,.86,.14,.14),(end-.62,.92,.16,.15),
        (end-.36,1.13,.18,.18),(end-.31,1.45,.21,.22),
        (end-.19,1.65,.26,.25),(end+.075,1.65,.235,.21),
        (end+.32,1.56,.17,.12),(end+.45,1.64,.13,.105),
        (end+.5,1.73,.067,.035)],
        [gold,body,body,body,body,gold,light,light])
    carving(x,sign,[
        (end-.12,1.79,.18,.19),(end-.32,1.94,.13,.155),
        (end-.59,2.07,.07,.095),(end-.68,2.27,.008,.006)],
        [gold,light,gold,light,gold,gold,gem,gold])
    for side in (-1,1):
        for dx,r,c in [(.232,.118,light),(.26,.081,'291525'),(.293,.032,'fff6ce')]:
            lathe(c,x+side*dx,1.72,sign*(end-.042),[(-r,0),(0,r*.56),(r,0)],6)
        # Stepped scales following the curve behind each cheek.
        for j in range(3):
            box(light,x+side*.121,1.19+.16*j,sign*(end-.55+.025*j),
                .076,.116,.246,pitch=-sign*.62)
        # Inlaid cheek medallion
        box(gold,x+side*.206,1.45,sign*(end-.32),.045,.20,.20,pitch=pi/4)
        box(gem,x+side*.235,1.45,sign*(end-.32),.02,.12,.12,pitch=pi/4)


def bridge(width):
    body, shade, gem, boards = FINISH[width]
    rng = Random(width)
    end = width/2
    # Broad worn boards share a flat walking surface with the two banks.
    box(dark,0,-.07,0,5.95,.14,width+2)
    for j in range(3*(width+2)):
        z = -end-1+(j+.5)/3
        box(rng.choice(boards),0,.04,z,6+rng.uniform(-.045,.045),.086,.322)
        if j%2:
            for side in (-1,1):
                box(dark,side*2.33,.087,z,.064,.01,.064)
    for side in (-1,1):
        start = len(verts)
        x = side*2.87
        box(shade,x,.156,0,.36,.16,width+1.3)
        box(gold,x,.238,0,.37,.035,width+1.31)
        for j in range(width//2+1):
            z = 2*j-end
            lathe(dark,x,-.49,z,[(0,.152),(.8,.152),(.87,.106),(1.2,.106),(1.31,.16)],8)
            lathe(gold,x,.32,z,[(0,.158),(.06,.158),(.11,.108)],8)
            if abs(z)==end:
                lathe(shade,x,.26,z,[(0,.26),(.48,.18),(.6,.26),(.68,.18)],8)
                lathe(gold,x,.82,z,[(0,.26),(.1,.26),(.19,.14)],8)
                naga(x,1 if z>0 else -1,end,body,shade,gem)
        # Continuous back with raised gold bands and diamond enamel inlays.
        length = end-1
        carving(x,1,[(-length,.86,.14,.14),(length,.86,.14,.14)],
                [shade,body,body,body,body,shade,gold,gold])
        for j in range(-width+3,width-2):
            z = j*.5
            if j%2:
                for s in (-1,1):
                    box(gold,x+s*.138,.86,z,.024,.123,.123,pitch=pi/4)
            else:
                # A single open band sits over the rail. The hidden ends
                # need no caps, and the upper facets catch the light.
                band = [(0,.16),(.11,.11),(.16,0),(.11,-.11),(0,-.16),
                        (-.11,-.11),(-.16,0),(-.11,.11)]
                for i,(u,v) in enumerate(band):
                    a,b = band[i-1]
                    face(light if v+b>0 else gold,
                         (x+u,.86+v,z-.05),(x+a,.86+b,z-.05),
                         (x+a,.86+b,z+.05),(x+u,.86+v,z+.05))
        for j in range(width//2):
            z = 2*j-end+1
            box(body,x,.493,z,.12,.34,.34,pitch=pi/4)
            box(gold,x,.493,z,.15,.205,.205,pitch=pi/4)
            box(gem,x,.493,z,.17,.113,.113,pitch=pi/4)
        # Keep every rail triangle outside the path, even at the widest carving.
        assert all(side*v[0] > HALF_LANE for v in verts[start:]), width


if __name__ == '__main__':
    for width in FINISH:
        bridge(width)
        save(f'crossing-{width}')
