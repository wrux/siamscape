"""Build interchangeable character meshes with local neck, elbow, hip, knee and ankle pivots."""
from math import pi, sin, cos
from geometry import box, lathe, face, save, gold, verts

hair, skin, linen, red = '231b22', 'b97045', 'f3dcaf', 'bf3926'

def save_joint(name, pivot_y):
    for i,(x,y,z,*rest) in enumerate(verts):
        verts[i]=(x,y-pivot_y,z,*rest)
    save(name)

def form(color, sections, sides=10):
    """Join elliptical cross sections with shaded facets, facing local +Z."""
    last=None
    for y,w,d,z in sections:
        ring=[(w*sin((i+.5)*2*pi/sides), y, z+d*cos((i+.5)*2*pi/sides)) for i in range(sides)]
        for i in range(sides):
            if last:
                face(color,last[i-1],last[i],ring[i],ring[i-1])
            else:
                face(color,(0,y,z),ring[i],ring[i-1])
        last=ring
    for i in range(sides):
        face(color,(0,y,z),ring[i-1],ring[i])

def band(color,y,w,d,h):
    form(color,[(y,w,d,0),(y+h,w,d,0)])

def oval(color,x,y,z,w,h,d,sides=10,tilt=0):
    # Ellipsoids, tilted in the image plane for locks of hair and eyebrows.
    start=len(verts)
    form(color,[(h*sin(a),w*cos(a),d*cos(a),0)
                for a in (-1.53,-.81,-.37,.15,.72,1.53)],sides)
    for i in range(start,len(verts)):
        u,v,t,a,b,c,*col=verts[i]
        verts[i]=(x+u*cos(tilt)-v*sin(tilt),y+u*sin(tilt)+v*cos(tilt),z+t,
                  a*cos(tilt)-b*sin(tilt),a*sin(tilt)+b*cos(tilt),c,*col)

