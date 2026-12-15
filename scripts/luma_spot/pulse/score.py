"""Pulse / Luma. An original 20-second, 120 BPM score for the launch film.

Render locally with Python, numpy, scipy, soundfile and FFmpeg.
All voices and effects are synthesized except Luma's own two-note break sound.
"""
from pathlib import Path
import json
import subprocess
import numpy as np
import soundfile as sf
from scipy.signal import butter, sosfilt, fftconvolve, resample_poly
from scipy.ndimage import maximum_filter1d, uniform_filter1d

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'analysis/luma-pulse-120'
SR = 48_000
N = SR * 20
rng = np.random.default_rng(77)
sin, exp, pi = np.sin, np.exp, np.pi
T = 2 * pi
drums, sub, keys, fx, room, dub = np.zeros((6, N, 2))
kicks = []


def grid(sec):
    return np.arange(round(sec * SR)) / SR


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def ph(freq):
    return np.cumsum(freq) * (T / SR)


def shape(t, attack=.003, release=.012, decay=100):
    return np.minimum(1, t / attack) * np.minimum(1, (t[-1] - t) / release) * exp(-t / decay)


def band(x, lo, hi, order=2):
    return sosfilt(butter(order, (lo, hi), fs=SR, output="sos", btype="bandpass"), x, axis=0)


def air(t, lo, hi):
    x = band(rng.normal(size=t.size), lo, hi)
    return x / max(.02, np.std(x))


def add(track, at, src, lvl, pan=0., hall=0., delay=0.):
    j = round(at * SR)
    n = min(len(src), N - j)
    if n <= 0:
        return
    q = (1 + np.broadcast_to(pan, len(src))[:n]) * pi / 4
    wet = np.column_stack((np.cos(q), sin(q))) * src[:n, None] * lvl
    track[j:j+n] += wet
    if hall:
        room[j:j+n] += wet * hall
    if delay:
        dub[j:j+n] += wet * delay


def thump(at, amp=1):
    t = grid(.38)
    body = sin(ph(49 + 84 * exp(-t / .018) + 275 * exp(-t / .0028)))
    x = np.tanh(1.5 * body) * shape(t, .00045, .055, .135)
    x += .17 * air(t, 850, 7200) * exp(-t / .003) * shape(t, .0003)
    add(drums, at, x, .83 * amp)
    kicks.append((at, amp))


def rim(at, amp=1):
    t = grid(.26)
    snap = sin(ph(181 + 210 * exp(-t / .004))) + .42 * sin(T * t * 364)
    snap *= shape(t, .0004, .03, .043)
    skin = .44 * air(t, 730, 6300) * shape(t, .0007, .04, .054)
    add(drums, at, snap + skin, .385 * amp, 0., .16)
    for i, (lag, width, strength) in enumerate([(-.008, .005, .45), (.002, .007, .53),
                                              (.013, .016, .65), (.017, .066, .22)]):
        x = air(t, 1420, 10200) * shape(t, .00065, .02, width)
        add(drums, at + lag, x, strength * .34 * amp, (-1)**i * .45, .26)


def sand(at, level=.065, wide=.022, pan=.35):
    t = grid(wide * 5)
    sh = air(t, 6300, 15500)
    sh += .36 * sum(sin(T * t * f) for f in (4881, 7241, 9523, 11981))
    add(drums, at, sh * shape(t, .00074, .01, wide), level, pan, .11)


def shell(at, pitch=720, amp=.08, pan=0., wood=True):
    t = grid(.123)
    strike = air(t, 1100, 9700) * shape(t, .00019, .01, .002)
    x = sum(sin(ph(pitch * (p + .19 * exp(-t / .003)))) * shape(t, .00028, .02, .032/p) / p
            for p in (1., 1.48, 2.31, 4.12))
    x = x * (1. if wood else .36) + strike * .68
    add(fx, at, x, amp, pan, .32)


