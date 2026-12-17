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
    if (playing && !document.hidden && since === null) since = performance.now();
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
    if (e.target.closest('button:not(:disabled):not(.finish)')) sound('tap');
}, true);

const points = new Map();
let map, startPoint, moved, scale, x, y;
function apply() {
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
window.player = {save, start, finish, sound, step, reset};
return load();