def head(vendor,name):
    band(skin,1.62,.105,.106,.24)
    # Chin, jaw, cheeks, temples and crown.
    form(skin,[(1.744,.067,.087,.066),(1.78,.119,.146,.033),
               (1.865,.158,.168,.024),(1.928,.183,.186,.014),
               (2.007,.184,.182,.009),(2.085,.175,.176,.004),
               (2.162,.135,.142,-.008),(2.196,.073,.081,-.01)],16)
    for s in [-1,1]:
        oval(skin,s*.18,1.915,.005,.031,.058,.039,8,-s*.26)
        oval('a45539',s*.198,1.915,.024,.012,.036,.018,6)
        oval('603529',s*.073,1.939,.185,.043,.017,.009,8,s*.08)
        oval('e3bc93',s*.073,1.936,.191,.036,.012,.009,8,s*.08)
        oval('241622',s*.071,1.937,.198,.018,.018,.012,8)
        oval('fff3d2',s*.069-.005,1.944,.209,.004,.004,.003,6)
        oval(hair,s*.076,1.977,.183,.054,.011,.009,8,s*.13)
        if vendor:
            oval(gold,s*.194,1.842,.013,.019,.047,.023,8)
            oval('1a8075',s*.194,1.826,.028,.013,.022,.012,6)
    oval('883e30',0,1.821,.181,.046,.009,.01)
    oval('da8158',0,1.812,.179,.032,.006,.009)
    form('c17b50',[(1.861,.021,.016,.193),(1.876,.034,.028,.203),
                   (1.9,.022,.027,.206),(1.968,.014,.013,.186)],8)
    # Swept crown with lower hairline at the nape.
    for i in range(20):
        def lock(k,t):
            a=k*pi/10
            base=1.965+.072*cos(a)
            # Keep the crown above the broadest part of the skull even at
            # the back, where the hairline starts below the ears.
            h=base+(2.237-base)*sin(t)
            radius=(1-(max(0,h-2.083)/.154)**2)**.5 if h<2.237 else 0.
            radius*=1.-.32*max(0.,(1.992-h)/.099)**2
            return (.204*radius*sin(a),h,-.01+.216*radius*cos(a))
        for t,u in [(0,.15),(.15,.3),(.3,.51),(.51,.78),(.78,1.05),(1.05,1.33),(1.33,pi/2)]:
            face(hair,lock(i,t),lock(i+1,t),lock(i+1,u),lock(i,u))
    for s in (-1,1):
        oval(hair,.162*s,2.013,.085,.036,.078,.037,8,-s*.25)
    if vendor:
        oval(hair,0,2.191,-.159,.138,.121,.129,12)
        box(gold,0,2.218,-.173,.392,.015,.017,.24)
        for j in range(5):
            oval('fff0bb',.16+.042*cos(1.257*j),2.24+.042*sin(1.257*j),-.112,.03,.029,.028,6)
        oval(gold,.16,2.24,-.084,.023,.023,.018,6)
    elif name=='river':
        oval(hair,0,2.238,-.09,.115,.105,.12,14)
        band('173566',2.028,.218,.235,.101)
        for y in [2.036,2.105]:
            band(gold,y,.221,.237,.012)
        for j in range(-3,4):
            a=j*.32
            box('65e6d6',.226*sin(a),2.078,.242*cos(a),.028,.028,.018,pi/4)
        oval(gold,0,2.077,.253,.039,.044,.014)
        oval('197d9c',0,2.077,.265,.026,.03,.009)
    elif name=='marigold':
        oval(hair,0,2.275,-.045,.122,.109,.115,14)
        lathe(gold,0,2.212,-.045,[(0,.114),(.043,.114)],16)
        for j in range(9):
            a=j*2*pi/9
            oval('ff9a27',.12*cos(a),2.247,-.045+.12*sin(a),.041,.044,.041,7)
    elif name in ('trainer','apprentice'):
        for j in range(-2,3):
            oval('42303a' if name=='trainer' else hair,j*.058,2.115,.124,.058,.104,.075,8,-.46)
        if name=='trainer':
            for s in [-1,1]:
                oval('443134',s*.032,1.846,.184,.047,.014,.015,8,-s*.27)
    else:
        oval(hair,0,2.122,.044,.197,.13,.173,16)
        for i in range(3):
            oval(['2b2028','34232a','2e2028'][i],-.064+i*.068,2.134+.014*i,.12-i*.009,.068,.113,.083,10,-.94)
        form(red,[(2.022,.215,.23,-.01),(2.077,.215,.23,-.01)],20)
        form('ffbd4d',[(2.041,.218,.233,-.01),(2.051,.218,.233,-.01)],20)
        oval(red,-.062,2.046,-.231,.054,.045,.053,8)
        for s in [-1,1]:
            box(red,-.062+s*.059,1.94,-.239,.048,.253,.027,s*.45)

def woven_hat():
    lathe('956537',0,2.115,0,[(0,.47),(.04,.49)],12)
    lathe('e4b467',0,2.155,0,[(0,.49),(.047,.41),(.268,.09),(.29,.035)],24)
    for i in range(5):
        lathe('b78242',0,2.169+.05*i,0,[(0,.475-i*.074),(.012,.46-i*.074)],24)

