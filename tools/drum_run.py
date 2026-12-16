"""Regional footraces, with gilded standards and a barrel drum."""
from math import pi, sin, cos
from geometry import box, lathe, gold, dark, wood, save, lamp

IVORY='ffefb8'
RED='b62829'

def drum():
    lathe(dark,0,0,0,[(0,.81),(.13,.84),(.24,.67),(.44,.57),(.57,.68)],16)
    lathe(RED,0,.51,0,[(0,.632),(.26,.751),(.56,.79),(.84,.74),(1.03,.65)],20)
    for i in range(20):
        a=2*pi*i/20
        for j in range(3):
            r=.712+.069*(1-abs(j-1))
            lathe('f8c359',r*cos(a),.613+j*.291,r*sin(a),[(0,.026),(.306,.026)],5)
    for y,r in [(0.1,.85),(.51,.71),(.609,.704),(.76,.781),(1.05,.826),(1.36,.775),(1.495,.733)]:
        lathe(gold,0,y,0,[(0,r),(.051,r)],20)
    lathe(IVORY,0,1.54,0,[(0,.693),(.056,.662)],20)
    for i,col in enumerate([dark,gold,RED]):
        lathe(col,0,1.6+i*.006,0,[(0,.268-.058*i),(.006,.268-.058*i)],18)
    for s in [-1,1]:
        x=s*.905
        lathe(wood,x,0,-.31,[(0,.16),(.25,.105),(.42,.061),(2.72,.06)])
        lathe(gold,x,2.7,-.31,[(0,.097),(.15,.118),(.46,.012)])
        lamp(x,2.32,-.31,.7)
        box('68112a',x,1.49,-.31,.23,.683,.03)
        box(gold,x,1.46,-.28,.138,.138,.029,pi/4)
    save('festival-drum')

def flag(key,colour,count):
    def base():
        lathe(dark,0,0,0,[(0,.64),(.19,.6),(.3,.43),(.58,.28),(.73,.12)],12)
        lathe(colour,0,.36,0,[(0,.441),(.24,.316)],12)
        for y,r in [(.13,.65),(.32,.45),(.64,.26)]:
            lathe(gold,0,y,0,[(0,r),(.073,r)])
    base()
    lathe(gold,0,.71,0,[(0,.19),(.13,.24),(.24,.108),(.27,.04)])
    save('race-'+key+'-low')
    base()
    lathe(dark,0,.73,0,[(0,.12),(2.83,.086)],12)
    for y,r in [(1,.145),(3.55,.16)]:
        lathe(gold,0,y,0,[(0,r),(.073,r)])
    lathe(gold,0,3.626,0,[(0,.087),(.145,.18),(.55,.012)])
    box(wood,0,3.36,0,1.69,.092,.092)
    box(colour,0,2.19,.096,1.215,2.39,.058)
    for s in [-1,1]:
        box(gold,.541*s,2.19,.096,.047,2.39,.071)
        for y in [1.08,1.19,3.17,3.26]:
            box(IVORY,0,y,.137*s+.095,1.18,.036,.018)
        for i in range(2):
            box(gold,s*.746,3.17-i*.34,0,.108,.24,.104)
        for i in range(count):
            y=2.18+(i-(count-1)*.5)*.462
            for j,(c,w) in enumerate([(gold,.358),(dark,.279),(IVORY,.196)]):
                box(c,0,y,.095+s*(.151+j*.016),w,w,.018,pi/4)
            for side in [-1,1]:
                box(IVORY,side*.372,y,.095+s*.14,.115,.115,.021,pi/4)
    for i in range(-6,7):
        box(gold if i%2 else colour,.09*i,.894+.012*abs(i),.09,.043,.32-.028*abs(i),.045)
    save('race-'+key)

