"""An offshore rock window seen from the Shell Bay sandbar."""
from math import cos, sin, pi
from random import Random
from geometry import face, foliage
from forest import tint
from bagan import loft


def build(register):
    rng = Random(341)
    # Sweep an irregular oval up the northern pier, round the vault and
    # back down. Rotating the cross-section keeps the soffit continuous.
    # z, elevation, tangent angle from vertical, depth, half thickness
    profile = [
        (-5.4,-.3,0,3.1,2.35), (-5.4,.44,0,2.74,2.17),
        (-5.35,1.12,0,2.35,1.93), (-5.38,1.58,0,2.93,2.31),
        (-5.6,3.75,.08,3.04,2.37), (-5.25,5.8,.35,2.98,2.51),
        (-4.23,7.42,.79,2.71,2.37), (-2.44,8.32,1.31,2.33,1.84),
        (-.62,8.11,1.55,2.06,1.42), (.81,7.87,1.77,1.93,1.38),
        (2.44,7.54,1.91,2.13,1.72), (3.86,6.51,2.33,2.12,1.82),
        (4.82,4.92,2.83,2.36,1.98), (5.13,3.07,pi,2.24,1.78),
        (5.24,1.48,pi,2.34,1.92), (5.26,.92,pi,1.94,1.53),
        (5.16,.44,pi,2.1,1.66), (5.21,-.3,pi,2.43,1.94)]
    flutes = [rng.uniform(.84,1.11) for _ in range(18)]
    prev = None
    for z,y,angle,depth,r in profile:
        ring = []
        for i,scale in enumerate(flutes):
            a = i*2*pi/len(flutes)
            k = scale*rng.uniform(.94,1.06)
            offset = r*k*sin(a)
            ring.append((depth*k*cos(a)+.28*sin(z), y-offset*sin(angle),
                         z+offset*cos(angle)))
        if prev:
            for i in range(len(ring)):
                h = (ring[i][1]+prev[i][1])/2
                shade = ('34494b' if h<.5 else '605752' if h<1.2 else
                         'd4bd92' if h<1.6 else
                         ['92857a','746d69','807970','a19481','aea190'][i%5])
                face(tint(shade,rng.uniform(.88,1.09)),
                     prev[i-1],ring[i-1],ring[i],prev[i])
        prev = ring

    for sign in (-1,1):
        z = sign*5.3
        # Broken aprons of foam and talus below the wave-cut notches.
        for i in range(34):
            a = 2*pi*i/34
            b = a+rng.uniform(.08,.2)
            radius = rng.uniform(3.32,3.83)
            def point(t,w):
                return (w*cos(t),.045,z+.86*w*sin(t))
            face('d2f5e4',point(a,radius),point(b,radius),
                 point(b,radius+.13),point(a,radius+.24))
            if i%2:
                x = 2.62*cos(a)
                u = z+2.38*sin(a)
                w = rng.uniform(.38,1.06)
                loft(rng.choice(['666562','525a57','88837b']),
                     [(x,-.12,u,w,w),(x,.42*w,u,.92*w,.76*w),
                      (x+.17,.94*w,u,.04,.04)],6)
    for z,y,r in [(-5.5,8.55,2.1),(-4.25,9.42,1.94),(-2.2,9.6,1.1),
                  (.15,9.05,.83),(2.7,8.71,1.12),(4.52,7.41,1.17)]:
        for i in range(5):
            a = i*2.4
            foliage(rng,r*.69*cos(a),y+r*rng.uniform(-.22,.21),z+.53*r*sin(a),
                    r*rng.uniform(.65,.98),rng.choice(['38654a','527c39','709541','427336']),6)
    # Fractured buttresses, with roots trailing from the sunlit ledges.
    for side in [-1,1]:
        for z,x,y,w,h in [(-6.1,1.98,2.,1.19,6.7), (-5.1,2.41,3.,.89,4.4),
                          (-4.1,1.88,5.,1.05,5.8), (-3.1,1.42,6.7,.81,3.5),
                          (-1.67,1.47,7.7,.73,1.34), (.64,1.54,7.15,.63,1.22),
                          (3.58,1.54,5.22,.84,3.91), (5.32,1.63,2.14,1.,3.5),
                          (6.26,1.31,1.27,.74,3.08)]:
            x *= side
            h *= rng.uniform(.87,1.1)
            cap = y+h
            loft(rng.choice(['978674','6e645e','80756d','aa9982']),
                 [(.54*x,y,z,.3*w,.29*w),(x,y+.19*h,z,w,.81*w),
                  (x+.16,cap-.38,z-.18,w*.9,w*.72),
                  (x,cap,z+.14,.15*w,.25*w)],5)
            if w < .75:
                continue
            foliage(rng,x,cap-.16,z,w*.97,rng.choice(['557831','3b693a','74983e']),6)
            for j in range(3):
                start = x+side*w*.76
                t = z+(j-1)*.33
                length = rng.uniform(.67,2.39)
                # Connected, tapering strips read as vines even at low resolution.
                strand = [(start,cap-.31-length,t,.018,.018)]
                for k in reversed(range(5)):
                    width = .26-.032*k
                    strand.append((start+.08*sin(j+k),cap-.28-length*k/5,
                                   t+.12*cos(k),width,width*.84))
                strand.append((x+.45*w*side,cap-.08,t,.14,.15))
                loft('467436' if j%2 else '63883e',strand,4)

    # Entirely offshore. No camera cutaway or collision across the opening.
    register('sea-arch')


if __name__ == '__main__':
    from geometry import save
    build(save)
