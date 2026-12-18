"""A basket maker's shelter on the field path north of Thuriang Kilns."""
from math import cos, sin, pi, hypot, atan2
from random import Random
from geometry import box, face, lamp, lathe, lower, dark, wood
from forest import limb
from terrain import blades

X,Z=-96,-325.5


def shelter(register):
    rng=Random(194)
    # Open to the paddies on the west. Split bamboo deck, cross-braced posts.
    for s in (-1,1):
        for x in (-1.54,1.54):
            z=s*2.2
            lathe(dark,x,0,z,[(-.12,.155),(.69,.136),(3.18,.1)])
            for y in (.58,2.81):
                lathe('d5a05a',x,y,z,[(0,.15),(.12,.15)])
            limb((x,2.1,z),(x*.42,3.02,z),.064,.064,wood,5)
            limb((x,2.1,z),(x,3,z*.55),.069,.069,wood,5)
        box(wood,0,.55,s*2.2,3.9,.22,.19)
        box(dark,0,3,s*2.2,4.13,.19,.19)
        box(wood,0,3.83,s*2.2,.16,1.78,.16)
        for y in (1.03,1.44):
            box('b57f3f',0,y,s*2.2,3.22,.077,.086)
        for i in range(18):
            box('946132',i*.17-1.44,1.21,s*2.2,.067,.45,.062)
        for i in range(8):
            box('995c2c',s*(i+.5)*.23,.69,0,.217,.12,5.04)
    for i in range(3):
        box(wood,-2.22+i*.17,.11+.218*i,0,.36,.19,1.48)
    # Woven windbreak, with a narrow indigo border.
    for i in range(18):
        for j in range(8):
            box(('ae7436' if (i+j)%2 else 'dbab5a') if j!=1 else '36595c',
                1.56,.89+j*.219,(i-8.5)*.242,.09,.223,.244)
    box(dark,0,4.71,0,.21,.19,6.45)
    for s in (-1,1):
        for i in range(6):
            for j in range(26):
                z=(j-12.5)*.228
                a=i*.39
                b=a+.48+rng.uniform(-.035,.09)
                def straw(t,w,y=0):
                    return (s*t,4.96-.79*t-.021*i+y,z+w)
                c=rng.choice(['c78739','ce9843','bb803e','deae53','bd8845'])
                points=[straw(a,-.114),straw(a,.114),straw(b,.114),straw(b,-.114)]
                face(c,*(points if s==1 else points[::-1]))
                face('76502a',*(points[::-1] if s==1 else points))
                edge=[straw(b,-.114),straw(b,.114),straw(b,.114,-.082),straw(b,-.114,-.082)]
                face('966334',*(edge[::-1] if s==1 else edge))
                # Loose ends overhang the next course of thatch.
                for k in range(3):
                    w=k*.075-.08
                    tail=b+rng.uniform(.03,.145)
                    face(rng.choice(['dfb767','a86b2e','e2b85e']),
                         straw(b-.35,w,.018),straw(b,w+.034,.018),straw(tail,w,-.053))
                if i==5:
                    for n in range(3):
                        w=n*.08-.08
                        limb(straw(b-.1,w),straw(b+.11,w,-rng.uniform(.06,.19)),.018,.012,c,3)
        for z in (-2.92,2.92):
            limb((0,4.87,z),(s*2.57,2.7,z),.091,.061,dark)
        limb((0,4.96,s*2.5),(0,5.3,s*3.32),.092,.05,wood)
    for i in range(25):
        box('af7536',0,4.98,(i-12)*.245,.41,.17,.22)
    # A rolled mat and two earthenware water jars sit under the eaves.
    for i in range(18):
        box('af3531' if i%6<2 else 'd6a646',.06,.77,-1.84+i*.09,2.3,.038,.088)
    for i in range(2):
        lathe(['884b30','c17544'][i],.84-i*.71,.75,1.59,
              [(0,.21),(.16,.32),(.46,.31),(.63,.17),(.69,.22),(.74,.22)],11)
    lamp(-1.88,2.34,1.58,.87)
    lower('field-shelter',1.55,'(0.,0.,0.,3.6,3.,4.9),(0.,2.6,0.,5.1,2.6,6.)',register,
          'lamps: [(kind: Paper, position: (-1.88,2.34,1.58), size: 0.67, lumens: 24000.)], ')