def shoulder_cloth(river=False):
    # One continuous folded sash from the hip over the left shoulder and down the back.
    curve=[(-.13,1.14,.198),(-.081,1.31,.208),(.069,1.54,.239),
           (.16,1.65,.171),(.18,1.702,.043),(.18,1.69,-.102),
           (.172,1.572,-.216),(.138,1.13,-.226),(.168,.84,-.263),(.12,.67,-.281)]
    stripes=[(-1,-.86,gold),(-.86,-.72,'ffb841'),(-.72,-.5,'982030'),
             (-.5,.18,'bf2435'),(.18,.72,'d93439'),(.72,.86,'ffb841'),(.86,1,gold)]
    if river:
        stripes=[(-1,-.88,gold),(-.88,-.73,'80ecdc'),(-.73,-.47,'116e91'),
                 (-.47,.47,'122965'),(.47,.73,'116e91'),(.73,.88,'80ecdc'),(.88,1,gold)]
    def edge(p,t):
        x,y,z=p
        return (x+.087*t,y,z+.009*abs(t))
    for a,b in zip(curve,curve[1:]):
        for l,r,col in stripes:
            panel=[edge(a,l),edge(a,r),edge(b,r),edge(b,l)]
            face(col,*panel)
            face(col,*reversed(panel))
    for i in range(-3,4):
        box(gold,.12+.024*i,.635,-.28,.011,.082,.012)
    oval(gold,.115,1.599,.221,.052,.058,.023)
    oval('47bda7',.115,1.599,.245,.031,.034,.012)

def body(vendor, name=None, dye=None):
    cloth=dye or ('1e746c' if vendor else '254978')
    sash='862b43' if vendor else 'c22c21'
    sash={'river':'174c90','lotus':'59294d','jade':'ffc44a','marigold':'992431'}.get(name,sash)
    # Tapered waist and fuller chest with soft shoulder seams.
    form(cloth,[(.992,.235,.166,0),(1.128,.217,.148,0),(1.2,.245,.173,0),
                (1.245,.231,.158,0),(1.43,.28,.178,.007),(1.529,.308,.191,.01),
                (1.608,.316,.163,0),(1.653,.24,.145,0),(1.702,.113,.116,0)],16)
    # Crossed lapels with fine piping follow the convex chest.
    for s in [-1,1]:
        path=[(.105*s,1.684,.109),(.074*s,1.61,.17),(.034*s,1.562,.201),(0,1.516,.209)]
        if s==1:
            path.extend([(-.111,1.369,.176),(-.157,1.24,.142),(-.182,1.162,.14)])
        for a,b in zip(path,path[1:]):
            for w,z,col in [(.045,.004,'132743' if not vendor else '184448'),(.027,.009,'e8b45d'),(.013,.012,'a4592b')]:
                def edge(point,d):
                    x,y,t=point
                    return (x+w*d,y,t+z+.006*s)
                face(col,edge(a,-1),edge(b,-1),edge(b,1),edge(a,1))
    form(sash,[(1.033,.251,.189,0),(1.067,.265,.193,0),(1.126,.25,.185,0),(1.174,.25,.18,0)],16)
    for y,w,d in [(1.048,.262,.194),(1.144,.256,.187)]:
        band(gold,y,w,d,.012)
    for w,z,col in [(.092,.196,gold),(.066,.205,'71342b'),(.042,.214,'37ac99')]:
        box(col,0,1.11,z,w,w,.014,pi/4)
    for j in range(2):
        length=.31+j*.105
        box(sash,.169+j*.04,1.119-length/2,.177-j*.03,.109,length,.038,.19+j*.18)
        for n in [0,.024]:
            box(gold,.192+j*.084,1.154-length+n,.198-j*.03,.101,.012,.01,.19+j*.18)
    if vendor:
        form('50215c' if name=='lotus' else '80344a',[(.184,.337,.261,0),(.392,.31,.243,0),(.72,.291,.218,0),(1.066,.252,.184,0)],18)
        for y,w,d in [(.202,.345,.27),(.245,.34,.265),(.365,.327,.253)]:
            band(gold,y,w,d,.015)
        for i in range(-3,4):
            a=i*.32
            box('f5b556',.322*sin(a),.311,.255*cos(a),.047,.047,.025,pi/4)
    if name=='lotus':
        for i in range(18):
            a=(i+.5)*pi/9
            oval('f58284',.321*sin(a),.46,.249*cos(a),.034,.064,.033,6)
            oval('ffc051',.317*sin(a),.561,.243*cos(a),.021,.027,.02,6)
        band('e95176',.264,.337,.262,.022)
    if name in ('marigold','river'):
        shoulder_cloth(name=='river')
    if name=='porter':
        for s in [-1,1]:
            box('915431',s*.14,1.42,.174,.049,.53,.065,s*.1)
        lathe('ac7139',0,.92,-.37,[(0,.22),(.56,.34),(.62,.34)],12)
        for i in range(6):
            lathe('e3aa58',0,.93+i*.105,-.37,[(0,.24+i*.021),(.04,.25+i*.021)],12)
        lathe('553325',0,1.541,-.37,[(0,.29),(.01,.29)],12)
    base=name or ('mae' if vendor else 'wayfarer')
    if name in ('lotus','jade','marigold','river'):
        base='outfit-'+name
    save(base)
    head(vendor,name)
    if name in ('fisher','merchant','porter','florist','jade'):
        woven_hat()
        if name=='jade':
            lathe('106453',0,2.19,0,[(0,.44),(.046,.382)],24)
            lathe(gold,0,2.196,0,[(0,.442),(.011,.429)],24)
    save_joint(base+'-head',1.69)
    form(cloth,[(-.24,.107,.116,0),(-.065,.122,.122,0),(.048,.103,.104,0),(.089,.06,.068,0)])
    band(gold,-.23,.113,.12,.026)
    form(skin,[(-.398,.052,.052,0),(-.349,.084,.083,0),(-.282,.098,.1,0),(-.202,.093,.098,0)],12)
    if not vendor:
        band('a93221',-.247,.112,.123,.018)
    save(base+'-arm' if name else ('silk-sleeve' if vendor else 'wrapped-arm'))

