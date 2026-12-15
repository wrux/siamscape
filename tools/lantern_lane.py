"""Lantern makers on the east bank and a lamp stand on the summit."""
from math import pi, cos, sin, hypot, atan2
from random import Random
from PIL import Image, ImageDraw
from geometry import box, lathe, face, lamp, save, save_with_cutaway, OUT, wood, dark, rim, gold


def garland():
    # A dipped silk cord with alternating pleated globes and folded paper pennants.
    for sign in (-1,1):
        x=3.7*sign
        lathe('813a29',x,0,0,[(0,.18),(.69,.171),(4.8,.115)],10)
        for y in (0, .6, 4.24, 4.62):
            lathe(gold,x,y,0,[(0,.19),(.09,.19)],10)
        lathe(gold,x,4.76,0,[(0,.21),(.19,.16),(.48,.01)],8)
    def sag(x):
        return 3.69+.061*x*x
    for i in range(-8,8):
        a,b=i*.464,(i+1)*.464
        box(dark,(a+b)/2,(sag(a)+sag(b))/2,0,hypot(b-a,sag(b)-sag(a))+.012,.045,.046,
            roll=atan2(sag(b)-sag(a),b-a))
    for i in range(-3,4):
        x=.93*i
        y=sag(x)
        if i%2:
            for s in (-1,1):
                box('14736a',x,y-.38,0,.39,.76,.045)
                box('f9d98c',x,y-.4,s*.03,.22,.22,.012,roll=pi/4)
                box('a7362b',x,y-.4,s*.043,.115,.115,.012,roll=pi/4)
                box(gold,x,y-.68,s*.03,.39,.045,.02)
            for j in range(-2,3):
                box('fbc45b',x+j*.075,y-.85,0,.04,.21,.036)
        else:
            box(dark,x,y-.115,0,.033,.23,.03)
            lamp(x,y-.55,0,.96)
    save_with_cutaway('lantern-arch',1.)


def drying(full):
    rng=Random(81)
    for s in (-1,1):
        box(wood,s*1.16,1.14,0,.134,2.3,.13)
        box(dark,s*1.16,.12,0,.24,.24,1.02)
        box(rim,s*1.16,.67,-.31,.08,1.36,.12,pitch=.43)
    for y in (.48,2.03):
        box('c38842',0,y,0,2.68,.1,.15)
    for x in (-.57,.57):
        for s in (-1,1):
            box('92572e',x+.52*s,1.25,0,.046,1.46,.06)
        if full:
            box('fae6b9',x,1.25,0,1.,1.45,.025)
            for i in range(34):
                u,v=x+rng.uniform(-.44,.44),rng.uniform(.61,1.89)
                box(rng.choice(('c65540','dc983e','8a9a57','b99970')),u,v,0,.035,.09,.041,roll=rng.random()*pi)
        else:
            for i in range(-4,5):
                box(rim,x+.11*i,1.25,0,.019,1.46,.022)
    save('saa-rack' if full else 'saa-frame')


