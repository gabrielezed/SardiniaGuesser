// Installed once, before the first controls become interactive.
const key = 'sardiniaguesser.player';
let previous;
const load = () => {
    try {
        previous = localStorage.getItem(key);
        return previous;
    } catch { return false; }
};
function save(raw) {
    try {
        if (previous !== localStorage.getItem(key)) return false;
        localStorage.setItem(key, raw);
        previous = raw;
        return localStorage.getItem(key) === raw;
    } catch { return false; }
}

let elapsed = 0, since = null, playing = false;
function pause() {
    if (since !== null) elapsed += performance.now() - since;
    since = null;
}
function resume() {
    if (playing && !document.querySelector("#leave[open]") && !document.hidden && since === null) since = performance.now();
}
document.addEventListener('visibilitychange', () => document.hidden ? pause() : resume());
window.addEventListener('pagehide', pause);
window.addEventListener('pageshow', resume);
window.addEventListener('blur', pause);
window.addEventListener('focus', resume);
function start() { elapsed = 0; since = null; playing = true; resume(); }
function finish() {
    pause();
    playing = false;
    return [Math.round(elapsed), new Date().toISOString()];
}

// Unlock synchronously in a trusted gesture, including in native WebViews.
let context;
const tones = {
    tap: [480], hit: [660, 880], miss: [330, 247],
    done: [440, 554, 660], record: [523, 659, 784, 1047]
};
function unlock() {
    if (!document.querySelector('[data-sound="true"]')) return;
    try {
        context ??= new AudioContext();
        if (context.state === 'suspended') context.resume().catch(() => {});
    } catch {}
}
function sound(kind) {
    const root = document.querySelector('[data-sound="true"]');
    if (!context || !root) return;
    try {
        const tap = kind === 'tap';
        tones[kind].forEach((frequency, index) => {
            const t = context.currentTime + index * .085;
            const osc = context.createOscillator(), gain = context.createGain();
            osc.frequency.value = frequency;
            gain.gain.setValueAtTime(0, t);
            gain.gain.linearRampToValueAtTime(root.dataset.volume * (tap ? .00065 : .0016), t + .008);
            gain.gain.linearRampToValueAtTime(0, t + (tap ? .05 : .15));
            osc.connect(gain).connect(context.destination);
            osc.start(t);
            osc.stop(t + .16);
        });
    } catch {}
}
window.addEventListener('keydown', unlock, true);
window.addEventListener('pointerdown', unlock, true);
window.addEventListener('click', e => {
    unlock();
    if (e.detail <= 1 && e.target.closest('button:not(:disabled):not(.finish)')) sound('tap');
}, true);

