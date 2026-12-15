"""Lamphun festival court. Each lotus post carries its sequence in gold bands."""
from math import sin, cos, pi
from geometry import box, lathe, face, save, gold, dark, wood, lamp

cream = 'ffe5a0'


def hoop(x, y, z, radius, color):
    for i in range(24):
        a, b = i*pi/12, (i+1)*pi/12
        def section(t):
            return [(x + r*cos(t), y + h, z + r*sin(t)) for r,h in
                    [(radius-.034,0),(radius,.035),(radius+.034,0),(radius,-.035)]]
        left, right = section(a), section(b)
        for j in range(4):
            face(cream if i%6==0 else color,left[j-1],left[j],right[j],right[j-1])


def rack():
    for x in [-.78,.78]:
        for z in [-.36,.36]:
            lathe(dark,x,0,z,[(0,.13),(.87,.085)])
            lathe(gold,x,.18,z,[(0,.13),(.07,.13)])
        lathe(wood,x,.9,-.36,[(0,.07),(1.65,.07)])
        lamp(x,2.1,-.36,.69)
    box(dark,0,.87,0,2.08,.21,1.09)
    box(gold,0,.96,0,2.13,.047,1.12)
    box(wood,0,1,0,2.05,.065,1.07)
    box('167776',0,.62,.422,1.46,.4,.052)
    for i in [-1,0,1]:
        box(gold,i*.47,.62,.453,.22,.22,.025,pi/4)
    for i,c in enumerate(['bd2747','eba029','139890']):
        x=(i-1)*.61
        lathe(dark,x,1.03,0,[(0,.054),(.52,.054)])
        for j in range(4):
            hoop(x,1.08+.081*j,0,.24,c)
    box(dark,0,2.52,-.36,2.38,.14,.16)
    for i in range(5):
        x=(i-2)*.29
        box('bb2540',x,2.28,-.38,.26,.37,.05)
        box(gold,x,2.1,-.38,.18,.18,.052,pi/4)
    save('ring-rack')


def lotus(key, color, number):
    lathe(dark,0,0,0,[(0,.91),(.17,.94),(.32,.68)],16)
    lathe(gold,0,.16,0,[(0,.95),(.052,.95)],16)
    lathe(color,0,.31,0,[(0,.68),(.38,.59),(.58,.77)],16)
    for i in range(12):
        a=i*pi/6
        lathe(cream if i%2 else gold,.55*cos(a),.52,.55*sin(a),
              [(0,.085),(.28,.19),(.49,.15),(.68,.01)],6)
    lathe(color,0,.88,0,[(0,.59),(.3,.41),(.46,.26)],16)
    lathe(gold,0,1.3,0,[(0,.29),(.085,.32),(.17,.11)])
    lathe(color,0,1.44,0,[(0,.12),(.95,.099)],12)
    for i in range(number):
        lathe(cream,0,1.68+.18*i,0,[(0,.125),(.075,.125)],12)
    lathe(gold,0,2.35,0,[(0,.1),(.1,.16),(.21,.105),(.32,.01)],12)
    for i in range(number):
        hoop(0,.035+i*.08,0,1.065,color)
    save('lotus-'+key)


def build(prefabs, objects, dot, tup):
    rack()
    prefabs.append('(id: "ring-rack", model: Some("models/ring-rack.glb"), pick_size: Some((2.12,2.6,1.1)), lamps: [(kind: Paper, position: (-0.78,2.1,-0.36), size: 0.69, lumens: 32000.), (kind: Paper, position: (0.78,2.1,-0.36), size: 0.69, lumens: 32000.)], parts: []),')
    objects.append('(id: "ring_rack", name: "Festival Rings", prefab: "ring-rack", position: (-258.8,0.,-373.1), yaw: 0.74, collision_radius: 1.06, interaction: Some("start_rings"), examine: Some("Borrow three rings. Look for posts with one, two and three bands.")),')
    dot(-258.8,-373.1,1.3,'d19928')
    for i,(key,name,color,x,z) in enumerate([
        ('rose','Rose','d02e56',-262,-379),
        ('amber','Amber','f58e1f',-254,-386),
        ('jade','Jade','12978d',-249,-379)
    ],1):
        lotus(key,color,i)
        prefabs.append(f'(id: "lotus-{key}", model: Some("models/lotus-{key}.glb"), pick_size: Some((1.79,2.62,1.79)), parts: []),')
        objects.append(f'(id: "lotus_{key}", name: "{name} Lotus", prefab: "lotus-{key}", position: {tup(x,0,z)}, collision_radius: 1.05, interaction: Some("ring_{key}"), examine: Some("Lotus {i} of three. Start at the ring rack beside the city entrance.")),')
        dot(x,z,1.18,color)