def workshop():
    # Open timber shop, steep two-tier roof with gilded fascia and curved finials.
    for s in (-1,1):
        for t in (-1,1):
            x,z=s*2.46,t*1.49
            box('83332a',x,1.58,z,.21,3.24,.21)
            box(dark,x,.31,z,.35,.65,.35)
            for y in (.66,2.77,3.06):
                box(gold,x,y,z,.27,.08,.27)
            box(wood,x-s*.35,2.78,z,.18,1.25,.18,roll=s*.78)
        box('762623',0,3.18,1.52*s,5.9,.28,.23)
        box('ffb954',0,3.18,1.655*s,5.94,.069,.055)
        for x in (-1.78,1.78):
            lamp(x,2.64,1.55*s,.88)
        for tier in (0,1):
            length=6.62-tier*.62
            z=s*(1.62-tier*.99)
            y=3.52+tier*.71
            box('215652',0,y,z,length,.15,1.64,pitch=.57*s)
            for i in range(-15,16):
                box('34837a',i*length/31,y+.077,z,.055,.085,1.68,pitch=.57*s)
            box(gold,0,y-.452,z+s*.706,length+.15,.15,.16)
            for t in (-1,1):
                x=t*length/2
                box('b9412a',x,y+.12,z,.16,.19,1.78,pitch=.57*s)
                box(gold,x,y+.24,z,.18,.074,1.82,pitch=.57*s)
                for j in range(4):
                    box(gold,x,y-.22+j*.115,z+s*(.82+j*.07),.14-j*.027,.21,.14-j*.025,pitch=.47*s)
        box('a43327',0,4.67,0,6.2,.18,.33)
        lathe(gold,s*3,4.73,0,[(0,.2),(.14,.23),(.7,.018)],8)
    for i in range(20):
        box(wood if i%2 else rim,(i-9.5)*.277,.11,0,.272,.22,3.56)
    box('543323',0,1.12,-1.48,4.83,1.8,.15)
    for i in range(9):
        x=(i-4)*.52
        box('ab7238',x,1.17,-1.33,.48,1.82,.14)
        box(('f4b452','a52a39','176664')[i%3],x,1.37,-1.23,.38,1.16,.053)
        box('fff0bb',x,1.47,-1.18,.18,.18,.03,roll=pi/4)
    save_with_cutaway('saa-workshop',1.38)


def bench():
    for s in (-1,1):
        for t in (-1,1):
            box(dark,s*1.06,.52,t*.46,.15,1.08,.15)
        box('a63829',0,.78,s*.46,2.23,.19,.15)
        box(gold,0,.81,s*.55,2.23,.048,.04)
    for i in range(6):
        box(rim if i%2 else wood,0,.99,(i-2.5)*.212,2.63,.13,.206)
    for i in range(6):
        box('efd68c',-.74,1.07+i*.027,0,.91,.024,.78)
    for i in range(7):
        box('99953c',.05+i*.052,1.08,.05,.037,.05,1.)
    lamp(.82,1.51,0,1.)
    save('lantern-bench')


def beacon(lit):
    lathe('73352b',0,0,0,[(0,.76),(.2,.76),(.32,.59),(.41,.64),(.5,.44),(.84,.36),(.92,.6),(1.,.6)],8)
    for y,r in [(.17,.77),(.4,.65),(.9,.59),(1.01,.62)]:
        lathe(gold,0,y,0,[(0,r),(.045,r)],8)
    for i in range(8):
        a=i*pi/4
        lathe('ffd666',.51*cos(a),1.04,.51*sin(a),[(0,.11),(.14,.15),(.32,.01)],6)
    if lit:
        lamp(0,1.78,0,1.66)
    else:
        lathe('442524',0,1.06,0,[(0,.35),(.061,.35)],10)
    save('summit-lit' if lit else 'summit-stand')


def lane():
    rng=Random(94)
    for i in range(25):
        for s in (-1,1):
            box(rng.choice(('d1ac79','cd9c67','d4b787')),i,.007,s*.53,.975,.034,1.024)
            box('ae5738',i,.023,s*1.16,.978,.052,.166)
            if i%3==0:
                box('eabd69',i,.054,s*1.16,.27,.034,.166)
    for i in range(29):
        x=rng.uniform(2,24)
        z=rng.choice((-1,1))*rng.uniform(1.6,2.1)
        if 3<x<7 or 12<x<16 or 21<x<23: continue
        for j in range(7):
            a=j*2*pi/7
            u,v=.27*cos(a),.27*sin(a)
            pt=[(x-v*.28,.01,z+u*.28),(x+v*.28,.01,z-u*.28),(x+u,.38,z+v)]
            face('538038',*pt)
            face('608b47',*reversed(pt))
        lathe('ffac31' if i%2 else 'd24f45',x,.29,z,[(0,.061),(.13,.164),(.18,.11)],7)
    save('lantern-walk')


