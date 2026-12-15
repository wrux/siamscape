"""The twin owl guardians on Sukhothai's southern pond banks."""
from math import pi, sin, cos
from geometry import box, lathe, save, gold, dark, verts

def oval(color,x,y,z,w,h,d,tilt=0):
    start=len(verts)
    lathe(color,0,0,0,[(sin(i*pi/8),cos(i*pi/8)) for i in range(-4,5)],12)
    for i in range(start,len(verts)):
        u,v,t,a,b,c,*rest=verts[i]
        def rotate(m,n):
            return (m*cos(tilt)-n*sin(tilt),m*sin(tilt)+n*cos(tilt))
        dx,dy=rotate(u*w,v*h)
        nx,ny=rotate(a/w,b/h)
        nz=c/d
        length=(nx*nx+ny*ny+nz*nz)**.5
        verts[i]=(x+dx,y+dy,z+t*d,nx/length,ny/length,nz/length,*rest)

def guardian(key,base,light,accent):
    # The low plinth remains after the owl retreats.
    for awake in [False,True]:
        lathe('733328',0,0,0,[(0,.98),(.16,.99),(.28,.8),(.55,.73),(.76,.92)],12)
        for y,r in [(.15,.99),(.28,.85),(.57,.81),(.74,.96)]:
            lathe(gold,0,y,0,[(0,r),(.055,r)],12)
        for i in range(12):
            a=i*pi/6
            oval(light,.784*cos(a),.45,.784*sin(a),.083,.134,.083)
        lathe(base,0,.8,0,[(0,.89),(.063,.86)],12)
        for i in range(16):
            a=i*pi/8
            oval('fd8ca5' if i%2 else 'ffdbbb',.75*cos(a),.96,.75*sin(a),.123,.2,.123)
        if not awake:
            save(key+'-roost')
            continue
        oval(base,0,1.59,0,.61,.76,.52)
        oval(light,0,1.57,.23,.46,.58,.34)
        for s in [-1,1]:
            oval(gold,s*.23,1.03,.41,.18,.105,.17)
            for j in range(3):
                oval(accent if j==1 else base,s*(.54+.084*j),1.61+.1*j,0,.21,.55,.36,s*.42)
            oval(base,s*.46,2.74,0,.164,.399,.17,-s*.51)
        oval(base,0,2.41,0,.765,.596,.574)
        for s in [-1,1]:
            for z,col,r in [(.39,light,.344),(.5,gold,.263),(.56,dark,.211),(.61,accent,.155),(.66,'211327',.104),(.719,'fff8bd',.042)]:
                oval(col,s*.308,2.42+(.047 if r<.05 else 0),z,r,r,r*.57)
            for i in range(3):
                box(gold,s*(.15+i*.09),1.35+i*.143,.566,.23,.049,.054,s*.39)
            oval(gold,s*.334,2.713,.48,.105,.411,.118,-s*1.16)
        lathe('ffb034',0,2.037,.619,[(0,.008),(.283,.114),(.338,.069)],6)
        lathe(gold,0,2.922,0,[(0,.26),(.096,.267),(.2,.12),(.4,.01)])
        save(key)

def build(prefabs,objects,place,dot,tup):
    for s,key,name,base,light,accent in [
            (-1,'dusk','Dusk','24215b','c4c6ff','5adbf7'),
            (1,'dawn','Dawn','a13633','ffe8ab','ff8b34')]:
        guardian(key,base,light,accent)
        prefabs.append(f'(id: "{key}", model: Some("models/{key}.glb"), depleted_model: Some("models/{key}-roost.glb"), pick_size: Some((1.85,3.2,1.65)), parts: []),')
        x=-128+5.56*s
        objects.append(f'(id: "{key}_owl", name: "{name} Owl", prefab: "{key}", position: {tup(x,0,-241)}, yaw: {-s*0.62}, collision_radius: 1.02, interaction: Some("wake_{key}"), examine: Some("A pair of {name.lower()} eyes shines over the lotus pond.")),')
        dot(x,-241,1.22,'ffdc57')
        for z in [-243.2,-238.8]:
            place('flower-pot',x,z,.35)
        for z in [-235,-231]:
            place('court_lamp',x,z,.42,-s*pi/2)
        for z in [-230,-245]:
            place('tree',-128+s*11.75,z,.87)
            dot(-128+s*11.75,z,2.65,'487641')
    objects.append('(id: "lin_warden", name: "Lin", prefab: "outfit-lotus", position: (-130.14,0.,-245.), yaw: 1.22, collision_radius: 0., interaction: Some("talk_lin"), examine: Some("A keeper of the owl shrines watches the water.")),')
    dot(-130.14,-245,1.1,'ffdc57')