const points = new Map();
let map, startPoint, moved, scale, x, y;
function apply() {
    scheduleNames();
    const box = map.viewBox.baseVal;
    x = Math.max(box.x - scale * (box.x + box.width), Math.min(box.x + box.width - scale * box.x, x));
    y = Math.max(box.y - scale * (box.y + box.height), Math.min(box.y + box.height - scale * box.y, y));
    map.querySelector('g').setAttribute('transform', 'translate(' + x + ' ' + y + ') scale(' + scale + ')');
}
function reset() {
    map = document.querySelector('.quiz-map');
    points.clear();
    scale = 1;
    x = y = 0;
    ranked = null;
    if (observed !== map) { resize.disconnect(); observed = map; if (map) resize.observe(map); }
    if (map) apply();
}
function current(svg) { if (map !== svg) reset(); }
function zoom(by, from, to = from) {
    const inv = map.getScreenCTM().inverse();
    const a = from.matrixTransform(inv), b = to.matrixTransform(inv);
    const next = Math.min(64, Math.max(.5, scale * by));
    x = b.x + (x - a.x) * next / scale;
    y = b.y + (y - a.y) * next / scale;
    scale = next;
    apply();
}
function step(by) {
    current(document.querySelector('.quiz-map'));
    const rect = map.getBoundingClientRect();
    zoom(by, new DOMPoint(rect.left + rect.width / 2, rect.top + rect.height / 2));
}
const point = e => new DOMPoint(e.clientX, e.clientY);
window.addEventListener('wheel', e => {
    const svg = e.target.closest('.quiz-map');
    if (!svg) return;
    e.preventDefault();
    current(svg);
    zoom(Math.exp(-Math.sign(e.deltaY) * .22), point(e));
}, {passive:false});
const distance = (a,b) => Math.hypot(a.x-b.x, a.y-b.y);
function gesture() {
    const [a,b] = points.values();
    return b ? [new DOMPoint((a.x+b.x)/2, (a.y+b.y)/2), Math.max(1,distance(a,b))] : [a,1];
}
window.addEventListener('pointerdown', e => {
    const svg = e.target.closest('.quiz-map');
    if (!svg || e.button !== 0) return;
    current(svg);
    if (!points.size) { startPoint = point(e); moved = false; }
    points.set(e.pointerId, point(e));
    if (points.size > 1) moved = true;
    e.target.setPointerCapture(e.pointerId);
}, true);
window.addEventListener('pointermove', e => {
    if (!points.has(e.pointerId)) return;
    if (!moved && distance(startPoint, point(e)) < 6) return;
    moved = true;
    const [a,d] = gesture();
    points.set(e.pointerId, point(e));
    const [b,next] = gesture();
    zoom(next/d, a, b);
}, true);
for (const name of ['pointerup','pointercancel','lostpointercapture']) {
    window.addEventListener(name, e => {
        if (!points.delete(e.pointerId)) return;
        if (name !== 'pointerup' || distance(startPoint,point(e)) >= 6 ||
            document.elementFromPoint(e.clientX,e.clientY) !== e.target) moved = true;
    }, true);
}
window.addEventListener('click', e => {
    if (e.target.closest('.quiz-map') && moved && e.detail) {
        e.preventDefault();
        e.stopImmediatePropagation();
    }
}, true);
// Dioxus may reuse the SVG node when the scope or Borders origin changes.
new MutationObserver(changes => {
    if (changes.some(change => change.target === map)) reset();
}).observe(document.body, {subtree:true, attributes:true, attributeFilter:["viewBox"]});
// Keep text at screen size and reject overlapping labels in screen space.
let pending, observed, ranked;
const centres = new WeakMap();
function anchor(path) {
    if (centres.has(path)) return centres.get(path);
    const b = path.getBBox();
    let centre;
    for (const [fx,fy] of [[.5,.5],[.35,.5],[.65,.5],[.5,.35],[.5,.65],[.25,.25],[.75,.75],[.75,.25],[.25,.75]]) {
        const candidate = new DOMPoint(b.x + b.width*fx,b.y + b.height*fy);
        if (path.isPointInFill(candidate)) {
            centre = {point:candidate, area:b.width*b.height};
            break;
        }
    }
    centres.set(path,centre);
    return centre;
}
function drawNames() {
    pending = null;
    const overlay = map?.querySelector('.map-names');
    if (!overlay || !map.isConnected) return;
    overlay.replaceChildren();
    if (map.dataset.labels !== 'true') return;
    const matrix = map.getScreenCTM().inverse().multiply(map.querySelector('g').getScreenCTM());
    const factor = Math.abs(map.getScreenCTM().a);
    if (!factor) return;
    const box = map.viewBox.baseVal;
    const w = map.clientWidth/factor, h = map.clientHeight/factor;
    const left = box.x+(box.width-w)/2, top = box.y+(box.height-h)/2;
    const placed = [];
    if (!ranked) {
        ranked = Array.from(map.querySelectorAll('path[data-name]')).filter(anchor);
        ranked.sort((a,b)=>Number(b.getAttribute('aria-pressed')==='true')-Number(a.getAttribute('aria-pressed')==='true') || anchor(b).area-anchor(a).area);
    }
    for (const path of ranked) {
        const pt = anchor(path).point.matrixTransform(matrix);
        const title = path.dataset.name;
        const radius = (title.length*3.9+5)/factor;
        if (map.dataset.layer === 'Town' && scale < 3 && placed.length >= Math.ceil(h*w*factor*factor/14000)) break;
        if (pt.x-radius<left || pt.x+radius>left+w || pt.y<top+10/factor || pt.y>top+h-10/factor) continue;
        if (placed.some(p=>Math.abs(p.y-pt.y)<24/factor && Math.abs(p.x-pt.x)<p.radius+radius)) continue;
        placed.push({x:pt.x,y:pt.y,radius});
        const text = document.createElementNS(overlay.namespaceURI,'text');
        text.textContent = title;
        text.dataset.place = path.id;
        text.setAttribute('x',pt.x);
        text.setAttribute('y',pt.y);
        text.setAttribute('font-size',12/factor);
        text.setAttribute('stroke-width',3/factor);
        overlay.append(text);
    }
}
function scheduleNames() {
    if (!pending && map?.id==='study-map') pending = requestAnimationFrame(drawNames);
}
const resize = new ResizeObserver(scheduleNames);
new MutationObserver(() => { ranked = null; scheduleNames(); }).observe(document.body,{subtree:true,attributes:true,attributeFilter:['data-labels','data-layer','aria-pressed']});
function focus(id) {
    reset();
    const path = map?.querySelector('#place-'+id);
    if (!path) return;
    const b = path.getBBox(), box = map.viewBox.baseVal;
    scale = Math.min(24,.65*box.width/b.width,.65*box.height/b.height);
    x = box.x+box.width/2-scale*(b.x+b.width/2);
    y = box.y+box.height/2-scale*(b.y+b.height/2);
    apply();
}
const recovery = key + '.previous';
function replace(raw, current) {
    try {
        if (previous !== localStorage.getItem(key)) return false;
        localStorage.setItem(recovery, current);
        return save(raw);
    } catch { return false; }
}
function askLeave() {
    const dialog = document.querySelector('#leave');
    if (!dialog || dialog.open) return;
    pause();
    dialog.onclose = resume;
    dialog.showModal();
}
function cancelLeave() {
    document.querySelector('#leave[open]')?.close();
}
function back() {
    if (document.querySelector('#leave[open]')) return cancelLeave();
    (document.querySelector('.dismiss') || document.querySelector('.back, #skip'))?.click();
}
window.player = {back, askLeave, cancelLeave, replace, recover: () => localStorage.getItem(recovery),
    forget: () => localStorage.removeItem(recovery), save, start, finish, sound, step, reset, focus};

return load();
