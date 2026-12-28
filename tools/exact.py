"""Bit-exactness: VANTOR's decoder, renderer and packer against ffmpeg's decoder. Usage: exact.py <test exe> <list.json> <work dir>"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
exe, lst, wd = sys.argv[1:4]
def one(a):
    i, (b, r, p) = a; o = f'{wd}/{i}.raw'
    t = subprocess.run([exe, 'exact_samples'], env={**os.environ, 'VANTOR_FLAC': p, 'VANTOR_OUT': o, 'VANTOR_BITS': str(b)}, capture_output=True, text=True)
    if t.returncode: return f'{b}/{r}: test failed {t.stdout[-300:]}'
    mine = open(o, 'rb').read()
    ref = subprocess.run(['ffmpeg', '-v', 'error', '-i', p, '-map', '0:a', '-t', '25', '-f', f's{b}le', '-'], capture_output=True).stdout[:len(mine)]
    skip = int(r * .4) * 2 * b // 8   # the fade-in when playback starts
    a, c = mine[skip:], ref[skip:]; n = min(len(a), len(c))
    return f'{b}-bit {r} Hz: {n // (2 * b // 8):,} frames compared, ' + ('IDENTICAL' if a[:n] == c[:n] and n else 'DIFFERENT, first at frame %d' % (next(k for k in range(n) if a[k] != c[k]) // (2 * b // 8)))
with ThreadPoolExecutor(4) as e: print('\n'.join(e.map(one, enumerate(json.load(open(lst))))))
