"""Lamphun's inlay and festival benches, matching back pieces and inventory art."""
from math import pi
from PIL import Image, ImageDraw
from geometry import OUT, box, lathe, lamp, save, verts, gold, dark, wood, rim
from characters import oval
from accessories import harness

jade, mint, cinnabar, ivory, ink = '11776f','44d6ac','c03825','ffe4a0','33182b'


def chest():
    box('872720',0,0,0,.53,.42,.3)
    for i in range(5):
        box('bf4326' if i%2 else 'a73724',0,-.17+i*.084,.15,.525,.073,.018)
    for y in [-.19,.09,.19]:
        box(gold,0,y,0,.55,.033,.33)
    for side in [-1,1]:
        box(dark,.172*side,0,0,.054,.449,.34)
        for y in [-.14,.14]:
            oval(ivory,.172*side,y,.177,.015,.015,.01,6)
    box(gold,0,.04,.18,.115,.115,.042,pi/4)
    box(jade,0,.04,.207,.064,.064,.022,pi/4)


def mask():
    oval(jade,0,0,0,.238,.255,.115,16)
    oval(mint,0,-.06,.039,.19,.169,.103,12)
    oval(ink,0,-.135,.121,.137,.064,.031)
    for s in [-1,1]:
        box(gold,s*.236,.066,0,.075,.216,.062,-s*.54)
        box(cinnabar,s*.24,.06,.035,.034,.144,.012,-s*.54)
        for color,w,h,z in [(ink,.092,.057,.105),(ivory,.075,.04,.126),(ink,.026,.034,.144)]:
            oval(color,s*.1,.024,z,w,h,.018,10,s*.27)
        box(gold,s*.098,.099,.108,.18,.029,.035,s*.29)
        lathe(ivory,s*.093,-.159,.148,[(0,.025),(.074,.006)],7)
        lathe(gold,s*.195,-.224,.035,[(0,.01),(.052,.031),(.123,.016)],7)
    oval(gold,0,-.046,.151,.044,.052,.03)
    for i in range(4):
        lathe(gold if i%2==0 else cinnabar,0,.16+.045*i,0,[(0,.215-i*.044),(.049,.18-i*.044)],12)
    lathe(ivory,0,.34,0,[(0,.064),(.108,.004)],8)
    box(mint,0,.194,.205,.064,.064,.025,pi/4)


def piece(shape,x,y,z,scale,reverse=False):
    first=len(verts)
    shape()
    sign=-1 if reverse else 1
    for i in range(first,len(verts)):
        a,b,c,u,v,w,*rest=verts[i]
        verts[i]=(x+sign*a*scale,y+b*scale,z+sign*c*scale,sign*u,v,sign*w,*rest)


def models():
    for shape,name in [(chest,'padauk-chest'),(mask,'spirit-mask')]:
        harness()
        box(dark,0,1.36,-.263,.29,.26,.115)
        piece(shape,0,1.337,-.38,1,True)
        save(name)
    for festival in [False,True]:
        dye=cinnabar if festival else jade
        for s in [-1,1]:
            for z in [-.42,.42]:
                box(dark,s*1.04,.42,z,.144,.88,.144)
                box(gold,s*1.04,.17,z,.156,.061,.156)
            box(wood,s*1.07,1.28,-.43,.107,1.8,.12)
            lamp(s*1.07,1.92,-.42,.78)
        for i in range(6):
            box(rim if i%2 else wood,0,.85,(i-2.5)*.198,2.52,.118,.194)
        box(dye,0,.6,.51,1.82,.5,.04)
        for y in [.4,.8]:
            box(gold,0,y,.534,1.84,.045,.02)
        for i in range(-4,5):
            box(ivory if i%2 else gold,.19*i,.6,.55,.118,.118,.025,pi/4)
        if festival:
            box(dark,0,1.34,0,.095,.85,.095)
            piece(mask,0,1.52,.08,1.74)
            for s in [-1,1]:
                lathe('733641',s*.82,.92,.16,[(0,.135),(.4,.135),(.47,.092)])
                for y in [1.,1.26,1.37]:
                    lathe(gold,s*.82,y,.16,[(0,.144),(.035,.144)])
        else:
            piece(chest,.34,1.26,0,1.52)
            for z in [-.27,.19]:
                for y,r,c in [(0,.17,dark),(.047,.14,'b7dfec'),(.31,.17,rim)]:
                    lathe(c,-.65,.92+y,z,[(0,r),(.26 if y==.047 else .05,r)])
                for i in range(5):
                    lathe('f4fcff',-.65,1.+i*.05,z,[(0,.145),(.019,.145)])
        save('festival-bench' if festival else 'inlay-bench')


