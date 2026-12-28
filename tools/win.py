"""Minimise (6) or restore (9) the VANTOR window of one process. Usage: win.py <pid> <6|9>"""
import ctypes as c, sys
from ctypes import wintypes as w
u = c.windll.user32; pid, how = int(sys.argv[1]), int(sys.argv[2]); hit = []
@c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
def each(h, _):
    p = w.DWORD(); u.GetWindowThreadProcessId(h, c.byref(p)); t = c.create_unicode_buffer(64); u.GetWindowTextW(h, t, 64)
    if p.value == pid and t.value == 'VANTOR': hit.append(h)
    return True
u.EnumWindows(each, 0)
for h in hit: u.ShowWindowAsync(h, how)
if not hit: sys.exit('no VANTOR window for that process')
