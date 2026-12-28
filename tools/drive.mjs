// Drives the real VANTOR window over the WebView2 debugging port.
// Usage: node tools/drive.mjs <steps.js>  - the file's default export receives helpers.
import { writeFileSync, mkdirSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
const port = process.env.PORT ?? 9333
let page
for (let i = 0; i < 60 && !page; i++) { try { page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page') } catch {} if (!page) await new Promise((r) => setTimeout(r, 250)) }
if (!page) { console.error('VANTOR is not running with a debugging port'); process.exit(1) }
const ws = new WebSocket(page.webSocketDebuggerUrl); await new Promise((r) => (ws.onopen = r))
let id = 0; const wait = new Map(), logs = []
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id) } else if (d.method === 'Runtime.exceptionThrown') logs.push('EXC ' + (d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text)); else if (d.method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(d.params.type)) logs.push(d.params.type + ' ' + d.params.args.map((a) => a.value ?? a.description).join(' ')); else if (d.method === 'Log.entryAdded' && d.params.entry.level === 'error') logs.push('LOG ' + d.params.entry.text + ' ' + (d.params.entry.url ?? '')) }
const send = (method, params = {}) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params })) })
await send('Runtime.enable'); await send('Log.enable'); await send('Page.enable')
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const js = async (e) => { const r = await send('Runtime.evaluate', { expression: e, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? e); return r.result?.result?.value }
mkdirSync('shots', { recursive: true })
const shot = async (n) => { const r = await send('Page.captureScreenshot', { format: 'png' }); writeFileSync(`shots/${n}.png`, Buffer.from(r.result.data, 'base64')) }
const mouse = (type, x, y, o = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...o })
const at = async (sel) => js(`(()=>{const q=${JSON.stringify(sel)};const e=q.startsWith('text=')?[...document.querySelectorAll('button,a,[role=menuitem]')].find(b=>b.textContent.trim()===q.slice(5)&&b.offsetWidth):document.querySelector(q);if(!e)return null;e.scrollIntoView({block:'nearest'});const r=e.getBoundingClientRect();return[r.x+r.width/2,r.y+r.height/2]})()`)
const click = async (sel, o = {}) => { const p = Array.isArray(sel) ? sel : await at(sel); if (!p) throw new Error('No element ' + sel); await mouse('mouseMoved', ...p, { button: 'none' }); await mouse('mousePressed', ...p, o); await mouse('mouseReleased', ...p, o) }
const key = async (k, modifiers = 0) => { const code = { ' ': 32, Enter: 13, ArrowLeft: 37, ArrowRight: 39, ArrowUp: 38, ArrowDown: 40, Escape: 27, F11: 122 }[k] ?? k.toUpperCase().charCodeAt(0); for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key: k, windowsVirtualKeyCode: code, modifiers, text: type === 'keyDown' && !modifiers ? (k === 'Enter' ? '\r' : k.length === 1 ? k : undefined) : undefined }) }
const size = (w, h, s = 1) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: s, mobile: false })
const invoke = (c, a = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(c)},${JSON.stringify(a)})`)
const steps = (await import(pathToFileURL(process.argv[2]).href)).default
try { await steps({ send, js, shot, click, key, mouse, sleep, size, at, invoke, logs }) } catch (e) { console.log('STEP FAILED', e.message); await shot('failed') }
if (logs.length) console.log([...new Set(logs)].slice(0, 20).join('\n')); ws.close()
