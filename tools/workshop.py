"""Build the shrines, workshop and training props beside Wat Saphan."""
from geometry import box,lathe,save,wood,dark,rim,gold,face
from math import pi,cos,sin

def altar():
    for y,w,h,c in [(0,1.32,.2,'b39772'),(.2,1.19,.16,'ffdb6e'),(.36,1.09,.44,'992f20'),(.8,1.21,.08,gold),(.88,1.26,.12,dark)]:
        box(c,0,y+h/2,0,2*w,h,w*1.28)
    for s in [-1,1]:
        for z in [-.48,.35]:
            lathe('af3020',.89*s,1,z,[(0,.095),(1.73,.09)],8)
            for y in [1.05,1.18,2.56,2.66]:
                lathe(gold,.89*s,y,z,[(0,.13),(.075,.13)],8)
        for k in range(3):
            w=1.45-.23*k
            box(['b02a1a','17685d','b02a1a'][k],s*w/2,3.05+.35*k,0,w*1.13,.13,1.95-.28*k,s*-.49)
            for side in [-1,1]:
                box(gold,s*w/2,3.08+.35*k,side*(.98-.14*k),w*1.17,.096,.09,s*-.49)
                box(gold,s*w,3.21+.4*k-w*.29,side*(.98-.14*k),.09,.44,.102,-s*.34)
        lathe('ffecb3',s*.63,1,.52,[(0,.066),(.6,.066)])
        lathe('fe9734',s*.63,1.6,.52,[(0,.03),(.08,.068),(.25,0)])
    lathe(gold,0,4.,0,[(0,.22),(.27,.16),(.32,.2),(.9,0)],8)
    lathe('2c8174',0,1,.14,[(0,.31),(.14,.43),(.33,.48),(.38,.42)])
    for i in range(12):
        a=i*pi/6
        lathe('f57ca6',.27*cos(a),1.34,.14+.27*sin(a),[(0,.11),(.24,.16),(.56,0)],6)
    lathe(gold,0,1.38,.14,[(0,.21),(.28,.22),(.37,.14)])
    save('lotus-altar')

def table():
    for s in [-1,1]:
        for z in [-.5,.5]:box(dark,s, .52,z,.16,1.03,.16)
    for i in range(8):box([rim,wood][i%2],0,1.,(i-3.5)*.18,2.52,.16,.178)

altar()
table()
for i,c in enumerate(['4a8866','ab4932','cd9b38','52758b']):
    x=-.94+i*.5
    lathe(c,x,1.08,-.4,[(0,.14),(.08,.21),(.35,.22),(.43,.12),(.55,.13)])
    lathe('c89a60',x,1.63,-.4,[(0,.1),(.1,.11)])
lathe('65616a',.49,1.08,.22,[(0,.24),(.32,.4),(.43,.39)])
box('a1a2a6',.59,1.68,.22,.13,.72,.14,-.5)
for i in range(6):
    box(['779343','598941'][i%2],-.81+i*.14,1.12,.28,.145,.05,.5,.07,.14)
save('medicine')
table()
for z in [-.42,.22]:
    box('f8d99d',0,1.095,z,1.18,.03,.51)
    for x in [-.59,.59]:box(gold,x,1.14,z,.12,.12,.62)
    for x in [-.27,0,.27]:box('6e3c38',x,1.12,z,.053,.02,.31)
lathe('2c433c',.89,1.08,.22,[(0,.19),(.25,.18),(.32,.11)])
save('scriptorium')
for spent in (False,True):
    for i in range(6):
        x,z=cos(i*2.4)*.67,sin(i*2.4)*.6
        h=.89+i*.087
        lathe(['776a62','877269','63574c'][i%3],x,0,z,[(-.15,.53),(.39,.66),(.64,.6),(h,.31)],7)
        if spent:
            lathe('443e3b',x,h,z,[(0,.24),(.021,.19)],7)
        else:
            for j in range(3):
                t=i+j*2*pi/3
                lathe(['e7894c','c56332','ecaa58'][j],x+.156*cos(t),h-.04,z+.156*sin(t),
                      [(0,.16),(.133,.136),(.293-j*.057,.042)],5)
    save('spent-ore' if spent else 'ore-rock')
