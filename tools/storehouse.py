"""Travelling merchants' red lacquer chests with brass lotus fittings."""
from math import pi
from geometry import box, lathe, gold, dark, wood, save

def chest():
    red, deep, jade = 'b02d21','6c1820','13726b'
    for x in [-.79,.79]:
        for z in [-.396,.396]:
            box(dark,x,.16,z,.198,.32,.189)
            box(gold,x,.058,z,.202,.061,.206)
    box(dark,0,.296,0,1.98,.168,1.136)
    box(red,0,.732,0,1.876,.742,1.07)
    for y in [.39,1.051,1.16]:
        box(gold,0,y,0,1.935,.044,1.105)
    for x in [-.827,.827]:
        box(gold,x,.717,0,.064,.672,1.094)
        for y in [.46,.706,.974]:
            box('ffe099',x,y,0,.088,.081,1.137,pi/4)
    for i in range(5):
        w=1.137-i*i*.035
        box(deep if i==0 else red,0,1.116+i*.066,0,1.956,.078,w)
        for x in [-.831,0,.831]:
            box(gold,x,1.12+i*.066,0,.089,.082,w+.023)
    for s in [-1,1]:
        for x in [-.54,.54]:
            for i,c in enumerate([gold,jade,gold]):
                size=.253-i*.074
                box(c,x,.72,s*(.55+i*.013),size,size,.027,pi/4)
        for j,(c,width) in enumerate([(gold,.62),(deep,.516),(jade,.434)]):
            box(c,0,.746,s*(.568+.012*j),width,width,.027,pi/4)
        for i in [-1,0,1]:
            box('ffdc77',i*.098,.751,s*.623,.075,.228,.025,-i*.58)
        box(gold,0,.606,s*.623,.226,.04,.026)
        box(gold,0,1.121,s*.588,.206,.194,.063)
        box(dark,0,1.10,s*.627,.043,.095,.02)
        box(dark,s*.98,.746,0,.09,.19,.501)
        box(gold,s*1.034,.746,0,.081,.068,.404)
    # A familiar coin silhouette above the lid, readable from either bank.
    for x in [-.6,.6]:
        lathe(wood,x,1.45,-.34,[(0,.038),(.77,.038)])
        lathe(gold,x,2.18,-.34,[(0,.086),(.19,.009)])
    box(dark,0,1.901,-.34,1.36,.628,.061)
    box(jade,0,1.9,-.34,1.265,.542,.072)
    for y in [1.614,2.19]:
        box(gold,0,y,-.34,1.387,.038,.092)
    for x in [-.389,0,.389]:
        for i in range(6 if x==0 else 3):
            box('f9bf44',x,1.725+i*.068,-.34,.275,.054,.107)
    save('lotus-chest')

def build(towns,prefabs,objects,dot,tup):
    chest()
    prefabs.append('(id: "lotus-chest", model: Some("models/lotus-chest.glb"), pick_size: Some((2.02,2.27,1.14)), parts: []),')
    for key,(name,cx,cz,ex,ez) in towns.items():
        dx,dz={'bangkok':(-3.55,1.65),'hatyai':(-3.4,-2.4),'ayutthaya':(3.6,-.35),'luang-prabang':(-3.9,0)}.get(key,(3.7,0))
        x,z=cx*128+ex+dx,cz*128+ez+dz
        yaw=.93 if dx<0 else -.93
        objects.append(f'(id: "chest_{key}", name: "Lotus Chest", prefab: "lotus-chest", position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: 1.02, interaction: Some("store_goods"), examine: Some("Your private store. Retrieve supplies at a Lotus Chest in any city.")),')
        dot(x,z,1.06,'19e6cf')
