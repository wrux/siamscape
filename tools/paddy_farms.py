"""Harvestable rice and the buffalo herds of the lowlands."""
import re
from bagan import loft, oval
from geometry import box, face, save, verts


def buffalo(prefabs, sick):
    name = 'boon' if sick else 'kwai'
    hide, shade = ('574c4a','40373a') if sick else ('535860','393942')
    sash = 'c93828' if sick else '189989'

    def joint(part, pivot):
        for i,p in enumerate(verts):
            verts[i] = tuple(v-t for v,t in zip(p[:3],pivot))+p[3:]
        save(name+'-'+part)

    oval(hide,0,1.13,-.12,0.67,0.64,1.25,14)
    oval(hide,0,1.36,0.53,0.57,0.52,0.63)
    oval(shade,0,1.22,0.94,0.44,0.46,0.54)
    oval(sash,0,1.23,0.98,0.47,0.49,0.16)
    oval('edaf40',0,0.73,1,0.12,0.15,0.12)
    for s in (-1,1):
        for z in (-.82,0.64):
            x=s*.38
            knee=z+(-.15 if z<0 else .05)
            oval(hide,x,1,z,0.246,0.51,0.38)
            loft(shade,[(x,0.29,z,0.1,0.11),(x,0.52,knee,0.14,0.14),(x,0.98,z,0.21,0.23)])
            loft('b4a99a',[(x,0.1,z,0.105,0.1),(x,0.32,z,0.11,0.13),(x,0.38,z,0.106,0.11)])
            for side in (-1,1):
                oval('282329',x+side*.065,0.092,z+.04,0.071,0.1,0.16,7)
    save(name)
    loft(shade,[(0,0.5,-1.48,0.03,0.03),(0,1,-1.41,0.04,0.04),(0,1.51,-1.14,0.06,0.06)])
    oval('241f28',0,0.49,-1.48,0.086,0.21,0.09)
    joint('tail',(0,1.51,-1.14))

    oval(hide,0,1.19,1.36,0.41,0.47,0.43)
    oval(shade,0,0.94,1.59,0.32,0.36,0.36)
    oval('947473',0,0.8,1.81,0.34,0.19,0.21)
    for s in (-1,1):
        oval('291e25',s*.138,0.85,1.988,0.064,0.046,0.03)
        oval(shade,s*.46,1.24,1.26,0.28,0.12,0.135)
        oval('ae7772',s*.52,1.23,1.327,0.17,0.075,0.086)
        oval('16121a',s*.27,1.21,1.65,0.066,0.036 if sick else .078,0.061)
        oval('fff3cd',s*.278,1.234,1.7,0.018,0.018,0.018,6)
        # Broad swept horns with ivory tips.
        loft('282630',[(s*x,y,z,w,d) for x,y,z,w,d in [
            (0.24,1.31,1.34,0.14,0.16),(0.5,1.44,1.26,0.24,0.16),
            (0.81,1.53,1.12,0.16,0.134),(1,1.68,0.98,0.086,0.095),
            (1.04,1.82,0.87,0.055,0.064)]])
        loft('e8d1a7',[(s*1.04,1.82,0.87,0.055,0.064),(s*.985,1.99,0.8,0,0)])
    if sick:
        oval('f4e5bd',0,1.48,1.38,0.428,0.136,0.405)
        oval('c23926',0,1.49,1.777,0.09,0.081,0.024)
        oval('76b8cc',0,1.686,1.34,0.29,0.142,0.25)
        box('326485',0,1.819,1.34,0.16,0.06,0.16)
    joint('head',(0,1.48,0.88))
    prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), '
                   f'idle_parts: [(model: "models/{name}-head.glb", pivot: (0.,1.48,0.88), radians: (0.24,0.13,0.03), period: 4.7), '
                   f'(model: "models/{name}-tail.glb", pivot: (0.,1.51,-1.14), radians: (0.03,0.,0.39), period: 3.1)], '
                   'pick_size: Some((1.54,1.85,3.12)), extra_pick_boxes: [(0.,1.29,1.5,2.1,1.35,1.)], parts: []),')


def build(prefabs, objects, districts, place, rect, dot, tup):
    groups = []
    districts.insert(0,'(id: "buffalo", name: "Buffalo Bend", bounds: (-163.,-341.,-95.,-300.), entry: (-128.,-320.)),')
    for x,rows in [(-115.5,'grrrg'),(-102.5,'rrg'),(-140.5,'g'),(-153.5,'r')]:
        for i,stage in enumerate(rows):
            z=-287-i*11
            ripe=stage=='r'
            place('golden-paddy' if ripe else 'green-paddy',x,z)
            rect(x-6,z-5,x+6,z+5,'d5b344' if ripe else '95af47')

    prefabs.append('(id: "rice-patch", model: Some("models/rice-patch.glb"), depleted_model: Some("models/rice-stubble.glb"), recovery_parts: [(model: "models/rice-shoots.glb", pivot: (0.,-0.66,0.), travel: Some((0.,0.66,0.)), period: 14.)], pick_size: Some((5.5,1.1,4.5)), parts: []),')
    for obj in list(objects):
        match=re.search(r'prefab: "golden-paddy", position: \(([^,]+),[^,]+,([^)]+)\)',obj)
        if not match:
            continue
        x,z=map(float,match.groups())
        plots = []
        for i,(dx,dz) in enumerate([(-2.8,-2.34),(2.8,-2.34),(-2.8,2.34),(2.8,2.34)]):
            key=f'paddy_{int(x*2)}_{int(z*2)}_{i}'
            plots.append(f'"{key}"')
            objects.append(f'(id: "{key}", name: "Ripe Rice", prefab: "rice-patch", position: {tup(x+dx,0,z+dz)}, interaction: Some("pick_rice"), examine: Some("The grain has turned gold. Pick a handful by hand.")),')
        groups.append('['+', '.join(plots)+'],')
    for sick in (False,True):
        buffalo(prefabs,sick)
    for key,x,z,yaw in [('boon',-124,-322,-1.12),('bend',-132,-323,1.15),
                        ('calf_lane',-261,-444,1.8),('central',4,-207,-1.8),
                        ('south',-4,92,1.4),('north',-124,-291,-1.4)]:
        if key=='boon':
            spec='name: "Boon the Sick Buffalo", prefab: "boon", interaction: Some("talk_boon"), examine: Some("His ears perk up at the jingle of loose change.")'
        else:
            spec='name: "Water Buffalo", prefab: "kwai", interaction: Some("pat_buffalo"), alternatives: ["feed_buffalo"], examine: Some("A gentle giant with a taste for sticky rice.")'
        objects.append(f'(id: "buffalo_{key}", {spec}, position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: 0.83),')
        dot(x,z,1,'ffdc57')
    return groups