for i in range(5):
    for k in range(12):
        a=(k+i%2*.5)*pi/6
        lathe(['8b4b39','a06145','724336'][(k+i)%3],.68*cos(a),.26*i,.68*sin(a),[(0,.24),(.25,.24)],6)
lathe('fa5e22',0,.1,0,[(0,.52),(1.16,.57)])
for i in range(8):
    lathe(['ffb437','fe6c20'][i%2],.32*cos(i),1.26,.32*sin(i),[(0,.21),(.3+i%3*.14,0)],5)
save('kiln')
box(dark,0,.09,0,.92,.18,.36)
for s in [-1,1]:box(wood,s*.51,.87,0,.14,1.88,.19,-s*.25)
for i,c in enumerate([dark,white:='eee2be','a23528',white,'264661',gold]):
    r=.91-i*.15
    z=i*.032
    for j in range(20):
        a,b=j*pi/10,(j+1)*pi/10
        v=[(0,1.65,z),(r*cos(a),1.65+r*sin(a),z),(r*cos(b),1.65+r*sin(b),z)]
        face(c,*v)
        face(c,*reversed(v))
save('range-target')

# Use a painted marker on the ground when the upright obscures the avatar.
# Keep its centre at the training station, even in the reduced view.
lathe(wood,0,0,0,[(0,.81),(.13,.81),(.18,.755)],20)
for i,c in enumerate([dark,white,'a23528',white,'264661',gold]):
    r=.75-i*.13
    lathe(c,0,.18+i*.012,0,[(0,r),(.012,r-.012)],20)
save('range-target-low')
for j in range(4):
    lathe('273246',0,.21*j,0,[(0,.69-j*.09),(.21,.69-j*.09)],8)
    lathe(gold,0,.2+.21*j,0,[(0,.72-j*.09),(.04,.72-j*.09)],8)
for j in range(6):
    lathe('6bcab4',.45*cos(j),1.33+.18*sin(3*j),.45*sin(j),[(0,.1),(.23,.17),(.5,0)],6)
lathe('447182',0,1.25,0,[(0,0),(.56,.5),(1.2,.08)],8)
for s in [-1,1]:
    box('acfce2',.19*s,1.89,.45,.2,.075,.095,.39*s)
    box(gold,.36*s,2.2,0,.115,.67,.14,-.41*s)
save('river-spirit')

for x in [-1.09,1.09]:
    box(dark,x,1.64,0,.16,3.34,.2)
    box(gold,x,2.87,0,.19,.09,.24)
    box(gold,x,.52,0,.19,.09,.24)
    lathe(gold,x,3.33,0,[(0,.15),(.22,.02)],6)
for j in range(7):
    box([wood,rim][j%2],0,1.03+j*.264,0,2.26,.257,.145)
for s in [-1,1]:
    box(dark,0,2.98,s*.24,2.82,.112,.65,pitch=s*.51)
    box(gold,0,2.83,s*.53,2.88,.056,.078)
    for x,y,h in [(-.51,1.96,1.05),(.44,1.63,1.16)]:
        box('ffe09d',x,y,s*.086,.83,h,.04)
        for j in range(5):
            box('80452c',x-.05,y+.31-j*.112,s*.113,.5-.03*(j%2),.021,.018)
        box('ae311e',x+.2,y-.34,s*.119,.15,.15,.03)
        box(gold,x,y+h*.45,s*.118,.078,.064,.028)
save('temple-notice')

# A woven training mat with a contrasting border and central rosette.
for i in range(30):
    box(['b38755','bc905e','b88351'][i%3],0,.022,(i-14.5)*.18,5.4,.036,.179)
