"""Run with numpy, soundfile, pyloudnorm and imageio-ffmpeg installed."""
from pathlib import Path
import subprocess
import numpy as np
import soundfile as sf
import pyloudnorm as pyln
from imageio_ffmpeg import get_ffmpeg_exe

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "apps/client-godot/audio/music"
OUT.mkdir(parents=True, exist_ok=True)
RATE = 24000
meter = pyln.Meter(RATE)
# BPM, MIDI tonic, bars, scale degrees for bass, melodic cells (one beat per pair).
# A dot rests, a dash extends a note. Letters a,b,c denote degrees 10,11,12.
SCORES = {
    "menu": (150, 50, 32, "14632571", [
        "1.5.9-8.", "6.3.4-2.", "5-68a.95", "3.2.7---",
        "8-5.6.32", "4.8.9-a6", "7-95.42.", "1---.35."]),
    "dia": (100, 55, 24, "15362451", [
        "3--.5.6-", "2-5---.3", "7-9-8---", "6--.53..",
        "4-6.9-8.", "6---4.2.", "5.32.7--", "8----..."]),
    "noite": (68, 45, 16, "11643125", [
        "8---.7..", "5---....", "..3--.2.", "4-----..",
        "8---.7..", "1-----..", ".2..4...", "5----..."]),
    "tarde_calor": (88, 55, 24, "13462541", [
        ".3--5.6-", ".7--5...", "6---.8-9", "8----.5.",
        ".4.6--2.", "5--.79..", "8---.64.", "3-----.."]),
    "caverna": (80, 52, 16, "14267135", [
        "1..5..9.", "...6--4.", "2...4.7.", "6----...",
        "7..4.2..", ".1..5-9.", "3..7..a.", "5---..2."]),
}

def render(name):
    bpm, key, bars, roots, cells = SCORES[name]
    beat = RATE * 60 / bpm
    audio = np.zeros(round(bars * 4 * beat))
    rng = np.random.default_rng(712)
    minor = name in ("noite", "caverna")
    scale = [0,2,3,5,7,8,10] if minor else [0,2,4,5,7,9,11]
    def pitch(degree):
        octave, index = divmod(degree-1, 7)
        return key + 12*octave + scale[index]

    def note(start, length, midi, level, voice="tri"):
        t = np.arange(round(length*beat))/RATE
        sec = length*beat/RATE
        phase = 440*2**((midi-69)/12)*t
        if voice == "noise":
            signal = np.diff(rng.uniform(-1,1,len(t)+1))*np.exp(-32*t)
        elif voice == "kick":
            signal = np.sin(2*np.pi*(52*t+2.7*(1-np.exp(-55*t))))*np.exp(-21*t)
        elif voice == "pad":
            signal = np.sin(2*np.pi*phase)*np.sin(np.pi*t/sec)**2
        else:
            triangle = 1-4*np.abs(phase%1-.5)
            signal = triangle
            if voice != "tri":
                pulse = ((phase%1 < voice).astype(float)-voice)*1.5
                signal = .47*pulse + .53*triangle
            signal *= np.exp(-1.45*t/sec)
        envelope = np.minimum(1,t/.005)*np.minimum(1,(sec-t)/.026)
        idx = (round(start*beat)+np.arange(len(t)))%len(audio)
        audio[idx] += signal*envelope*level

    for bar in range(bars):
        at = bar*4
        section, i = divmod(bar,8)
        root = int(roots[i])
        fast = name=="menu"
        warm = name=="tarde_calor"
        quiet = name=="noite"
        cave = name=="caverna"
        pickup = fast and bar<2
        if not pickup:
            pattern = [0,1.5,2,3.5] if fast else [0,2.5] if not minor else [0]
            for j, offset in enumerate(pattern):
                bass = pitch(root + (4 if j%2 else 0))-12
                note(at+offset, .48 if fast else 1.25, bass, .43 if fast else .32)
        if warm or minor:
            for degree in [root,root+2,root+4]:
                note(at-.45,5.4,pitch(degree)-(12 if quiet else 0),.24 if quiet else .145,"pad")
        if not pickup and not quiet:
            for step in range(8):
                if step%2==0 and not fast: continue
                delay = .09 if warm and step%2 else 0
                degree = root+[0,2,4,7,4,2,7,4][step]
                note(at+step*.5+delay,.38,pitch(degree),.093 if not cave else .057,.125)
            for step in ([0,2,3.5] if fast else [0,2]):
                note(at+step,.42,40,.34 if fast else .16,"kick")
            for step in ([1,3] if fast else [3]):
                note(at+step,.42,0,.21 if fast else .10,"noise")
            for step in [.5,1.5,2.5,3.5]:
                note(at+step,.12,0,.065 if fast else .033,"noise")
        if cave:
            for delay in [0,.45,.9]:
                note(at+1.25+delay,.28,pitch(root+11)+12,.19*.48**(delay/.45))
        cell = cells[i]
        for k, symbol in enumerate(cell):
            if symbol in ".-": continue
            degree = int(symbol,16)
            if section==1 and k>=4: degree += 2 if i%2 else -2
            midi = pitch(degree)+12
            if fast and i==6 and k==0: midi -= 1
            length = .45
            for hold in cell[k+1:]:
                if hold!="-": break
                length += .5
            start = at+k*.5
            note(start,length,midi,.44,.25 if fast else .5)
            if minor or warm:
                note(start+.75,length,midi,.105,.25)
                note(start+1.5,length,midi,.042)
            if section>=2 and k%2==0:
                note(start+.25,.64,pitch(degree-2)+12,.14,.125)
    # Circular smoothing keeps the delay tails and bass phase at the wrap.
    audio = .25*np.roll(audio,1)+.5*audio+.25*np.roll(audio,-1)
    edge = np.sin(np.linspace(0,np.pi/2,360))**2
    audio[:360] *= edge
    audio[-360:] *= edge[::-1]
    audio[:256] = 0
    audio[-256:] = 0
    audio = np.tanh(audio*2.5)
    path = OUT/(name+".ogg")
    for attempt in range(3):
        audio *= 10**((-14-meter.integrated_loudness(audio))/20)
        if np.max(np.abs(audio))>.92:
            audio = .92*np.tanh(audio/.92)
    with sf.SoundFile(path, "w", RATE, 1, subtype="VORBIS", compression_level=.25) as stream:
        for offset in range(0, len(audio), 4096):
            stream.write(audio[offset:offset+4096])
    decoded, rate = sf.read(path)
    loudness = meter.integrated_loudness(decoded)
    seam = abs(decoded[0]-decoded[-1])
    print(name, bpm, len(decoded)/rate, round(loudness,2), seam, flush=True)
    assert len(decoded)==len(audio) and len(decoded)<=180*rate
    assert seam<.004 and abs(loudness+14)<1 and max(abs(decoded))<1
    return decoded

if __name__=="__main__":
    album=np.concatenate([render(name) for name in SCORES])
    subprocess.run([get_ffmpeg_exe(),"-loglevel","error","-y","-f","f32le",
                    "-ar",str(RATE),"-ac","1","-i","pipe:0","-b:a","128k",
                    str(ROOT/"NEXORIA.mp3")],input=album.astype("<f4").tobytes(),check=True)