def forearm(vendor):
    form(skin,[(-.637,.059,.062,.039),(-.437,.082,.084,.01),(-.386,.084,.081,0),
               (-.344,.082,.081,0),(-.298,.053,.051,0)],12)
    for i in range(5):
        lathe(linen if not vendor else gold,0,-.579+i*.035,.028-i*.004,[(0,.078+i*.004),(.032,.08+i*.004)])
    oval(skin,0,-.669,.049,.064,.092,.082,10)
    oval(skin,0,-.654,.108,.052,.047,.04,8)
    save_joint('gold-cuff' if vendor else 'cotton-wrap',-.345)

def outfits():
    body(False,'river','ffecbc')
    body(True,'lotus','ef5874')
    body(False,'jade','158875')
    body(False,'marigold','ffab28')

if __name__ == '__main__':
    outfits()
    for vendor in [False,True]:
        body(vendor)
        forearm(vendor)
    form('433555',[(-.51,.092,.1,0),(-.285,.144,.158,0),(-.08,.157,.17,0),(.077,.112,.111,0)])
    band('ad412b',-.351,.143,.161,.064)
    band(gold,-.356,.145,.164,.018)
    save('trousers')
    form('552939',[(-.516,.07,.069,0),(-.22,.078,.081,0),(.02,.075,.082,0)],8)
    save('lining')
    form(skin,[(-.47,.064,.075,0),(-.254,.089,.104,-.019),(-.137,.102,.109,-.023),(.028,.085,.092,0)])
    for i in range(4):
        band(linen,-.435+.034*i,.087,.101,.031)
    save('calf')
    form('43262a',[(-.538,.077,.147,.052),(-.513,.09,.162,.055),(-.489,.088,.159,.055)],14)
    oval(skin,0,-.464,.051,.083,.049,.151)
    oval('99512e',0,-.456,.079,.086,.058,.057)
    oval(gold,0,-.402,.079,.023,.009,.021,8)
    save_joint('sandals',-.44)

    body(False,'fisher','bd572c')
    body(True,'merchant','85629a')

    body(False,'porter','2d8275')
    body(True,'florist','c24145')

    body(False,'trainer','a12a26')
    body(False,'apprentice','52874b')