for side in [-1,1]:
    for index,c in enumerate(['6e2b22','dda951','8d3821']):
        n=2.59-.11*index
        box(c,side*n,.045,0,.11,.008,n*2+.11)
        box(c,0,.045,side*n,n*2-.11,.008,.11)
for i,c in enumerate(['6e2b22','ecbf71','923d28','ebbc68']):
    r=1.16-.085*i
    lathe(c,0,.051+.003*i,0,[(0,r),(.002,r)],16)
for i in range(8):
    a=i*pi/4
    points=[(0,.067,0),(.44*cos(a+.33),.067,.44*sin(a+.33)),(.83*cos(a),.067,.83*sin(a)),(.44*cos(a-.33),.067,.44*sin(a-.33))]
    face('863829',*points)
save('training-mat')

# Clay stove, charcoal bed, curved iron wok and a tossed basil stir-fry.
lathe('733524',0,.062,0,[(0,.58),(.1,.67),(.19,.59),(.91,.639),(1,.54)],20)
for k in range(4):
    for i in range(13):
        a=(i+.5*(k%2))*2*pi/13
        if cos(a)>.81 and k<3: continue
        lathe(['a74e2b','be683a','a25431'][(k+i)%3],.562*sin(a),.22+.198*k,.562*cos(a),
              [(0,.146),(.032,.166),(.162,.166),(.193,.147)],8)
for y in (.128,1.003):
    lathe('442a23',0,y,0,[(0,.69),(.086,.72),(.133,.68)],24)
box('351d1c',0,.476,.624,.625,.514,.081)
for i in range(7):
    x=.082*(i-3)
    lathe('ee5a22',x,.245,.67,[(0,.055),(.129,.073),(.31+.089*cos(4*i),0)],7)
    lathe('ffc349',x,.245,.71,[(0,.048),(.08,.045),(.21+.062*cos(4*i),0)],7)
lathe('363339',0,1.069,0,[(0,.271),(.096,.406),(.272,.619),(.43,.71),(.448,.686),(.27,.576),(.178,.415)],24)
for s in (-1,1):
    for i in range(8):
        a=pi*i/8
        box('44383a',s*(.689+.193*sin(a)),1.504+.055*sin(a),.19*cos(a),.063,.067,.09)
for i in range(42):
    a=i*2.4
    r=.077*i**.5
    lathe(['d48126','e9b349','7a942e','c9401a','f6c58d'][i%5],r*cos(a),1.433-.28*r*r,r*sin(a),[(-.055,.065),(0,.089),(.048,.054)],6)
box('ac6833',.466,1.683,0,.076,1.083,.076,-.85)
box('959796',.153,1.416,0,.194,.278,.208,-.85)
save('street-wok')

# Leather practice bag on its own timber frame.
for s in [-1,1]:
    x=.854*s
    lathe(wood,x,.063,0,[(0,.127),(3.132,.105)],10)
    lathe(dark,x,.063,0,[(0,.189),(.321,.164)],10)
    box(rim,.662*s,2.98,0,.103,.66,.103,s*.82)
    box('c6a478',s*.22,2.71,0,.05,.828,.05,s*.49)
    for j in range(5):
        lathe('c6a478',x,2.89+j*.068,0,[(0,.136),(.046,.137)])
box(dark,0,3.142,0,2.25,.174,.203)
lathe('983528',0,.265,0,[(0,.305),(.09,.468),(.28,.508),(1.834,.52),(2.04,.469),(2.116,.305)],20)
for y in [.42,2.119]:
    lathe('572525',0,y,0,[(0,.514),(.105,.521)],20)
for y in [.653,1.809]:
    lathe('ddaa57',0,y,0,[(0,.523),(.036,.523)],20)
for j in range(15):
    box('e2b879',0,.538+j*.102,.519,.078,.019,.018,.39)
save('leather-bag')
