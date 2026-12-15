"""Render original looping cues from pentatonic scores. Python 3 and FFmpeg."""
from array import array
from functools import cache
from math import exp, sin, tau
from pathlib import Path
from subprocess import run

OUT = Path(__file__).resolve().parents[1] / 'assets/music'
OUT.mkdir(exist_ok=True)
RATE = 32000
# Each phrase has four beats. Dots leave the note ringing.
SCORES = {
    'canal': (62, 88, '2.4.5.42 1..2.4.. 542.12.. 0...1.2. 2.457..5 4..2.1.. 02.14.21 0.......'),
    'silk': (57, 106, '0.2.3.52 4.32..1. 2..43..1 0.1.2... 5.4.5.67 5..34.21 3.2.1.21 0...5...'),
    'lotus': (60, 76, '5...7..6 4..5.2.. 3.42..1. 2....... 0..2.4.. 5...6.75 4..2.1.. 0.......'),
    'kiln': (55, 118, '0.02.3.2 0.02.4.3 2.34.5.4 2..10... 5.5.4.23 4.4.3.12 32.12.10 0...2.1.'),
    'tea': (65, 94, '4..32.1. 2...5.42 0.1..23. 2..10... 5..6.75. 3.4.52.. 4.21..21 0.......'),
}


@cache
def sample(midi, voice):
    # Struck wood, plucked strings, a low gong and a pair of hand drums.
    parts, length = [
        ([(1, 1, 4), (3.92, .23, 14), (6.1, .1, 23)], 1.4),
        ([(1, .8, 3), (2, .36, 6), (3.01, .14, 8)], 1.8),
        ([(1, .8, 1.65), (1.01, .24, 2), (2.7, .12, 3)], 3),
        ([(1, 1, 13), (1.6, .34, 21)], .5),
    ][voice]
    w = tau * 440 * 2**((midi-69)/12)
    result = array('f')
    for i in range(int(length*RATE)):
        t = i/RATE
        phase = w*(t + (.009*(1-exp(-t*65)) if voice == 3 else 0))
        tone = sum(a*sin(phase*f)*exp(-t*d) for f,a,d in parts)
        result.append(tone*min(1, i/130, (length-t)*30))
    return result


def render(name, root, tempo, score):
    step = RATE * 30 / tempo
    size = round(step*128)
    left, right = [0.]*size, [0.]*size

    def play(when, degree, voice, level, pan):
        midi = root + 12*(degree//5) + [0,2,4,7,9][degree%5]
        start = round(when*step)
        for i,v in enumerate(sample(midi,voice)):
            k = (start+i)%size
            left[k] += v*level*(1-pan)
            right[k] += v*level*(1+pan)

    for bar, phrase in enumerate(score.split()*2):
        at = bar*8
        bass = [0,-2,-1,0,-2,-3,-1,0][bar%8]
        play(at,bass-5,2,.15,-.04)
        for n in (0,3,4,6):
            play(at+n, -5 if n==0 else -1, 3, .1 if n%4==0 else .045, .15)
        for n,d in enumerate(phrase):
            if d != '.':
                play(at+n,int(d),bar//8,.19 if n%2==0 else .14,-.16)
        for n,d in [(1,0),(3,2),(5,3),(7,2)]:
            play(at+n,bass+d-2,1-bar//8,.067,.32)
    pcm = array('h')
    for i,(l,r) in enumerate(zip(left,right)):
        j = i-round(step*1.5)
        pcm.extend((round(28000*(l+.15*right[j])),round(28000*(r+.15*left[j]))))
    run(['ffmpeg','-v','error','-y','-f','s16le','-ar',str(RATE),'-ac','2','-i','-',
         '-c:a','vorbis','-strict','experimental','-b:a','96k',str(OUT/(name+'.ogg'))],
        input=pcm.tobytes(),check=True)


if __name__ == '__main__':
    for name,score in SCORES.items():
        render(name,*score)