def egret():
    # A stationary pair of legs and folded wings. Rotate the neck from the breast.
    for s in (-1,1):
        x=s*.079
        z=s*.085
        loft('4e4834', [(x,.015,z,.023,.023),(x,.27,z-.07,.029,.03),
                        (x,.31,z-.07,.026,.026),(x,.59,z,.035,.035)],6)
        oval('c7a442',x,.036,z+.04,.038,.024,.119,6)
    oval('d8decf',0,.6,0,.184,.196,.35)
    for s in (-1,1):
        oval('fffbea',s*.11,.64,-.095,.103,.151,.32)
        for i in range(3):
            oval(['e1e6df','e7ece4','f7f5e7'][i],s*.16,.587+.044*i,-.21,.049,.052,.237)
    save('field-egret')
    loft('fff9e5',[(0,-.12,0,.106,.099),(0,.014,.024,.123,.127),
                   (0,.16,.065,.093,.088),(0,.34,-.054,.066,.067),
                   (0,.46,-.065,.067,.068),(0,.56,0,.082,.085),(0,.59,.066,.07,.074)],9)
    oval('fff9ef',0,.58,.092,.105,.102,.145)
    oval('f7cd85',0,.633,.052,.096,.064,.12)
    for s in (-1,1):
        oval('f5ad37',s*.09,.586,.131,.023,.033,.041,7)
        oval('211c27',s*.107,.589,.132,.013,.021,.021,7)
    for shade,y in [('f4ab23',.591),('cc7728',.56)]:
        for s in (-1,1):
            a,b,c,d=(0,y+.024,.19),(s*.053,y,.188),(0,y-.02,.19),(0,.532,.482)
            face(shade,a,b,d)
            face(shade,b,c,d)
            face(shade,d,b,a)
            face(shade,d,c,b)
    save('field-egret-neck')


def wayside(prefabs, objects):
    from rice_lane import cart
    cart(covered=True)
    egret()
    prefabs.extend([
        '(id: "harvest-cart", model: Some("models/harvest-cart.glb"), pick_size: Some((2.3,3.48,3.1)), parts: []),',
        '(id: "field-egret", model: Some("models/field-egret.glb"), idle_parts: [(model: "models/field-egret-neck.glb", pivot: (0.,0.64,0.19), radians: (0.37,0.66,0.06), period: 5.7)], parts: []),',
    ])
    objects.extend([
        '(id: "bend_cart", name: "Harvest Cart", prefab: "harvest-cart", position: (-132.,0.,-315.), yaw: 0.15, collision_radius: 1.46, interaction: Some("road_supplies"), examine: Some("Bamboo and rice for sale. The cart pays four baht for fresh khao lam.")),',
        '(id: "bend_fire", name: "Bamboo Hearth", prefab: "rice-hearth", position: (-124.,0.,-315.), yaw: -1.57, collision_radius: 1.14, interaction: Some("roast_rice"), examine: Some("Roast a handful of sticky rice in a bamboo stem. The cart opposite buys the cooked tubes.")),',
        '(id: "bend_bamboo", name: "Bamboo", prefab: "bamboo", position: (-123.,0.,-306.), yaw: 0.34, collision_radius: 0.79, interaction: Some("cut_bamboo"), examine: Some("The road cook likes these hollow green stems for roasting sticky rice.")),',
        '(id: "bend_culms", name: "Bamboo", prefab: "bamboo", position: (-123.4,0.,-328.), yaw: 2.1, collision_radius: 0.79, interaction: Some("cut_bamboo"), examine: Some("Fresh bamboo for the cooking fire down the road.")),',
    ])
    for i,(x,z,yaw) in enumerate([(-122,-323.8,-1.12),(-133.7,-321.9,1.27),(-122.3,-317.8,2.18),
                                  (-134,-310,1.2),(-262.9,-449.1,1.4),(-5.1,-236,1.1),(6.5,-217,-1.3)]):
        objects.append(f'(id: "field_egret_{i}", name: "Cattle Egret", prefab: "field-egret", position: ({x:.2f},0.,{z:.2f}), yaw: {yaw}),')
