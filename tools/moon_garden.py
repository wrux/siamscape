"""West Bagan riverbank. Each wing pivots at the thorax of the moon moth."""
from math import cos, sin, pi
from geometry import face, lathe, save, gold, dark, verts
from bagan import oval, grove

jade, mint, plum, pearl = '198b83', '8ce1b7', '43213f', 'ffedbc'


def wing(s, name):
    # Two scalloped lobes, a trailing tail and a concentric eyespot per lobe.
    def point(x,y,z=0):
        return s*x,y,z-.14*x

    def membrane(colour,*points):
        face(colour,*points)
        face(colour,*reversed(points))

    for cx,cy,outline in [
        (.82,-.35,[(0,.02),(.84,.05),(1.45,-.38),(1.36,-.69),(1.11,-.88),
                   (1.04,-1.22),(1.16,-1.56),(.91,-1.35),(.72,-.86),(.32,-.67),(0,-.27)]),
        (1,.51,[(0,.05),(.38,.63),(.96,1.06),(1.64,1.29),(2.1,1.16),
                (1.86,.88),(1.83,.52),(1.65,.34),(1.58,.09),(1.31,-.09),(.96,-.16),(.41,-.09)])]:
        for i,b in enumerate(outline):
            a=outline[i-1]
            def radial(p,r):
                return point(cx+(p[0]-cx)*r,cy+(p[1]-cy)*r,.12*(1-r))
            for r,t,c in [(1,.93,plum),(.93,.88,gold),(.88,.79,jade),
                          (.79,0,mint if i%2 else '5cc99c')]:
                membrane(c,radial(a,r),radial(b,r),radial(b,t),radial(a,t))
        for i in range(16):
            def spot(j,r):
                angle=j*pi/8
                return point(cx+r*cos(angle),cy+r*sin(angle),.125)
            for r,t,c in [(.236,.19,plum),(.19,.13,gold),(.13,.08,plum),(.08,0,pearl)]:
                membrane(c,spot(i,r),spot(i+1,r),spot(i+1,t),spot(i,t))
    save('moon-wing-'+name)


def pedestal(radius):
    for y,h,r,t,c in [(0,.18,1,1,plum),(.18,.1,1,.9,gold),(.28,.34,.88,.73,'a64b30'),
                      (.62,.09,.76,.88,gold),(.71,.17,.87,.94,jade),(.88,.07,.97,.97,gold)]:
        lathe(c,0,y,0,[(0,r*radius),(h,t*radius)],12)
    lathe(dark,0,.95,0,[(0,.94*radius),(.03,0)],12)
    for i in range(12):
        a=i*pi/6
        oval(pearl if i%2 else gold,.82*radius*cos(a),.46,.82*radius*sin(a),.079,.146,.079,6)


def models():
    for lit in (False,True):
        pedestal(.77)
        lathe(plum,0,.94,0,[(0,.43),(.35,.17),(.85,.18),(1,.55)],10)
        for i in range(10):
            a=i*pi/5
            oval('e76655',.44*cos(a),2,.44*sin(a),.16,.29,.16,8)
        lathe(gold,0,2.02,0,[(0,.64),(.12,.59),(.14,0)],12)
        start=len(verts)
        if lit:
            lathe(pearl,0,2.14,0,[(0,.18),(.31,.31),(.76,.13),(1,0)],10)
        save('moon-beacon-lit' if lit else 'moon-beacon',glow_from=start if lit else None)
    for awake in (False,True):
        pedestal(1.36)
        for i in range(16):
            a=i*pi/8
            oval('f99888' if i%2 else 'eb5769',cos(a),1.11,sin(a),.23,.38,.23,8)
        if awake:
            oval(plum,0,2.54,0,.19,.82,.18)
            for j in range(5):
                oval(gold,0,2.1+j*.16,0,.21,.047,.19)
            oval(pearl,0,3.24,0,.29,.28,.24)
            for s in (-1,1):
                oval(plum,s*.15,3.3,.18,.094,.113,.085)
                oval(pearl,s*.14,3.34,.26,.024,.028,.022,6)
                for j in range(9):
                    oval(gold,s*(.11+.04*j),3.44+.06*j,.02,.05,.072,.045,6)
        else:
            oval('ffc359',0,1,0,.67,.29,.67)
        save('moon-moth' if awake else 'moon-lotus')
    wing(-1,'west')
    wing(1,'east')


def build(prefabs,objects,districts,place,dot,tup,groups):
    models()
    districts.insert(0,'(id: "moon_garden", name: "Moon Garden", bounds: (-548.,-652.,-531.,-630.), entry: (-540.,-633.)),')
    prefabs.extend([
        '(id: "moon-beacon", model: Some("models/moon-beacon.glb"), depleted_model: Some("models/moon-beacon-lit.glb"), pick_size: Some((1.56,2.65,1.56)), recovery_lamps: [(kind: Flame, position: (0.,2.56,0.), size: 1.21, lumens: 125000.)], parts: []),',
        '(id: "moon-moth", model: Some("models/moon-moth.glb"), depleted_model: Some("models/moon-lotus.glb"), pick_size: Some((4.1,3.94,1.68)), idle_parts: [(model: "models/moon-wing-west.glb", pivot: (-0.08,2.74,0.), radians: (0.,0.57,0.), period: 1.65), (model: "models/moon-wing-east.glb", pivot: (0.08,2.74,0.), radians: (0.,-0.57,0.), period: 1.65)], parts: []),',
    ])
    objects.append('(id: "moon_moth", name: "Moon Moth", prefab: "moon-moth", position: (-540.,0.,-643.), collision_radius: 1.39, interaction: Some("calm_moth"), examine: Some("Two circles of gold on each wing mirror the beacons to the south.")),')
    dot(-540,-643,1.55,'ffdc57')
    for s,key in [(-1,'west'),(1,'east')]:
        x=-540+s*4.85
        objects.append(f'(id: "moon_{key}", name: "{key.title()} Beacon", prefab: "moon-beacon", position: {tup(x,0,-637)}, collision_radius: 0.84, interaction: Some("kindle_beacon"), examine: Some("The moth rests while both lights shine.")),')
        dot(x,-637,1.1,'ffdc57')
        for z in (-640,-643,-646):
            place('flower-pot',x,z,.35)
    grove(objects,groups,[(-544.85,-649),(-535.15,-649)],dot,tup)