def straw_stack(register):
    rng=Random(772)
    lathe(dark,0,0,0,[(-.05,.07),(3.08,.05)])
    for i in range(7):
        y=.35*i
        r=1.48-.065*i-.014*i*i
        lathe('b27f32',0,y,0,[(-.07,r*.93),(.27,r*.89),(.57,r*.67)],15)
        for j in range(34):
            a=j*2*pi/34+i*.12
            def p(t,d,h):
                return (t*cos(a+d),y+h,t*sin(a+d))
            c=rng.choice(['c6953a','ae7330','e2b04e','d5a346'])
            reach=r+rng.uniform(-.06,.13)
            face(c,p(.74*r,-.13,.56),p(.74*r,.13,.56),
                 p(reach,.13,.02),p(reach,-.13,rng.uniform(-.08,.06)))
            for k in range(4):
                a0=.05*k-.085
                face(rng.choice(['d8a44b','eece7d','b37a2d']),
                     p(.77*r,a0,.57),p(reach+.025,a0+.05,.06),
                     p(reach+.045,a0-.02,-rng.uniform(.02,.15)))
    for i in range(31):
        a=i*2.4
        blades(rng,1.52*cos(a),-.067,1.52*sin(a),rng.uniform(.21,.44),
               ['9ca138','b5913a','8c933f'])
    lower('field-straw',1.25,'(0.,0.,0.,3.2,2.8,3.2)',register)


def lane(register,detail):
    rng=Random(303)
    for i in range(78):
        x=-28.85+.33*i
        box(rng.choice(['bc8a54','aa7446','be8748','cd9c61']),x,-.025,0,.312,.117,
            rng.uniform(.85,.98),roll=rng.uniform(-.028,.028))
        if i%4==0:
            for s in (-1,1):
                lathe(dark,x,0,s*.41,[(-.08,.052),(.068,.048)],5)
    detail.rect(-125,Z-.5,-99,Z+.5,'b87b4e')
    # Dirt lane to the eastern clay bed. Keep the top below the character's soles.
    points=[(-101,Z),(-100,-321),(-95,-318),(-94,-312),(-94,-306),(-89,-304),(-89,-292)]
    detail.draw.line([detail.xy(*p) for p in points],'#c59960',width=4)
    previous=None
    for (x,z),(u,v) in zip(points,points[1:]):
        length=hypot(u-x,v-z)
        a=atan2(v-z,u-x)
        count=round(length*2)
        for i in range(0 if previous is None else 1,count+1):
            t=i/count
            m,n=x+(u-x)*t,z+(v-z)*t
            row=[(m-X-s*sin(a),-.035,n-Z+s*cos(a)) for s in
                 (-rng.uniform(1.,1.3),-.73,.73,rng.uniform(1.,1.3))]
            if previous:
                for k in range(3):
                    face(rng.choice(['bd995f','c39e61']) if k==1 else 'a49052',
                         previous[k],previous[k+1],row[k+1],row[k])
            previous=row
            if rng.random()<.64:
                s=rng.choice((-1,1))
                blades(rng,m-X-s*1.23*sin(a),-.067,n-Z+s*1.23*cos(a),.42,['768638','a8aa48','738539'])
    register('field-lane')


def build(objects,districts,groups,register,place,detail,tup):
    shelter(register)
    straw_stack(register)
    lane(register,detail)
    place('field-lane',X,Z)
    place('field-shelter',X,Z,2.53)
    detail.rect(X-2,Z-3,X+2,Z+3,'985235')
    for x,z in [(-103,-330),(-100.1,-332),(-91,-319)]:
        place('field-straw',x,z,1.47)
        detail.rect(x-1.4,z-1.4,x+1.4,z+1.4,'ddaa4c')
    for x,z,k in [(-92,-329,'palm'),(-90,-327,'small_palm'),(-95,-334,'banana-clump'),
                  (-88,-314,'tree'),(-85,-321,'palm'),(-81,-319,'tree'),(-82,-315,'banana-clump'),
                  (-104,-335,'tree'),(-110,-338,'palm'),(-91,-332,'banana-clump')]:
        place(k,x,z,.78,x*.72)
        detail.dot(x,z,2.5,'415d38')
    for i,(x,z) in enumerate([(-105,-321),(-102.4,-318.4),(-109,-317)]):
        objects.append(f'(id: "field_cane_{i}", name: "Bamboo", prefab: "bamboo", position: {tup(x,0,z)}, yaw: {i*1.8}, collision_radius: 0.79, interaction: Some("cut_bamboo"), alternatives: ["borrow_hatchet"], examine: Some("The split stems make sturdy baskets for the potters.")),')
        detail.dot(x,z,1.8,'53803c')
    groups.append('["field_cane_0","field_cane_1","field_cane_2"],')
    objects.append('(id: "field_weaver", name: "Field Weaving Table", prefab: "weaving_table", position: (-99.7,0.,-323.3), yaw: -1.57, collision_radius: 1.1, interaction: Some("weave_basket"), alternatives: ["pair_baskets"], examine: Some("Pim buys baskets at the kilns. Follow the dirt path south.")),')
    detail.dot(-99.7,-323.3,1.3,'ffce44')
    districts.insert(0,'(id: "straw_lane", name: "Straw Lane", bounds: (-109.5,-336.,-84.,-314.2), entry: (-101.,-325.5)),')