def icons():
    for key in ['silver-thread','teak-relief','padauk-chest','ironwood-loom','agarwood-case','spirit-mask']:
        image=Image.new('RGBA',(48,48))
        d=ImageDraw.Draw(image)
        def poly(c,*pts):
            d.polygon(pts,'#'+c,'#'+ink,width=2)
        def rect(c,x,y,w,h):
            d.rectangle((x,y,x+w,y+h),'#'+c,'#'+ink,width=2)
        def oval2(c,x,y,w,h):
            d.ellipse((x-w,y-h,x+w,y+h),'#'+c,'#'+ink,width=2)
        if key=='silver-thread':
            oval2(wood,23,37,17,7)
            rect('78a2c6',10,11,26,25)
            for i in range(5):
                d.line((12,17+4*i,34,13+4*i),'#e1faff',2)
            oval2(rim,23,10,17,7)
            oval2(dark,23,9,6,3)
            d.line((23,36,39,42,45,38),'#d0edff',2)
        elif key=='teak-relief':
            rect(wood,4,5,39,38)
            rect('773a1c',8,9,31,30)
            for x,y in [(12,19),(36,19),(24,10)]:
                poly(gold,(24,36),(x-6,y+5),(x,y),(x+6,y+5))
            d.line((13,36,35,36),'#ffce67',2)
        elif key=='padauk-chest':
            rect(cinnabar,4,15,39,26)
            poly('ff8841',(4,17),(10,8),(39,8),(43,17))
            rect(gold,4,21,39,4)
            for x in [9,34]:
                rect(rim,x,12,5,28)
            poly(gold,(24,17),(31,25),(24,32),(17,25))
            oval2(jade,24,24,2,2)
        elif key=='ironwood-loom':
            for x in [5,36]:
                rect(wood,x,4,6,39)
            for x in range(13,36,4):
                d.line((x,8,x,39),'#ffde87',2)
            rect(jade,12,20,23,18)
            for y in [24,31]:
                d.line((14,y,34,y),'#85ffba',2)
            for y in [6,35]:
                rect(rim,3,y,41,6)
        elif key=='agarwood-case':
            oval2(dark,24,36,14,7)
            rect('94414b',10,9,28,27)
            for y in [12,30]:
                rect(gold,10,y,28,4)
            oval2(rim,24,10,14,6)
            oval2(gold,24,6,4,3)
            poly(ivory,(24,16),(30,22),(24,29),(18,22))
        else:
            poly(jade,(4,15),(24,20),(44,15),(38,36),(24,46),(10,36))
            poly(gold,(9,19),(14,9),(20,9),(24,1),(29,9),(34,9),(39,19))
            oval2(mint,24,14,4,4)
            for x in [16,32]:
                oval2(ivory,x,25,6,4)
                oval2(ink,x,25,2,2)
            oval2(cinnabar,24,36,10,5)
            for x in [18,30]:
                d.polygon([(x-2,34),(x+2,34),(x,40)],'#fff4bf')
        image.save(OUT.parent/'ui'/(key+'.png'))


def build(prefabs,objects,dot,tup):
    models()
    icons()
    for model in ['inlay-bench','festival-bench']:
        prefabs.append(f'(id: "{model}", model: Some("models/{model}.glb"), pick_size: Some((2.5,2.25,1.2)), lamps: [(kind: Flame, position: (-1.07,2.09,-0.42), size: 0.38, lumens: 9500.), (kind: Flame, position: (1.07,2.09,-0.42), size: 0.38, lumens: 9500.)], parts: []),')
    def station(key,name,model,x,z,yaw,radius,actions,hint):
        alternatives=', '.join(f'"{a}"' for a in actions[1:])
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{model}", position: {tup(x,0,z)}, yaw: {yaw}, collision_radius: {radius}, interaction: Some("{actions[0]}"), alternatives: [{alternatives}], examine: Some("{hint}")),')
        dot(x,z,1.6,'ffdc57')
    station('grove_inlay','Inlay Bench','inlay-bench',-276,-380,2.8,1.16,
            ['make_silver_thread','make_teak_relief','make_padauk_chest','borrow_work_hammer'],
            'Silver spools and a finished padauk chest. Borrow a workshop hammer here.')
    station('grove_festival','Festival Bench','festival-bench',-272,-380,-2.8,1.16,
            ['make_ironwood_loom','make_agarwood_case','make_spirit_mask','borrow_work_hammer'],
            'A green mask with ivory tusks watches over the bench.')
    station('grove_collector','Lamphun Collector','merchant',-274,-382,3.14,.5,
            ['trade_carvings'],'The collector trades in silver thread and finished work from both benches.')