def rubber(at, midi, length, vel=.5, bend=0, cut=.85):
    t = grid(length)
    # Fast settling front and pitch-slide into the following bass note.
    s = np.clip((t - length + .089) / .085, 0, 1)
    pitch = midi + bend * s*s*(3-2*s) + 2.4 * exp(-t/.018)
    p = ph(hz(pitch))
    filt = (.88 * exp(-t/.078) + .12) * cut
    carrier = sin(p + .68 * filt * sin(2*p))
    color = .42*sin(2*p + .12) + .31*sin(3*p) + .105*sin(5*p)
    x = np.tanh(1.60 * (carrier + (.72 + filt) * color))
    x *= shape(t, .005, min(.038, length * .24), .96)
    add(sub, at, x, vel)


def wash(at, chord, duration, level, swell=.103, bright=.18):
    t = grid(duration)
    for side in [-1, 1]:
        out = np.zeros(t.size)
        for note in chord:
            p = T * hz(note + side * rng.uniform(.025, .083)) * t + rng.random()*T
            p += .109 * sin(T*t*rng.uniform(.83, 1.23) + note)
            out += sin(p) + bright * sin(2*p) + .064 * sin(3*p)
        out *= shape(t, swell, min(.325, duration*.38), duration*1.6)
        add(keys, at, out / np.sqrt(len(chord)), level, side*.79, .51)


def flint(at, note, duration, strength=.14, pan=0., lift=0., echo=.15):
    """Hard glass attack with a soft, pliable pitch tail."""
    t = grid(duration)
    p = ph(hz(note + lift * exp(-t/.032) + .071 * sin(T * t * 5.8)))
    x = sin(p + 1.05 * exp(-t/.047)*sin(2.007*p))
    x += .35 * sin(2.005*p) * exp(-t/.093) + .16 * sin(4.03*p) * exp(-t/.032)
    x *= shape(t, .0025, min(.078, duration*.27), duration*.46)
    add(keys, at, x, strength, pan, .43, echo)


def hook(at, note, duration, amp, vowel, pan=0., glide=-1.2, echo=.18):
    """A sung-sounding chop made from a sliding harmonic bank and three formants."""
    t = grid(duration)
    vibrato = .099 * sin(T*t*5.3) * (1-exp(-t/.056))
    pitch = note + glide * exp(-t/.021) + vibrato
    for side in [-1, 1]:
        freq = hz(pitch + .061*side)
        p = ph(freq)
        # A moving 'uh' to 'ee' filter, with a quiet breath on the attack.
        q = vowel + .23*sin(t*11)
        a = 510 + 265*q
        b = 1850 - 740*q
        voice = np.zeros(len(t))
        for n in range(1, 15):
            partial = freq*n
            envelope = (1.3*exp(-((partial-a)/232)**2)
                        + .88*exp(-((partial-b)/277)**2)
                        + .37*exp(-((partial-2870)/354)**2))
            voice += (.3/n + envelope / n**.55)*sin(n*p+.24*n)
        voice += .045 * air(t, 1500, 8200) * exp(-t/.065)
        x = np.tanh(voice*1.19)*shape(t, .016, min(.075, duration*.3), duration*1.41)
        add(keys, at, x, amp, pan+side*.37, .47, echo)
    flint(at, note+12, min(duration, .185), amp*.48, pan, 0, .08)


def ribbon(at, length, strength, direction=1., reverse=False, tone=370):
    """Widened stereo air pass with a tuned comb-filtered core."""
    t=grid(length)
    u=t/t[-1]
    for side in [-1, 1]:
        x = air(t, 250, 1560) + .57 * air(t, 1330, 5100) * u
        i = np.arange(len(x))
        lag = np.rint(SR/(tone*(1+3.7*u*u))).astype(int)
        comb = rng.uniform(.23, .48)
        x += comb*(x[np.maximum(i-lag,0)] + .59*x[np.maximum(i-2*lag,0)])
        depth = .23 if at in (0, 4.575, 5.033) else .04
        x += sin(ph(tone*(.38 + .79*u*u))) * depth
        x += .52*air(t,2300,12300) + .36*air(t,105,760)
        x *= u**2.3 * np.minimum(1, (1-u)*33)
        pan = direction * ((u-.5)*1.18 + side*.33)
        add(fx, at, x[::-1] if reverse else x, strength*.81, pan, .54)