def icons():
    for kind in ('saa-paper','boat-lantern'):
        im=Image.new('RGBA',(128,128))
        d=ImageDraw.Draw(im)
        ink='#41211a'
        if kind=='saa-paper':
            for i in range(3):
                y=39-12*i
                d.polygon([(15,y+15),(93,y),(115,y+59),(34,y+77)],'#ffdfa3',ink,5)
            for i in range(12):
                x,y=38+((i*23)%51),33+((i*19)%42)
                d.ellipse((x,y,x+7,y+10),('#ba3d25','#749249')[i%2])
        else:
            d.line((64,79,64,118),'#eea12b',10)
            d.rounded_rectangle((23,17,105,97),29,'#d73a24',ink,5)
            for w in (19,31):
                d.ellipse((64-w,18,64+w,96),outline='#ff9765',width=4)
            for y in (9,89):
                d.rectangle((42,y,86,y+14),'#e5a639',ink,4)
            d.rectangle((24,52,104,62),'#ffdf86')
        im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/f'{kind}.png')


def build(prefabs,objects,place,dot,rect,blocked_rect,tup):
    garland()
    workshop()
    bench()
    lane()
    icons()
    for full in (True,False):
        drying(full)
        beacon(full)
    def paper(x,y,z,size,power):
        return f'(kind: Paper, position: {tup(x,y,z)}, size: {float(size)}, lumens: {float(power)})'
    arches=', '.join(paper(x,3.14+.061*x*x,0,.96,54000) for x in (-1.86,0,1.86))
    shop=', '.join(paper(x,2.64,z,.88,63000) for x in (-1.78,1.78) for z in (-1.55,1.55))
    for name,extra in [
        ('lantern-walk',''),
        ('lantern-arch',f'cutaway_model: Some("models/lantern-arch-low.glb"), sight_boxes: [(0.,2.75,0.,7.6,2.,0.85)], lamps: [{arches}],'),
        ('saa-workshop',f'cutaway_model: Some("models/saa-workshop-low.glb"), sight_boxes: [(0.,0.,0.,5.6,3.,3.6),(0.,3.,0.,6.8,2.,4.8)], lamps: [{shop}],'),
        ('lantern-bench','pick_size: Some((2.62,1.92,1.31)),'),
        ('saa-rack','pick_size: Some((2.64,2.24,1.1)), depleted_model: Some("models/saa-frame.glb"),'),
        ('summit-stand',f'pick_size: Some((1.54,2.46,1.54)), depleted_model: Some("models/summit-lit.glb"), recovery_lamps: [{paper(0,1.78,0,1.73,148000)}],'),
    ]:
        prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra} parts: []),')
    def station(key,name,kind,x,z,r,action,detail,yaw=0,y=0):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,y,z)}, yaw: {float(yaw)}, collision_radius: {float(r)}, interaction: Some("{action}"), examine: Some("{detail}")),')
        dot(x,z,1.52,'ffdc57')
    place('lantern-walk',131,-496.8)
    rect(131,-498,155,-496,'dcb177')
    place('saa-workshop',138,-499.8,2.54)
    rect(135,-502,141,-498,'8f382c')
    for x in [144,151]:
        place('lantern-arch',x,-496.8,0,pi/2)
        for z in (-500.5,-493.1):
            blocked_rect(x-.42,z-.42,x+.42,z+.42)
    for x,z in [(117,-500),(133,-492),(144,-491),(155,-489),(153,-503),(119,-487)]:
        place('banana-clump',x,z,.6,x*.81)
        dot(x,z,1.7,'497739')
    station('kham','Kham','outfit-lotus',131.25,-497.45,0,'talk_kham','Tiny flecks of mulberry paper cling to her sleeves.',-.94)
    station('lantern_table','Lantern Bench','lantern-bench',138,-494.45,1.18,'fold_lantern','A half-finished lantern rests on the lacquered table.',3.14159)
    station('saa_east','Paper Screen','saa-rack',155,-498.7,1.19,'lift_paper','Flower petals are caught between the fibres.',-.37)
    station('saa_south','Paper Screen','saa-rack',155,-494.2,1.19,'lift_paper','A wet sheet of mulberry paper dries in the sun.',-2.66)
    station('river_culms','Bamboo','bamboo',147,-499.4,.79,'cut_bamboo','The narrow stems bend easily around a paper shade.')
    station('boat_light','Summit Lamp','summit-stand',130.5,-518.65,.72,'light_beacon','An empty brass cup faces the boats below.',0,10)
