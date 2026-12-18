"""Pak Pra inspired lift nets and a crab kitchen beside the Shell Bay footpath."""
from math import sin, cos, hypot, pi
from bagan import oval
from geometry import box, dark, face, gold, lamp, lathe, lower, save, wood

BAMBOO='cb914b'
CORD='735139'
RED='df4f2c'


def spar(c,a,b,r):
    # Sweep a square section along each strand or bamboo spar.
    x,y,z=(j-i for i,j in zip(a,b))
    length=hypot(x,y,z)
    h=hypot(x,z)
    u=(z/h,0,-x/h) if h else (1,0,0)
    v=(y*u[2]/length,(z*u[0]-x*u[2])/length,-y*u[0]/length)
    def ring(p):
        return [tuple(t+r*s*k for t,k in zip(p,d)) for d,s in [(u,1),(v,1),(u,-1),(v,-1)]]
    lo,hi=ring(a),ring(b)
    for i in range(4):
        face(c,lo[i-1],lo[i],hi[i],hi[i-1])


def lift_net(register):
    # The lever, flexible ribs and net share the fulcrum as their origin.
    hub=(5,2.9,0)
    spar(BAMBOO,(-2.22,-.95,0),hub,.142)
    for i in range(9):
        t=i*.55
        spar(CORD,(t,t*.58,0),(t+.11,(t+.11)*.58,0),.167)
    oval(RED,-2.15,-.92,0,.34,.29,.28)
    for sx in (-1,1):
        for sz in (-1,1):
            prev=hub
            for i in range(1,12):
                t=i/11
                p=(5+sx*3.3*t,2.9-3.45*t**2,sz*3.3*t)
                spar(BAMBOO if i%4 else CORD,prev,p,.091-.048*t)
                prev=p
            spar(CORD,prev,(prev[0],-1.14,prev[2]),.027)
    # The mesh hangs lowest in the centre, with scalloped edges between ties.
    def knot(u,v):
        return (5+3.3*u,-2.13+.495*(u*u+v*v),3.3*v)
    for i in range(-9,10):
        for j in range(-9,9):
            for swap in (True,False):
                def point(k):
                    return knot(i/9,k/9) if swap else knot(k/9,i/9)
                rim=abs(i)==9
                spar('874c2d' if rim else '42746e',point(j),point(j+1),.037 if rim else .014)
    save('bay-dipping-net')
    for s in (-1,1):
        for x in (-1.6,0):
            lathe(wood,x,0,s*.73,[(-.1,.12),(.83,.1),(.84,0)],8)
        spar(wood,(0,.46,s*.73),(0,2.31,s*.21),.13)
        spar(BAMBOO,(-1.65,.5,s*.73),(0,1.72,s*.33),.072)
    spar(dark,(0,2.2,-.47),(0,2.2,.47),.14)
    for j in range(10):
        box(wood if j%2 else 'a77545',-1.88+.22*j,.46,0,.207,.16,1.85)
    register('bay-fishing-frame','idle_parts: [(model: "models/bay-dipping-net.glb", '
             'pivot: (0.,2.2,0.), radians: (0.,0.,0.123), period: 13.7)], ')


