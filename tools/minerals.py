"""Fractured mineral beds, exposed faces and a timber washing channel."""
from math import pi, cos, sin
from random import Random
from geometry import face, box, lathe, save, lamp, lower, dark, wood, gold
from terrain import blades
from forest import leaflet, tint, limb

# Host rock, bedding and profile of the rich seam. The silhouette is a second
# cue for players who cannot distinguish the mineral colours.
BEDS={
    'copper':('685146','9c7457','nugget'),
    'limestone':('948873','b9ab8f','slab'),
    'iron_sand':('704b3c','a36448','layer'),
    'silver':('495462','747e92','blade'),
    'coal':('71665d','937b69','block'),
    'gold':('705345','976756','nugget'),
    'blue_ore':('374759','597685','blade'),
    'star_stone':('614053','916273','star'),
    'temple_crystal':('345657','598279','spire'),
}


def block(rng,x,y,z,w,d,h,palette,lean=0,cap=.67,sides=7):
    # Each vertical facet follows the same crack through the layers.
    outline=[rng.uniform(.81,1.12) for _ in range(sides)]
    offset=rng.random()*.67
    ring=None
    for t,r in [(0,1),(.63,.93),(1,cap)]:
        next_ring=[]
        for i,v in enumerate(outline):
            a=offset+2*pi*i/sides
            next_ring.append((x+w*v*r*cos(a)+t*lean,y+h*t*(1+.087*sin(2*a)),z+d*v*r*sin(a)))
        if ring:
            for j in range(sides):
                c=palette[rng.randrange(len(palette))]
                face(c,ring[j-1],next_ring[j-1],next_ring[j],ring[j])
        ring=next_ring
    for j in range(sides):
        face(palette[-1],ring[j],ring[j-1],(x+lean,y+h*1.03,z))


def deposit(key,light,shade):
    rock,band,form=BEDS[key]
    name='ore-rock' if key=='copper' else 'seam-'+key
    empty='spent-ore' if key=='copper' else name+'-spent'
    for live in (False,True):
        base=Random(key)
        ore=Random('ore-'+key)
        for j in range(19):
            a=2.4*j
            r=base.uniform(.86,1.13)
            block(base,r*cos(a),.018,r*sin(a),.14,.12,base.uniform(.09,.24),[band,rock],sides=5)
        for i in range(7):
            a=i*2.4
            r=.64 if i else 0
            x,z=r*cos(a),r*sin(a)
            h=base.uniform(.42,.64) if i else .73
            block(base,x,-.12,z,.57,.51,h+.12,[rock,band,rock],.045,.78)
            # Concave dark sockets remain visible between the broken ledges.
            lathe('443837',x,h,z,[(-.08,.33),(.04,.28),(.012,.17)],7)
            if not live:
                continue
            high=1 if not i else ore.uniform(.47,.83)
            if form in ('blade','spire','star'):
                for j in (-1,0,1):
                    height=(1.23 if form=='spire' else .99)*high
                    if j: height*=.69
                    w=.14 if form=='blade' else .19
                    block(ore,x+j*.14,h-.08,z+.1*j,w,.16,height,[shade,light,light],
                          j*(.31 if form=='star' else .17),.08,5)
            elif form in ('slab','layer'):
                for j in range(3):
                    block(ore,x,h-.08+j*.18*high,z,.47-j*.055,.41-j*.05,.23*high,
                          [shade,light if j%2 else band,light],.075,.91,6)
            else:
                for j in range(3):
                    b=j*2*pi/3
                    block(ore,x+.18*cos(b),h-.07,z+.18*sin(b),.247,.25,
                          (.75-.13*j)*high,[shade,light,light],.05,.8 if form=='block' else .44,
                          4 if form=='block' else 6)
        save(name if live else empty)


def face_wall(key,register):
    rock,band,_=BEDS[key]
    rng=Random('wall-'+key)
    for i in range(8):
        z=(i-3.5)*1.76
        x=.48*cos(i*.83)
        h=rng.uniform(3.4,6.7)
        if key=='star_stone': h*=.74
        if key=='blue_ore': h+=1.1
        if key=='iron_sand' and i>=6: h=max(h,5.18)
        # Broken benches at the toe of the cut, darker cap and sparse grass.
        for level,(t,width,c) in enumerate([(0,1.91,band),(.27,1.68,rock),(.52,1.45,band),(.83,1.27,rock)]):
            block(rng,x,-.09+t*h,z,width,1.51,h*(.23 if level==3 else .37),
                  [c,c,rock if c==band else band],.29,.83)
        # Sloping ribs exposed by the cut and a ragged, vegetated crest.
        cap=tint(rock,.74)
        block(rng,x+.42,h*.78,z,.98,1.2,h*rng.uniform(.31,.54),[cap,rock,band],-.28,.48)
        for k in range(2):
            u=x-1.17+k*.24
            y=(.29+k*.39)*h
            block(rng,u,y-.32,z,.82,1.31,.43,[rock,cap,rock],-.16,.91)
            block(rng,u-.15,y,z,.84,1.29,.13,[band,tint(band,1.38)],.04,.83)
            if (i+k)%3==0:
                for j in range(6):
                    leaflet((u-.46,y+.1,z),pi+rng.uniform(-1.4,1.4),
                            rng.uniform(.46,.88),rng.uniform(.1,.51),.11,'7f984a')
                for j in range(3):
                    start=(u-.4,y+.1,z+.19*(j-1))
                    for n in range(rng.randrange(4,10)):
                        end=(u-1.02+.07*sin(n),y-.18*n,start[2]+.04*cos(n))
                        limb(start,end,.024,.018,'506337',4)
                        leaflet(end,pi+(-1)**n, .27,-.23,.095,'739349')
                        start=end
        for j in range(9):
            u,v=x-rng.uniform(1.15,2.63),z+rng.uniform(-.82,.82)
            block(rng,u,-.06,v,.4,.37,rng.uniform(.16,.62),[band,rock],sides=5)
    name='rock-cut-'+key
    # Keep the base visible when the camera passes behind the cut.
    lower(name,1.53,'(0.,0.,0.,4.5,7.9,15.)',register)