def shine(at, length, midis, strength):
    # A soft prism-like harmonic trail above the two main contour sweeps.
    t = grid(length)
    for j, midi in enumerate(midis):
        q = t/length
        mod = sin(T*(t*2.81 + .24*j))
        f = hz(midi + .16*mod + .48*(q-.5))
        sparkle = sin(ph(f) + .38*mod)*shape(t,.156,.295,1.3)
        sparkle *= .52 + .48*sin(T*(t*3.42 + .25*j))
        add(keys,at + .037*j,sparkle,strength,(-1)**j * .73,.46,.23)


def pearl(at, pitch, amp, pan):
    t = grid(.235)
    p = ph(pitch*(1-.57*exp(-t/.019)))
    x = sin(p+.27*sin(p*2.005)) * shape(t, .0037, .018, .036)
    add(fx, at, x, amp, pan, .32)


def shutter(at, amp, pan):
    shell(at-.0025, 915, amp*.9, pan, False)
    shell(at+.013, 413, amp, pan*.6)
    shell(at+.027, 675, amp*.43, -pan*.5, False)


# First light. A bowed harmonic dissolves into a low pulse and the two eyes.
shine(0,1.32,[84,91,95,100],.021)
wash(0, [53, 60, 64, 67, 69], 1.88, .077, .17)
rubber(.004, 29, .71, .34, cut=.28)
thump(.025, .71)
ribbon(0, .738, .057, -1)
ribbon(.749, .52, .084, -1, True)
flint(.04, 76, .84, .112, -.15, -5.5, .26)
flint(.29, 79, .53, .099, .26, 0., .34)
flint(.527, 83, .29, .065, -.18, -.7, .17)
flint(.753, 84, .485, .128, -.36, 1.4, .28)
rubber(.751, 36, .38, .27, -5, .4)
pearl(1.506, 585, .22, -.32)
pearl(1.608, 784, .19, .32)
wash(1.543, [55, 59, 62, 64, 69], 1.34, .073, .123)
rubber(1.62, 31, .91, .27, cut=.31)
flint(1.75, 71, .57, .105, .21)
flint(2.15, 74, .28, .072, -.27)
shutter(2.451, .12, -.11)
ribbon(2.50, .43, .065)
for i, beat in enumerate((2.646, 2.76, 2.83, 2.884)):
    sand(beat, .039 + .011*i, .013, (-1)**i*.47)


# Slipped sixteenths against a straight two-step. The groove cuts out for Focus.
for base in [3., 5., 7., 14., 16.]:
    short = base == 16.
    off = [0, .889, 1.251] if base in (3., 7., 14.) else [0, .751, 1.383]
    for j, b in enumerate(off):
        if short and b>1.19:
            continue
        thump(base+b, [1,.84,.95][j])
    rim(base+.506)
    if not short:
        rim(base+1.507, .91)
    for j, b in enumerate([.145,.246,.446,.634,.773,1.018,1.139,1.365,1.729,1.899]):
        if short and b>1.212:
            continue
        vel = [.043,.095,.037,.054,.08,.034,.047,.065,.113,.036][j]
        sand(base+b+rng.uniform(-.005,.005),vel,.065 if j in [1,8] else .021,(-1)**j*.46)
    shell(base+.374, 682, .094, .44)
    shell(base+.707, 392, .11, -.53)
    if not short:
        shell(base+1.13, 549, .104, .29)
        shell(base+1.81, 852, .066, -.37, False)


for position,note,duration,velocity,pitch_bend in [
    (3,33,.38,.54,0),(3.625,45,.15,.32,0),(3.872,33,.309,.48,3),(4.249,36,.21,.51,4),
    (4.631,40,.124,.37,0),(4.762,45,.105,.29,-5),
    (5,29,.516,.52,0),(5.633,41,.198,.44,-5),(6,36,.197,.45,0),
    (6.25,29,.26,.51,12),(6.759,36,.171,.39,-2),
    (7,38,.356,.5,0),(7.501,33,.152,.41,0),(7.889,38,.34,.45,0),
    (8.252,31,.39,.49,0),(8.734,43,.122,.33,-7),(9,36,.51,.43,-12),
    (14,36,.391,.52,0),(14.632,43,.15,.395,0),(14.871,36,.322,.47,4),
    (15.252,40,.245,.49,0),(15.631,35,.131,.395,0),(15.772,40,.138,.34,-7),
    (16,29,.689,.53,0),(16.752,41,.192,.39,-7),(17,31,.226,.44,0)]:
    rubber(position,note,duration,velocity,pitch_bend)