def kitchen(register):
    # Split palm shingles over a turquoise gable. Front faces local +Z.
    for s in (-1,1):
        for t in (-1,1):
            box(wood,s*2.22,1.64,t*1.1,.18,3.35,.18)
            spar(BAMBOO,(s*2.22,2.1,t*1.1),(s*1.46,3.02,t*1.1),.084)
        for j in range(6):
            y=3.1+j*.265
            box('207d79' if j%2 else '236663',0,y,s*1.11,4.65-.73*j,.27,.13)
        for j in range(8):
            for k in range(10):
                c=('b97837','e0ae5d','d79544','d9a553')[(j+3*k+k//3)%4]
                box(c,s*(.15+j*.36),4.73-j*.219,(k-4.5)*.4,.59,.126,.395,-s*.58)
            box(dark,s*(.15+j*.36),4.75-j*.219,2.01,.58,.21,.14,-s*.58)
        lamp(2.13*s,2.51,1.31,.86)
        spar(dark,(2.13*s,2.85,1.31),(2.13*s,3.3,1.31),.044)
        for j in range(3):
            lathe('bb793d',1.7*s,.1+j*.24,.73,[(0,.36),(.23,.45),(.27,.46),(.27,.4),(.21,.39)],14)
    box('9c5a28',0,4.94,0,.27,.22,4.4)
    # Carved crab above the counter, with paired claws and splayed legs.
    oval(RED,0,3.63,1.27,.62,.37,.19)
    for s in (-1,1):
        for i in range(3):
            x=s*(.86+i*.14)
            spar('fa9a49',(.42*s,3.55+i*.08,1.29),(x,3.43+i*.11,1.31),.069)
            spar(RED,(x,3.43+i*.11,1.31),(x+s*.12,3.25+i*.11,1.31),.052)
        spar(RED,(.36*s,3.65,1.28),(.78*s,3.91,1.3),.09)
        oval(RED,.84*s,3.95,1.34,.19,.17,.13)
        for d in (-1,1):
            box('ff9940',.84*s+d*.11,4.08,1.32,.1,.19,.11,-d*.44)
        oval('fffadf',s*.23,3.83,1.45,.104,.104,.057)
        oval(dark,s*.23,3.84,1.507,.05,.05,.024)
    for i in range(13):
        box('9e5932' if i%2 else wood,(i-6)*.32,.44,0,.31,.94,1.15)
    box('c48a54',0,.97,0,4.41,.15,1.43)
    for j in range(5):
        x=(j-2)*.75
        lathe('356779',x,1.04,0,[(0,.19),(.19,.34),(.21,.35),(.21,0)],12)
        for k in range(7):
            a=k*2.4
            oval([RED,gold,'5c922e'][k%3],x+.17*cos(a),1.26,.17*sin(a),.13,.087,.095,6)
    lower('bay-crab-kitchen',1.6,'(0.,2.9,0.,5.5,2.1,4.1)',register)


def build(objects,place,register,detail,blocked_rect,tup,groups):
    lift_net(register)
    kitchen(register)
    for x,z in [(-105,324),(-107,359)]:
        place('bay-fishing-frame',x,z)
        detail.rect(x-2,z-1,x+.5,z+1,'875130')
    place('bay-crab-kitchen',-104,346,0,pi)
    blocked_rect(-106.4,344.8,-101.6,347.2)
    detail.rect(-106.6,344.5,-101.4,347.5,'bb7238')
    objects.append('(id: "bay_cook", name: "Nok the Crab Cook", prefab: "outfit-marigold", '
                   'position: (-104.,0.,344.3), yaw: 3.14159, collision_radius: 0.48, '
                   'interaction: Some("trade_gulf_food"), examine: Some("Nok buys cooked seafood under the carved crab.")),')
    objects.append('(id: "bay_hearth", name: "Pepper Crab Hearth", prefab: "rice-hearth", '
                   'position: (-100.,0.,337.), yaw: 0., collision_radius: 1.1, '
                   'interaction: Some("cook_mud_crab")),')
    detail.dot(-100,337,2,'d45629')
    for key,x,z,yaw in [('north',-94,334.65,pi/2),('south',-97,349.35,-pi/2)]:
        objects.append(f'(id: "bay_pot_{key}", name: "Mud Crab Jetty", prefab: "jetty-mud_crab", '
                       f'position: {tup(x,0,z)}, yaw: {yaw}, interaction: Some("catch_mud_crab"), '
                       'alternatives: ["borrow_crab_pot"], examine: Some("Borrow a pot here. Cook your catch beside the village lane.")),')
        detail.dot(x,z,2,'b96b36')
    groups.append('["bay_pot_north", "bay_pot_south"],')