def washing_wheel(register):
    # The axle is along X. The front of the mill faces the road to the west.
    for side in (-1,1):
        x=.57*side
        for j in range(24):
            a=2*pi*j/24
            box('a96939',x,1.51*cos(a),1.51*sin(a),.14,.16,.426,pitch=a)
            if j%3==0:
                box('d6a365',x,.77*cos(a),.77*sin(a),.127,1.55,.122,pitch=a)
                box('523126',x+side*.08,1.51*cos(a),1.51*sin(a),.06,.09,.09,pitch=a)
            if side==1:
                box('834a2e',0,1.49*cos(a),1.49*sin(a),1.18,.38,.066,pitch=a+.26)
        box('552e22',x,0,0,.22,.46,.46,0,.76)
    save('sluice-paddles')
    box('5c4540',0,.09,0,2.44,.28,5.0)
    box('498b91',0,.244,0,2.19,.06,4.74)
    for s in [-1,1]:
        box(dark,.96*s,1.,0,.26,2.32,.33)
        box('b47b44',.96*s,.29,0,.21,.21,4.97)
        box(gold,.96*s,1.87,0,.34,.34,.42)
        for z in (2.2,4.85):
            box(wood,.55*s,1.91,z,.15,3.89,.15)
            for y in (1.25,3.52):
                box('d8ab6d',.55*s,y,z,.19,.15,.19)
        length=4.47 if s<0 else 3.54
        box('935632',s*.52,3.815+.0325*length,.875+length/2,.147,.43,length,pitch=-.065)
        box(wood,1.67,4.27,4.87+s*.46,3.39,.39,.14,roll=.1)
        for z in (2.2,4.85):
            box(dark,.55*s,3.27,z,.2,.095,.2)
            box(wood,.55*s,3.09,z-.42,.12,.14,1.26,pitch=.78)
        box('955e39',0,2.06+s*.37,3.47,.19,.17,3.84,pitch=s*.68)
    box(dark,0,1.93,0,2.33,.2,.2)
    box('b98551',0,3.78,3.1,1.04,.13,4.45,pitch=-.065)
    box('68b4bd',0,3.92,3.1,.91,.09,4.48,pitch=-.065)
    # A short cross-channel taps the hillside above the wheel.
    box(dark,1.76,4.099,4.87,3.64,.14,1.03,roll=.1)
    box('68b4bd',1.76,4.244,4.87,3.64,.09,.86,roll=.1)
    box(wood,-.28,4.11,5.33,.57,.42,.15)
    for i in range(7):
        box('a4ded9' if i%2 else '72c4c4',i*.125-.375,3.56,.71,.13,.56,.14,pitch=.58)
    for s in (-1,1):
        box(wood,0,3.53,3.52+s*1.32,1.49,.21,.18)
    for i in range(13):
        a=i*2.4
        box('b6e2d6',.78*cos(a),.282,1.08*sin(a),.07,.018,.34)
    lamp(-.79,3.02,2.2,.64)
    register('sluice-frame','sight_boxes: [(0.,0.,0.,2.3,3.65,3.3),(0.,0.,3.2,1.3,4.1,4.2)], '
             'idle_parts: [(model: "models/sluice-paddles.glb", pivot: (0.,1.93,0.), spin_axis: Some((-1.,0.,0.)), period: 11.)], ')


def landmarks(sites,register,place,blocked_rect,detail):
    washing_wheel(register)
    for key,_,_,x,z,u,v,*_ in sites:
        if key not in ('iron_sand','blue_ore','star_stone'):
            continue
        assert (u,v)==(1,0)
        face_wall(key,register)
        place('rock-cut-'+key,x+11,z)
        blocked_rect(x+8.82,z-7.5,x+13.1,z+7.5)
        detail.rect(x+9,z-7.5,x+13,z+7.5,BEDS[key][0])
        if key=='iron_sand':
            place('sluice-frame',x+7.43,z)
            blocked_rect(x+6.22,z-2.52,x+8.65,z+2.52)
            blocked_rect(x+6.8,z+2.52,x+8.06,z+5.32)
            detail.rect(x+6.2,z-2.5,x+8.6,z+5.32,'508e9a')
