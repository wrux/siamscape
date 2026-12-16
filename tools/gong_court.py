"""North Gate gong frames, courtyard inlay and three original struck notes."""
from array import array
from math import cos, sin, tau
from subprocess import run
from geometry import box, face, lathe, save, verts, gold, dark
from music import OUT, RATE, sample


def disc(colour, profile, y, radius, *, ring=False):
    start = len(verts)
    lathe(colour, 0, 0, 0, [(h, r*radius) for h,r in profile], 32)
    if ring:
        # The last 32 triangles cap the front and would cover the bronze inlay.
        del verts[-32*3:]
    # Rotate the entire painted profile so the boss faces the audience.
    for i in range(start, len(verts)):
        x,h,z,nx,ny,nz,*rgb = verts[i]
        verts[i] = (x,y-z,h,nx,-nz,ny,*rgb)


def gong(name, lacquer, radius, bands, pitch):
    for active in (False, True):
        for s in (-1,1):
            x = s*1.03
            box(dark,x,.12,0,.39,.24,1.08)
            box(lacquer,x,1.25,0,.19,2.4,.21)
            for y in (.28,.47,1.95,2.29):
                box(gold,x,y,0,.245,.067,.25)
            box(dark,x*.8,2.02,0,.115,.65,.14,-s*.79)
            box('cc9449',s*1.31,2.49,0,.105,.64,.16,-s*.89)
            lathe(gold,s*1.53,2.67,0,[(0,.105),(.11,.09),(.32,0)],8)
            box('dec58c',s*.38,1.95,0,.04,.78,.04,-s*.15)
            lathe(gold,x,2.42,0,[(0,.14),(.12,.095),(.21,.11),(.46,.008)],8)
            box('edc26a',x,1.32,.112,.042,1.12,.018)
            for j in range(bands):
                box('ffe195',x,1.16+j*.16,.13,.105,.105,.025,.785)
        box(lacquer,0,2.325,0,2.76,.22,.24)
        box(gold,0,2.43,0,2.82,.05,.26)
        box(gold,0,2.22,0,2.67,.045,.26)
        box(gold,0,2.34,.14,.32,.32,.045,.785)
        box(lacquer,0,2.34,.17,.20,.20,.04,.785)
        disc('563127',[(-.11,.90),(-.06,1),(.05,1),(.09,.94)],1.3,radius)
        disc('b77832',[(.09,.94),(.121,.89),(.10,.81)],1.3,radius)
        disc('5a4330',[(.101,.81),(.105,.42),(.13,.32)],1.3,radius)
        disc(gold,[(.13,.32),(.22,.25),(.26,.16)],1.3,radius)
        for i in range(12):
            a = i*tau/12
            box('e2ab55',radius*.63*cos(a),1.3+radius*.63*sin(a),.112,.084,.084,.02,a+.785)
        glow = len(verts)
        disc('ffdc64' if active else lacquer,[(.12,.86),(.127,.84),(.125,.80)],1.3,radius,ring=True)
        disc('ffde65' if active else 'd79739',[(.16,.31),(.23,.245),(.27,.15)],1.3,radius)
        save('lanna-'+name+('-lit' if active else ''),glow_from=glow if active else None)

    tone = sample(pitch,2)
    attack = sample(pitch+12,0)
    pcm = array('h')
    for i,v in enumerate(tone):
        value = round(20600*v + (4500*attack[i] if i < len(attack) else 0))
        pcm.extend((value,value))
    run(['ffmpeg','-v','error','-y','-f','s16le','-ar',str(RATE),'-ac','2','-i','-',
         '-c:a','vorbis','-strict','experimental','-b:a','96k',str(OUT/(name+'.ogg'))],
        input=pcm.tobytes(),check=True)


def mosaic():
    def point(i,r,h):
        return r*cos(i*tau/16),h,r*sin(i*tau/16)
    for i in range(16):
        for r,t,c in [(0,2.9,'376767'),(2.9,3,'e7ad56'),(3,3.35,'773d29'),(3.35,3.47,'deb060')]:
            face(c,point(i,r,0),point(i+1,r,0),point(i+1,t,0),point(i,t,0))
        face('f7ce87' if i%2 else 'cf744e', point(i,.24,.008),point(i+.83,1.48,.008),
             point(i+.5,2.68 if i%2 else 2.35,.008),point(i+.17,1.48,.008))
    save('lanna-rosette')


if __name__ == '__main__':
    gong('rain','24678b',.78,1,50)
    gong('leaf','23734c',.67,2,57)
    gong('sun','af3421',.55,3,62)
    mosaic()
