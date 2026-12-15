"""Build the teak homes and coconut palms with python3 tools/ward.py."""
from math import sin,cos,pi
from geometry import box,face,lathe,save_with_cutaway,dark,wood,rim,gold

def house(name,roof,paint):
    for x in [-3,0,3]:
        for z in [-2.5,1.5,3]:
            box(dark,x,2.23,z,.23,4.8,.23)
            box('b8a582',x,.19,z,.36,.5,.36)
    for i in range(21):
        x=(i-10)*.3
        box([wood,rim][i%2],x,1.03,.25,.295,.17,5.88)
        for z in [-2.5,1.5]:
            box([paint,'9a6740',paint,'ac7444'][i%4],x,2.75,z,.294,3.31,.14)
    for s in [-1,1]:
        for i in range(14):
            box([paint,rim,wood][i%3],s*3,2.75,-2.45+i*.3,.16,3.3,.296)
        for y in [1.05,4.35]:
            box(dark,3*s,y,.23,.22,.19,5.99)
            box(dark,0,y,2.75*s+.28,6.42,.24,.22)
        box(dark,s*1.95,2.82,1.61,1.43,1.73,.15)
        box('281f21',s*1.95,2.82,1.71,1.15,1.47,.09)
        for dx in [-.3,0,.3]:
            box(rim,s*1.95+dx,2.82,1.77,.05,1.5,.05)
        box(rim,s*1.95,1.96,1.76,1.61,.105,.3)
        for dx in (-.79,.79):
            for row in range(9):
                box('446457' if name=='teak' else '81442f',s*1.95+dx,2.18+.16*row,1.76,.41,.148,.092,pitch=-.23)
        for j in range(13):
            box('562d23',s*1.83,5.82,-3.07+.436*j,5.35,.075,.053,-s*pi/4)
        box(dark,s*2.05,2.04,3,2.25,.13,.16)
        for i in range(8):
            box(wood,s*(.99+i*.273),1.58,3,.08,1.,.08)
        box(dark,s*.97,1.64,3,.14,1.25,.14)
        box(dark,s*.96,.73,3.89,.12,.13,2.21,pitch=.54)
        for z in [-2.63,1.61]:
            if s==1: face(wood,(-3,4.37,z),(3,4.37,z),(0,7.39,z))
            if s==1: face(wood,(3,4.37,z),(-3,4.37,z),(0,7.39,z))
            box(gold,s*1.44,5.67,z+.02,.12,4.05,.15,s*.79)
        for i in range(9):
            x=.21+i*.42
            box(roof[i%3],s*x,7.55-x,-.45,.65,.13,5.59,-s*pi/4)
        for z in [-3.28,2.38]:
            box(dark,1.87*s,5.76,z,5.54,.21,.22,-s*pi/4)
            box(gold,1.87*s,5.81,z,5.54,.074,.245,-s*pi/4)
            box(dark,s*3.84,4.02,z,.19,.68,.2,-s*.39)
    box(dark,0,7.63,-.45,.24,.25,6.18)
    box(dark,0,2.37,1.61,1.66,2.64,.19)
    for i in range(6):
        box(wood,0,.115+.17*i,4.75-.29*i,1.9,.145,.33)
    for i in range(13):
        box(roof[i%3],(i-6)*.54,4.43,2.59,.533,.13,2.18,pitch=.36)
    save_with_cutaway(name, 1.35)

def palm(name,h):
    for k in range(15):
        y=h*k/15
        lathe(['795435','947048','815b39'][k%3],.045*y,y,0,[(0,.245-.006*k),(h/15+.02,.224-.006*k)],8)
    for i in range(15):
        a=i*2.4
        length=h*(.38+.04*(i%5))
        def point(t,s):
            along=t*length
            across=s*sin(t*pi)*.44
            y=h+length*t*(1.18-.14*(i%5)-t)-abs(across)*.57
            return (.045*h+along*cos(a)-across*sin(a),y,along*sin(a)+across*cos(a))
        for side,color in [(-1,'47682c'),(1,'739439')]:
            # Ragged, arching leaflets on a continuous midrib.
            for k in range(13):
                t,u=k/13,(k+1)/13
                def tip(q):
                    x,y,z=point(q,side)
                    sweep=length*.11*sin(q*pi)
                    return (x+sweep*cos(a),y-sweep*.72,z+sweep*sin(a))
                patch=[point(t,0),point(u,0),tip(u-.011),tip(t)]
                face(color,*patch)
                face(color,*reversed(patch))
    for i in range(6):
        lathe('928139',.045*h+.29*cos(i),h-.31,.29*sin(i),[(-.21,.09),(0,.18),(.18,.1)],7)
    save_with_cutaway(name, 1.55)

house('teak',['9d3f28','b65130','a94629'],'885434')
house('river',['66462e','774d2f','855833'],'b7804b')
palm('coconut',7.7)
palm('young-palm',5.3)
