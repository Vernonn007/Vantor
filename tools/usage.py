"""What VANTOR uses: memory as Task Manager counts it (private working set) and CPU as a share of the whole machine.
Usage: usage.py <pid> [seconds]"""
import json, os, re, subprocess, sys, time
root, secs = int(sys.argv[1]), float(sys.argv[2]) if len(sys.argv) > 2 else 7
Q = "$m=@{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess,WorkingSetPrivate | %{ $m[[int]$_.IDProcess]=$_.WorkingSetPrivate }; Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,CommandLine,KernelModeTime,UserModeTime | %{ [pscustomobject]@{ id=$_.ProcessId; up=$_.ParentProcessId; cmd=$_.CommandLine; cpu=$_.KernelModeTime+$_.UserModeTime; mem=$m[[int]$_.ProcessId] } } | ConvertTo-Json -Compress".replace('%d', str(root))
def snap():
    all_ = json.loads(subprocess.run(['powershell', '-NoProfile', '-Command', Q], capture_output=True, text=True).stdout)
    t = time.time(); ids = {root}
    while True:
        more = {p['id'] for p in all_ if p['up'] in ids} | ids
        if more == ids: break
        ids = more
    return t, {p['id']: p for p in all_ if p['id'] in ids and 'powershell' not in (p['cmd'] or '')[:80]}
def kind(p):
    c = p['cmd'] or ''; m = re.search(r'--utility-sub-type=[\w.]*?(\w+)(?:\s|$)', c) or re.search(r'--type=([\w-]+)', c)
    return m[1] if m else ('app' if p['id'] == root else 'manager')
t0, a = snap(); time.sleep(secs); t1, b = snap(); n = os.cpu_count(); row = []; tm = tc = 0
for i, p in b.items():
    m = (p['mem'] or 0) / 2**20; c = (p['cpu'] - a.get(i, p)['cpu']) / 1e7 / (t1 - t0) / n * 100; tm += m; tc += c; row.append((m, f'{kind(p)} {m:.0f}MB {c:.2f}%'))
print(f'{tm:.0f} MB, {tc:.2f}% CPU, {len(b)} processes | ' + ', '.join(r for _, r in sorted(row, reverse=True)))
