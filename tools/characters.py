"""Build interchangeable character meshes around shoulder, hip and knee pivots."""
from math import pi, sin, cos
from geometry import box, lathe, face, save, gold

hair, skin, linen, red = '231b22', 'b97045', 'f3dcaf', 'bf3926'

def form(color, sections, sides=10):
    """Join elliptical cross sections with flat facets, facing local +Z."""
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

def head(vendor):
    band(skin,1.63,.121,.125,.23)
    form(skin,[(1.76,.112,.115,.054),(1.84,.188,.173,.034),
               (2.03,.218,.205,.016),(2.16,.181,.182,0)])
    for s in [-1,1]:
        box(skin,s*.207,1.935,.012,.057,.104,.063)
        box(hair,s*.079,1.968,.211,.033,.045,.017)
        box(hair,s*.082,2.017,.213,.074,.014,.017,s*.13)
        if vendor:
            box(gold,s*.212,1.875,.02,.032,.072,.026)
    box('873f2e',0,1.849,.202,.069,.012,.014)
    box('c17d51',0,1.921,.222,.035,.057,.046)
    form(hair,[(2.04,.232,.223,.003),(2.154,.235,.219,-.013),
               (2.229,.157,.181,-.025),(2.252,.075,.083,-.04)])
    box(hair,0,2.012,-.131,.338,.236,.175)
    if vendor:
        lathe(hair,0,2.17,-.185,[(-.09,.098),(.05,.146),(.147,.088)])
        box(gold,0,2.228,-.19,.419,.023,.024,.23)
    else:
        band(red,2.046,.242,.231,.053)
        band(gold,2.065,.244,.233,.009)
        for s in [-1,1]:
            box(red,s*.088,1.958,-.236,.056,.316,.041,s*.45)

def body(vendor, name=None, dye=None):
    cloth=dye or ('236664' if vendor else '263960')
    form(cloth,[(.978,.249,.175,0),(1.193,.224,.165,0),(1.5,.305,.204,.01),
                (1.616,.327,.175,0),(1.701,.15,.141,0)])
    for s in [-1,1]:
        box('d9b16c',s*.07,1.606,.183,.036,.23,.025,-s*.64)
    band(red if not vendor else '66283c',1.054,.269,.194,.121)
    for y in [1.061,1.149]:
        band(gold,y,.272,.198,.017)
    box(gold,0,1.112,.192,.127,.09,.032)
    box(red if not vendor else '66283c',.187,1.0,.158,.118,.344,.047,.14)
    if vendor:
        form('80344a',[(.187,.309,.225,0),(.65,.273,.2,0),(1.08,.259,.184,0)])
        for y in [.205,.251,.366]:
            band(gold,y,.315,.227,.02)
    head(vendor)
    if name in ('fisher','merchant','porter','florist'):
        lathe('956537',0,2.115,0,[(0,.47),(.04,.49)],12)
        lathe('e4b467',0,2.155,0,[(0,.49),(.29,.08)],12)
    if name=='porter':
        for s in [-1,1]:
            box('915431',s*.14,1.42,.174,.049,.53,.065,s*.1)
        lathe('ac7139',0,.92,-.37,[(0,.22),(.56,.34),(.62,.34)],12)
        for i in range(6):
            lathe('e3aa58',0,.93+i*.105,-.37,[(0,.24+i*.021),(.04,.25+i*.021)],12)
        lathe('553325',0,1.541,-.37,[(0,.29),(.01,.29)],12)
    save(name or ('mae' if vendor else 'wayfarer'))

    form(cloth,[(-.24,.107,.116,0),(-.065,.122,.122,0),(.048,.103,.104,0),(.089,.06,.068,0)])
    band(gold,-.23,.113,.12,.026)
    form(skin,[(-.637,.063,.064,.062),(-.386,.091,.088,0),(-.202,.085,.092,0)])
    for i in range(5):
        lathe(linen if not vendor else gold,0,-.579+i*.035,.052-i*.008,[(0,.078+i*.004),(.032,.08+i*.004)])
    lathe(skin,0,-.65,.075,[(-.092,.052),(-.028,.082),(.062,.064)],8)
    save(name+'-arm' if name else ('silk-sleeve' if vendor else 'wrapped-arm'))

for vendor in [False,True]:
    body(vendor)
form('433555',[(-.51,.092,.1,0),(-.285,.144,.158,0),(-.08,.157,.17,0),(.077,.112,.111,0)])
band('ad412b',-.351,.143,.161,.064)
band(gold,-.356,.145,.164,.018)
save('trousers')
form(skin,[(-.47,.064,.075,0),(-.254,.089,.104,-.019),(-.137,.102,.109,-.023),(.028,.085,.092,0)])
for i in range(4):
    band(linen,-.435+.034*i,.087,.101,.031)
box('543024',0,-.48,.052,.164,.086,.306)
box('342126',0,-.521,.052,.17,.031,.31)
box('a66535',0,-.438,.091,.17,.036,.083)
save('sandals')

body(False,'fisher','bd572c')
body(True,'merchant','85629a')

body(False,'porter','2d8275')
body(True,'florist','c24145')

body(False,'trainer','a12a26')
body(False,'apprentice','52874b')
