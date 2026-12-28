/** Pointer drag along one axis, reported as 0..1 across the element. */
export function drag(node: HTMLElement, o: { move: (f: number, done: boolean) => void }) {
  let fn = o.move
  const at = (e: PointerEvent) => { const r = node.getBoundingClientRect(); return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) }
  const down = (e: PointerEvent) => {
    if (e.button) return
    node.setPointerCapture(e.pointerId); fn(at(e), false)
    const mv = (ev: PointerEvent) => fn(at(ev), false)
    const up = (ev: PointerEvent) => { fn(at(ev), true); node.removeEventListener('pointermove', mv); node.removeEventListener('pointerup', up); node.removeEventListener('pointercancel', up) }
    node.addEventListener('pointermove', mv); node.addEventListener('pointerup', up); node.addEventListener('pointercancel', up)
  }
  node.addEventListener('pointerdown', down)
  return { update(n: typeof o) { fn = n.move }, destroy() { node.removeEventListener('pointerdown', down) } }
}
