"""Travelling merchants' red lacquer chests with brass lotus fittings."""
from math import cos, pi, sin
from geometry import box, face, lathe, gold, dark, wood, save

red, deep, jade = 'b02d21','6c1820','13726b'

def base():
    for x in [-.79,.79]:
        for z in [-.396,.396]:
            box(dark,x,.16,z,.198,.32,.189)
            box(gold,x,.058,z,.202,.061,.206)
    box(dark,0,.296,0,1.98,.168,1.136)

def chest():
    base()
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
    # Keep the feet and plinth fixed when the sign and domed lid cut away.
    base()
    box(red,0,.49,0,1.876,.26,1.07)
    for y in [.39,.602]:
        box(gold,0,y,0,1.935,.044,1.105)
    box(deep,0,.653,0,1.956,.072,1.137)
    for x in [-.831,.831]:
        box(gold,x,.55,0,.089,.3,1.151)
        for z in [-.43,0,.43]:
            lathe('ffe099',x,.7,z,[(0,.046),(.018,.03)],8)
    for side in [-1,1]:
        box(gold,0,.545,side*.574,.206,.196,.061)
        box(dark,0,.54,side*.608,.052,.091,.02)
    # Inlaid lotus on the exposed lid. Two facets give each petal a central fold.
    lathe(gold,0,.689,0,[(0,.471),(.017,.457)],32)
    lathe(jade,0,.706,0,[(0,.411),(.009,.411)],32)
    for i in range(8):
        angle=i*pi/4
        def point(r,t,h):
            return (r*cos(angle)-t*sin(angle),h,r*sin(angle)+t*cos(angle))
        root, tip = point(.04,0,.736), point(.386,0,.723)
        face('ffdb7f',root,point(.216,.082,.721),tip)
        face(gold,root,tip,point(.216,-.082,.721))
    lathe('ffe099',0,.736,0,[(0,.094),(.023,.069)],12)
    save('lotus-chest-low')

def build(towns,prefabs,objects,dot,tup):
    chest()
    prefabs.append('(id: "lotus-chest", model: Some("models/lotus-chest.glb"), pick_size: Some((2.12,1.43,1.26)), extra_pick_boxes: [(0.,1.43,-0.34,1.39,0.94,0.17)], sight_boxes: [(0.,0.72,0.,2.,0.71,1.14),(0.,1.43,-0.34,1.39,0.94,0.17)], cutaway_model: Some("models/lotus-chest-low.glb"), cutaway_pick_box: Some((0.,0.,0.,1.98,0.76,1.16)), parts: []),')
    for key,(name,cx,cz,ex,ez) in towns.items():
        dx,dz={'bangkok':(-3.55,1.65),'hatyai':(-3.4,-2.4),'ayutthaya':(3.6,-.35),'luang-prabang':(-3.9,0)}.get(key,(3.7,0))
        x,z=cx*128+ex+dx,cz*128+ez+dz
        yaw=.93 if dx<0 else -.93
        objects.append(f'(id: "chest_{key}", name: "Lotus Chest", prefab: "lotus-chest", position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: 1.02, interaction: Some("store_goods"), examine: Some("Your private store. Retrieve supplies at a Lotus Chest in any city.")),')
        dot(x,z,1.06,'19e6cf')

if __name__ == '__main__':
    chest()
