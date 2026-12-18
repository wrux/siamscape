"""Polygonal water and axial crossings for towns with integer bank vertices."""
from math import ceil, hypot, sin
from crossings import HALF_LANE
from geometry import painted_face
from terrain import slab


def scan(edges,z):
    """Return left and right intersections at the middle of an open strip."""
    cuts = []
    for (x,t),(u,b) in edges:
        if min(t,b) < z < max(t,b):
            slope = (u-x)/(b-t)
            cuts.append((x+(z-t)*slope,slope))
    cuts.sort()
    assert len(cuts)%2 == 0
    return zip(cuts[::2],cuts[1::2])


def channels(edges, X, Z, blocked_rect, rng, footbridges=(), north_road=True):
    start = min(a[1] for a,b in edges)
    end = max(a[1] for a,b in edges)
    # Quarter-tile strips keep the tips of the tributaries close to the mesh.
    breaks = sorted({i*.25 for i in range(start*4,end*4+1)} | {-HALF_LANE,HALF_LANE})
    for t,b in zip(breaks,breaks[1:]):
        z = (t+b)/2
        for (l,_),(r,_) in scan(edges,z):
            if abs(z)<HALF_LANE:
                continue
            gaps = [(-HALF_LANE, HALF_LANE)] if north_road else []
            gaps.extend((x-w,x+w) for x,w,t0,t1 in footbridges if t0<z<t1)
            for left,right in sorted(gaps):
                if right<=l or left>=r: continue
                if left>l: blocked_rect(X+l,t+Z,X+left,b+Z)
                l=max(l,right)
            if r>l: blocked_rect(X+l,t+Z,X+r,b+Z)

    # Resample each reach across its width. The same vertex colour at a
    # junction on either side of the island avoids painting banks across it.
    distances = {}
    def tint(x,z):
        key = (round(x,3),round(z,3))
        if key not in distances:
            nearest = 100.
            for (a,b),(u,v) in edges:
                dx,dz = u-a,v-b
                t = max(0,min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
                nearest = min(nearest,hypot(x-a-t*dx,z-b-t*dz))
            distances[key] = nearest
        depth = distances[key]
        k = min(1,depth/3.1)**.52
        shimmer = round(4*sin(2*x+z)+3*sin(z*1.9-x*.27))
        return tuple(round(a+(b-a)*k)+shimmer for a,b in zip((187,171,117),(48,124,126)))

    for t in range(start,end):
        for (l,dl),(r,dr) in scan(edges,t+.5):
            n = ceil(r-l)+1
            def pt(i, offset):
                a,b = l+dl*offset,r+dr*offset
                x,z = a+(b-a)*i/n,t+.5+offset
                return (x,.009+.002*sin(2*x+z),z)
            for i in range(n):
                painted_face(tint,pt(i,-.5),pt(i,.5),pt(i+1,.5),pt(i+1,-.5))
            for _ in range(n//3):
                a = rng.uniform(l+.25,r-.25)
                slab(rng.choice(['79b1a1','589b91','84b7aa']),a,t+.48,.31,.065,.015)
