"""Standing bamboo, a camera cutaway and the harvested clump."""
from math import cos, sin, pi
from random import Random
from forest import limb, tint
from geometry import face, save


def spray(rng,root,angle,size,colour):
    """A branch rises from a node and droops under alternating leaf pairs."""
    x,y,z=root
    u,v=cos(angle),sin(angle)
    def point(t):
        rise=.65*t if t<=.48 else .312-(t-.48)*.14
        return (x+u*size*t,y+size*rise,z+v*size*t)
    limb(root,point(.48),size*.027,size*.019,'829b43',4)
    limb(point(.48),point(1),size*.019,.006,'9bad46',4)
    for k in range(9):
        t=.19+.1*k
        a=angle+(-1)**k*rng.uniform(.42,1.29)*(1.16-.69*t)
        dx,dz=cos(a),sin(a)
        start=point(t)
        length=size*rng.uniform(.56,.91)
        rise=length*rng.uniform(.09,.44)
        sag=length*rng.uniform(.19,.66)
        width=length*.15
        def leaf(q,w,h):
            return (start[0]+q*length*dx-w*dz,start[1]+h,start[2]+q*length*dz+w*dx)
        left=leaf(.42,-width,rise*.65-.034)
        right=leaf(.42,width,rise*.65-.034)
        ridge=leaf(.42,0,rise*.65)
        tip=leaf(1,0,rise-sag)
        c=tint(colour,rng.uniform(.84,1.14))
        for side,shade in [(left,c),(right,tint(c,.81))]:
            for tri in [(start,ridge,side),(ridge,tip,side)]:
                face(shade,*tri)
                face(shade,*tri[::-1])


def stalk(i,stage):
    # Each culm has an independent seed. Foliage never changes the root positions.
    rng=Random(77+i)
    a=i*2.399
    dx,dz=cos(a),sin(a)
    radius=.095 if i%3 else .112
    distance=.14 if i<2 else rng.uniform(.377,.515)
    height=rng.uniform(3.3,4.55) if i>=2 else 4.93-i*.35
    spread=.16 if i<2 else rng.uniform(.32,.68)
    colour=rng.choice(['668c36','749139','547c32','417039','7d9639'])
    def centre(y):
        t=y/height
        d=distance+spread*t*(.55+.45*t)
        return (d*dx,y,d*dz)

    def ring(y,r):
        x,_,z=centre(y)
        return [(x+r*cos(k*pi/4),y,z+r*sin(k*pi/4)) for k in range(8)]

    def connect(lo,hi,c):
        for k in range(8):
            face(tint(c,1-.13*cos(k*pi/4)),lo[k-1],hi[k-1],hi[k],lo[k])

    # Continuous taper with pale raised node rings and a dark sheath below.
    last=ring(-.15,radius*1.25)
    nodes={'cut':1,'low':2,'standing':9}[stage]
    for j in range(1,nodes+1):
        top=height*j/9
        r=radius*(1-.048*j)
        for h,w,c in [(top-.058,1.,colour),(top-.033,1.13,'40582a'),
                      (top,1.,'c0b962')]:
            row=ring(h,r*w)
            connect(last,row,c)
            last=row
    if stage=='cut':
        # An open tube with a light cut edge and recessed, dark interior.
        rim=ring(top+.021,r*.74)
        connect(last,rim,'f5d995')
        inner=ring(top-.098,r*.68)
        connect(rim,inner,'996934')
        face('37261c',*inner[::-1])
        return

    face('88a949',*last[::-1])
    if stage=='low':
        spray(rng,centre(top),a,.47,'89b340')
        return
    for j in [4,6,7,8,9]:
        if j==4 and i%2==0:
            continue
        yaw=a+pi*(j%2)+rng.uniform(-.74,.74)
        size=rng.uniform(.55,.82) if j<9 else .5
        spray(rng,centre(j*height/9),yaw,size,['497e38','649838','8ead3e'][j//3-1])


def build():
    for stage,name in [('standing','bamboo'),('cut','cut-bamboo'),('low','bamboo-low')]:
        for i in range(11):
            stalk(i,stage)
        save(name)


if __name__=='__main__':
    build()