for start, chord, length in [
    (3,[57,60,64,67,71],1.797), (5,[53,57,60,64,67],1.928), (7,[50,57,60,64,65],1.26),
    (8.246,[55,59,62,64,69],.77), (14,[52,55,59,62,67],1.09), (15,[52,59,62,66,67],1.16),
    (16,[53,57,60,64,67],1.05),(16.96,[55,59,62,64,69],.467)]:
    wash(start, chord, length, .095, .063, .32)
    for k in [.249, .63, 1.014, 1.724]:
        if k+.087<length:
            for i,n in enumerate(chord[1:4]):
                flint(start+k+i*.006,n+12,.159,.056, (i-1)*.37, .8, .058)

for at,note,duration,volume,formant,gliss in [
    (3.012,64,.307,.146,.86,-4), (3.378,67,.145,.099,.39,-2), (3.656,69,.215,.123,.1,-2.8),
    (4.016,72,.338,.127,.39,-2.9), (4.387,71,.166,.117,.81,1.5),
    (5.454,69,.248,.14,.86,-5), (5.772,67,.228,.141,.19,2), (6.127,64,.12,.113,.4,2),
    (6.255,67,.415,.132,.71,-4.), (6.773,64,.198,.113,.22,2),
    (7.012,65,.277,.139,.65,-3), (7.379,69,.151,.106,.39,-2),
    (7.645,72,.191,.116,.81,-2.6), (8.511,71,.269,.112,.57,2),
    (14.011,64,.306,.156,.86,-4), (14.378,67,.142,.112,.39,-2), (14.656,69,.219,.138,.1,-2.8),
    (15.016,72,.338,.144,.39,-2.9), (15.387,71,.166,.118,.81,1.5), (15.645,67,.232,.121,.61,2),
    (16.011,69,.33,.136,.89,-2), (16.413,72,.189,.104,.47,-2),
    (16.754,76,.206,.104,.31,-4), (17.005,74,.24,.117,.53,2)]:
    hook(at,note,duration,volume,formant,.135*sin(at*4),gliss)


# Air rushes, deliberately syncopated catch, UI detents and the Focus mode break.
ribbon(3., .322, .078, .78, True)
shine(4.51,.826,[86,93,100,103],.014)
ribbon(4.575,.407,.131,-1,False,584)
ribbon(5.033,.446,.078,1,False,261)
for i, off in enumerate([0,.116,.22,.294]):
    hook(4.60+off,71,.081-.011*i,.119,.35,(-1)**i*.32, -.5,0.)
ribbon(5.514,.338,.089,1,True)
shutter(5.526,.094,-.29)
ribbon(5.967,.284,.075)
pearl(6.267,521,.183,-.23)
pearl(6.404,788,.129,.25)
ribbon(7.491,.244,.038)
for i,at in enumerate([7.85,7.99,8.10,8.21,8.32,8.45]):
    shell(at,hz([76,77,79,81,83,86][i]),.082+.012*i,.64-.25*i)
ribbon(8.663,.321,.07,-1)
thump(9,.93)
shutter(9.003,.115,-.07)
ribbon(9.002,.296,.058,1,True)
wash(9.013,[52,55,59,62],1.051,.072,.043)
flint(9.01,72,.455,.166,.27,2.1)
flint(9.382,67,.296,.11,-.27)
for j, at in enumerate([9.505,9.657,9.747,9.834,9.901]):
    shell(at,393-21*j,.11-.012*j,(-1)**j*.22)
