"""Sugar palm stand on the road across the Mill Bend chunk boundary."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw
from geometry import OUT, box, face, lathe, save, save_with_cutaway, gold, dark, wood, rim

jade, straw, clay = '247a65', 'ffda84', 'ae4934'


def palm():
    # Leaf bases leave a stepped pattern on the trunk.
    lathe(dark,0,-.12,0,[(0,.62),(.62,.38),(4.9,.26),(5.5,.57)],10)
    for i in range(17):
        r=.41-.009*i
        lathe([wood,rim,'805136'][i%3],0,.29+i*.28,0,[(0,r),(.12,r+.03),(.22,r-.01)],10)
    for i in range(14):
        a=i*2.4
        lift=[-.44,.17,.76,1.22][i%4]
        def tip(r,t,y):
            return (r*cos(a)-t*sin(a),5.24+lift*r*.6+y,r*sin(a)+t*cos(a))
        # A triangular petiole joins each folded fan to the crown.
        for side in (-1,1):
            stem=(tip(0,0,-.06),tip(0,.085*side,.06),tip(1.02,.04*side,.2),tip(1.02,0,.1))
            face('887633',*stem)
            face('69662f',*reversed(stem))
        for j in range(-6,7):
            t=j*.157
            r=2.74-abs(t)*.49
            shade=['426b32','55833a','699640','85aa48'][i%4]
            edge=['32592f','407135','538032','73983b'][i%4]
            base=tip(.92,0,.16)
            mid=tip(r*.76,t,.38)
            end=tip(r,t*1.41,-.26+abs(t)*.35)
            for s in (-1,1):
                # Shared valley between adjacent pleats, separated tips.
                valley=t+s*.0785
                wing=tip((2.74-abs(valley)*.49)*.76,valley,.25)
                for tri in [(base,mid,wing),(mid,end,wing)]:
                    face(shade,*tri)
                    face(edge,*reversed(tri))
        if i%3==0:
            lathe('68362c',.62*cos(a),4.56,.62*sin(a),[(0,.1),(.2,.24),(.48,.16)],8)
    save_with_cutaway('sugar-fan',1.22)


def rack(full):
    for x in (-.81,.81):
        box(wood,x,.92,0,.15,1.94,.17)
        for y in (.22,1.52,1.76):
            box(straw,x,y,0,.18,.064,.21)
        lathe(gold,x,1.88,0,[(0,.13),(.15,.06),(.21,0)],8)
    box(dark,0,1.65,0,2.1,.14,.18)
    for i in range(15):
        box(jade if i%2 else '4a9e65',(i-7)*.14,1.92,0,.145,.09,.75,pitch=.21)
    box(rim,0,.34,0,1.82,.15,.61)
    for x in (-.5,0,.5):
        for s in (-1,1):
            box(straw,x+s*.09,1.43,.14,.024,.52,.028,roll=s*.39)
        lathe('a47c34',x,.53,.14,[(0,.15),(.72,.18)],10)
        for h in (.06,.55,.69):
            lathe('dbbd59',x,.53+h,.14,[(0,.19),(.036,.19)],10)
        lathe('492b19',x,1.25,.14,[(0,.15),(.015,.15)],10)
        if full:
            lathe('ffeab4',x,1.265,.14,[(0,.144),(.012,.144)],10)
            box(clay,x,1.01,.316,.25,.19,.021)
            box(gold,x,1.01,.33,.11,.11,.025,roll=pi/4)
    if full:
        lathe(jade,0,.38,.43,[(0,.21),(.28,.34),(.32,.33)],12)
        lathe('fff0be',0,.69,.43,[(0,.305),(.02,.305)],12)
    save('sap-rack' if full else 'sap-rest')


def pan():
    lathe(dark,0,0,0,[(0,1.),(.16,1.),(.24,.91)],16)
    for i in range(3):
        lathe([clay,'bb5438','933929'][i],0,.22+i*.21,0,[(0,.87),(.19,.89)],16)
    box('411f25',0,.49,.856,.76,.53,.1)
    for i in range(-2,3):
        box('ff842c',i*.123,.37,.93,.12,.19+.22*cos(i),.04,roll=-.1*i)
    lathe('542d2b',0,.8,0,[(0,.63),(.15,.69),(.46,1.04)],18)
    lathe('ce7134',0,1.05,0,[(0,.82),(.22,1.08)],18)
    lathe(gold,0,1.25,0,[(0,1.12),(.08,1.12)],18)
    lathe('ce571a',0,1.32,0,[(0,1.01),(.018,1.01)],18)
    for i in range(23):
        r=.22+.72*(i%7)/7
        lathe('ffb534',r*cos(i*2.4),1.335,r*sin(i*2.4),[(0,.079),(.052,.04)],7)
    for s in (-1,1):
        box(wood,1.15*s,1.24,0,.38,.14,.23)
        box(dark,1.32*s,1.24,0,.11,.15,.47)
    box(rim,.36,1.71,.12,.09,1.31,.1,roll=-.6)
    save('sugar-pan')


def icons():
    for key in ['palm-sap','palm-sugar','sweet-rice']:
        im=Image.new('RGBA',(48,48))
        d=ImageDraw.Draw(im)
        ink='#2b1915'
        if key=='palm-sap':
            d.arc((12,2,36,26),180,360,'#edae5e',4)
            d.polygon([(10,15),(38,15),(35,43),(13,43)],'#987532',ink,2)
            for y in (18,36):
                d.rectangle((10,y,38,y+5),'#ffd778',ink,1)
            d.ellipse((9,10,39,20),'#fff3c6',ink,2)
            d.polygon([(24,22),(31,29),(24,36),(17,29)],'#ff6341',ink)
        else:
            d.polygon([(2,30),(10,13),(41,19),(46,33),(26,45)],'#368859',ink,2)
            for x,y in ([(15,24),(31,26),(24,15)] if key=='palm-sugar' else [(23,23)]):
                r=10 if key=='palm-sugar' else 17
                d.ellipse((x-r,y-4,x+r,y+11),'#a54422',ink,2)
                d.ellipse((x-r,y-9,x+r,y+4),'#ffb44c' if key=='palm-sugar' else '#ce5827',ink,2)
                if key=='sweet-rice':
                    for j in range(21):
                        u,v=x+12*cos(j*2.4)*(j%5+1)/5,y-3+5*sin(j*2.4)
                        d.line((u,v,u+2,v-1),'#ffe59c',2)
        im.save(OUT.parent/'ui'/(key+'.png'))


def build(prefabs,objects,districts,place,dot,tup):
    palm()
    rack(True)
    rack(False)
    pan()
    icons()
    prefabs.extend([
        '(id: "sugar-fan", model: Some("models/sugar-fan.glb"), cutaway_model: Some("models/sugar-fan-low.glb"), sight_boxes: [(0.,0.,0.,0.8,5.4,0.8),(0.,4.,0.,5.6,3.8,5.6)], parts: []),',
        '(id: "sap-rack", model: Some("models/sap-rack.glb"), depleted_model: Some("models/sap-rest.glb"), pick_size: Some((2.1,2.1,1.4)), parts: []),',
        '(id: "sugar-pan", model: Some("models/sugar-pan.glb"), lamps: [(kind: Flame, position: (0.,0.46,1.), size: 0.32, lumens: 12000.)], pick_size: Some((2.5,1.6,2.1)), parts: []),',
    ])
    districts.insert(0,'(id: "sugar_grove", name: "Sugar Palm Grove", bounds: (-82.,240.,-46.,272.), entry: (-64.,256.)),')
    rng=Random(520)
    for side in (-1,1):
        for row in range(3):
            for col in range(7):
                x=-79+5*col+rng.uniform(-.7,.7)
                z=256+side*(9+row*5+rng.uniform(-.7,.7))
                place('sugar-fan',x,z,.62,rng.uniform(0,6.28))
                dot(x,z,2.1,'346534')
                if (col+row)%2==0:
                    place('grove-grass',x+1,z,0,rng.uniform(0,6.28))
    def station(key,name,model,x,z,yaw,r,action,hint):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{model}", position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: {r}, interaction: Some("{action}"), examine: Some("{hint}")),')
        dot(x,z,1.6,'ffdc57')
    for key,x in [('west',-68),('east',-60)]:
        station('sap_'+key,'Palm Sap Rack','sap-rack',x,252,0.,.94,'collect_sap','Red bands mark the full bamboo tubes. Carry the sap to the copper pan.')
    station('sugar_pan','Copper Pan','sugar-pan',-64,252,0.,1.05,'simmer_sap','Boil sap into sugar here. Stir the sugar into sticky rice at the griddle.')
    station('sugar_bins','Sticky Rice','rice-bins',-68,260,3.14,.92,'scoop_rice','A scoop of rice for the griddle across from the pan.')
    station('sugar_griddle','Sweet Rice Griddle','salt-griddle',-64,260,3.14,1.05,'make_sweet_rice','Stir sticky rice and palm sugar together. Eat a portion to restore run energy.')
    station('sugar_trader','Sugar Merchant','merchant',-61.5,259.6,3.14,.5,'trade_sugar','The merchant buys palm sugar and sweet rice for the journey south.')
    for x,z,yaw in [(-66,251.8,0.),(-62,251.8,0.),(-66,260.3,pi)]:
        place('court_lamp',x,z,.38,yaw)
    return '["sap_west", "sap_east"],'