def regional_laps(objects):
    for key, title, level, seconds, xp, start, stops in [
        ('canal', 'Khlong Dash', 10, 60, 95, (29,-0.5),
         [(31.7,-10), (54.4,-7), (54.2,12), (31.9,3.8)]),
        ('wall', 'Lanna Wall Run', 25, 90, 180, (-260,-486),
         [(-282,-486), (-282,-538), (-230,-538), (-230,-486), (-252,-486)])
    ]:
        x,z = start
        area = title.split()[0]
        objects.append(f'(id: "{key}_drum", name: "{title} Drum", prefab: "festival-drum", position: ({x}.,0.,{float(z)}), yaw: 0.85, collision_radius: 1.04, interaction: Some("start_{key}_lap"), examine: Some("Agility {level}. Touch {len(stops)} standards in order within {seconds} seconds for {xp} XP.")),')
        for i,(x,z) in enumerate(stops,1):
            colour = ('ruby','sun','jade','indigo')[(i-1)%4]
            last = i == len(stops)
            obj = key+'_'+('finish' if last else colour)
            label = colour.title()+(' Finish' if last else ' Standard')
            objects.append(f'(id: "{obj}", name: "{area} {label}", prefab: "race-{colour}", position: ({float(x)},0.,{float(z)}), yaw: 0.2, collision_radius: 0.66, interaction: Some("tag_{obj}"), examine: Some("{title}, flag {i} of {len(stops)}.")),')


def build(prefabs,objects,place,dot,tup):
    drum()
    prefabs.append('(id: "festival-drum", model: Some("models/festival-drum.glb"), pick_size: Some((2.12,2.68,1.54)), lamps: [(kind: Paper, position: (-0.905,2.32,-0.31), size: 0.7, lumens: 37000.), (kind: Paper, position: (0.905,2.32,-0.31), size: 0.7, lumens: 37000.)], parts: []),')
    regional_laps(objects)
    objects.append('(id: "run_drum", name: "Festival Drum", prefab: "festival-drum", position: (-130.65,0.,-628.), yaw: 0.85, collision_radius: 1.04, interaction: Some("start_circuit"), examine: Some("Strike the drum and touch all four standards in order. Teleporting ends the lap.")),')
    dot(-130.65,-628,1.3,'efb83c')
    for i,(key,title,c,x,z,yaw) in enumerate([
        ('ruby','Ruby','ce1936',-11,5,.88),
        ('sun','Sun','ee9321',0,-3,.1),
        ('jade','Jade','0c9580',11,5,-.63),
        ('indigo','Indigo','3d43b1',1.9,16,-.18)
    ],1):
        flag(key,c,i)
        prefabs.append(f'(id: "race-{key}", model: Some("models/race-{key}.glb"), pick_size: Some((1.4,3.65,0.84)), cutaway_model: Some("models/race-{key}-low.glb"), sight_boxes: [(0.,0.88,0.,1.35,2.68,0.46)], cutaway_pick_box: Some((0.,0.,0.,1.26,1.,1.26)), parts: []),')
        objects.append(f'(id: "post_{key}", name: "{title} Standard", prefab: "race-{key}", position: {tup(-128+x,0,-640+z)}, yaw: {yaw}, collision_radius: 0.66, interaction: Some("tag_{key}"), examine: Some("Stop {i} of four on the festival circuit.")),')
        dot(-128+x,-640+z,1.08,c)
    for side in [-1,1]:
        for x,z in [(7.5,-4.5),(16,4),(19,10),(10.7,23.4)]:
            place('tree',-128+x*side,-640+z,.87,side*.8)
            dot(-128+x*side,-640+z,2.6,'4c8038')
        for x,z in [(6,9),(8,9),(14,6),(14,4),(2.21,-3.3),(5.7,13.1)]:
            place('flower-pot',-128+x*side,-640+z,.39)
        for x,z in [(6.97,9),(14,5),(5.7,15)]:
            place('court_lamp',-128+x*side,-640+z,.39,-side*1.1)