shutter(10.,.176,-.14)
ribbon(10.134,.341,.042,.74)
shell(10.5,521,.186,.32)
shell(11.,583,.191,-.28)
wash(10.49,[43,55,59,62,69],1.56,.049,.485)
rubber(10.507,31,.534,.218,cut=.21)
ribbon(11.48,.455,.034,.8)
voice,rate=sf.read(ROOT/'assets/focus-complete.wav')
add(fx,12.03,resample_poly(voice,SR,rate),1.39,0,.28)
wash(12.055,[48,55,60,64,67],1.762,.061,.244)
rubber(12.056,36,.796,.195,cut=.15)
flint(13.261,76,.336,.067,.24)
ribbon(13.676,.302,.093)
ribbon(14.002,.438,.084,1,True)
shell(14.379,834,.112,-.22)
sand(14.64,.076,.053,.25)

# Two soft logo hits resolving to C. Allow the final air to die away.
ribbon(17.104,.27,.036,-1)
pearl(17.542,531,.219,-.2)
pearl(17.668,790,.202,.22)
ribbon(17.796,.212,.032)
wash(17.973,[48,55,60,62,64,69],1.951,.072,.089)
thump(18.004,.58)
rubber(18.026,36,1.25,.286,cut=.18)
shine(18.23,1.39,[84,91,100],.014)
flint(18.007,72,1.21,.192,-.11,-1.84)
flint(18.142,79,1.13,.148,.11,-1.24)
flint(18.321,88,.788,.086,.19)
shell(19.117,793,.058,-.13,False)


def mix():
    t = grid(20)
    breathe = np.ones(N)
    for at, vel in kicks:
        dt = t - at
        q = np.clip((dt + .011) / .012, 0, 1)
        breathe *= 1 - .71 * vel * q * exp(-np.maximum(dt,0)/.095)
    # Dub diffusion stays at the sides, leaving the center free for UI effects.
    for i, d in enumerate((.375, .75, 1.125)):
        n = round(d*SR)
        return_signal = band(dub[:-n, ::-1 if i%2==0 else 1], 386, 5100/(i+1))
        keys[n:] += return_signal * .44**i
        room[n:] += return_signal * .31**(i+1)
    q = grid(1.39)
    for side in [0,1]:
        tail = air(q, 430, 7100) * exp(-q/.203)*np.minimum(1,q/.031)
        tail += .49*air(q, 240,2800)*exp(-q/.236)*np.minimum(1,q/.086)
        tail /= np.linalg.norm(tail)
        v = .78*room[:,side] + .22*room[:,1-side]
        keys[:,side] += .71*fftconvolve(v,tail)[:N]
    x = (drums + fx + sub * breathe[:,None] + keys * (.39+.61*breathe[:,None]))
    x = band(x, 27, 18800)
    x *= np.clip((20-t)/.237,0,1)[:,None]
    return x


def loudness(x):
    p = subprocess.run(['ffmpeg','-hide_banner','-nostats','-f','f32le','-ar',str(SR),
                        '-ac','2','-i','-','-af','loudnorm=print_format=json','-f','null','-'],
                        input=x.astype('<f4').tobytes(),capture_output=True,check=True)
    st = p.stderr.decode(errors='replace')
    return json.loads(st[st.rindex('{'):st.rindex('}')+1])


def master(src):
    # Smooth linked two-channel peak control for the final master.
    gain = 10**((-13.0-float(loudness(src)['input_i']))/20)
    end = None
    for _ in range(3):
        x = src*gain
        peak = maximum_filter1d(np.max(np.abs(x),axis=1), 1001)
        control = uniform_filter1d(np.minimum(1., .81/np.maximum(.001,peak)), 620)
        end = x*control[:,None]
        reading = loudness(end)
        print('Measured',reading['input_i'],'LUFS,',reading['input_tp'],'dBTP')
        err = -13.0-float(reading['input_i'])
        if abs(err)<.08:
            break
        gain *= 10**(err/20)
    return end * .965


if __name__=='__main__':
    OUT.mkdir(exist_ok=True,parents=True)
    signal = master(mix())
    sf.write(OUT/'Pulse.wav',signal,SR,subtype='PCM_24')
    print('Stereo correlation',np.corrcoef(signal.T)[0,1])
    print('Segment RMS (dBFS)', np.round(10*np.log10(np.mean(signal.reshape(40,-1)**2,axis=1)),1))
