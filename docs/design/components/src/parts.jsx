import React, { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { CircuitBoard, Mouse, Keyboard, MemoryStick, Gpu, Fan, Check, MoreHorizontal, Pencil, RefreshCw, Trash2, Play, ChevronUp, ChevronDown, Type, Gauge, Image as Img, Monitor, Lock, ExternalLink, Clapperboard, Globe, Box, Moon, X, Download, ShieldAlert, Plug } from 'lucide-react';
import { ZONES, READINGS, LAYERS, speedAt, APP_DRAWN } from './data.js';
import { Lamp, Lamps } from './lamps.jsx';
import { Button, Card, Field, cx } from './ui.jsx';
export const KIND = { gpu: Gpu, board: CircuitBoard, mouse: Mouse, keyboard: Keyboard, ram: MemoryStick, cooler: Fan, other: Box };
export const pic = n => (globalThis.URGB_IMG || {})[n];
export const fxText = l => !l ? '–' : l.effect === 'Static' ? l.color : l.effect;

/* The cooler display at any size. Layer positions are stored in 640 × 480 pixels and drawn in container units. */
export function Lcd({ theme, layers = LAYERS, selected, onLayer, style, noText, children }) {
  return <div className="lcd" style={style}>{theme?.pic && <img src={pic(theme.pic)} alt={`Display picture of ${theme.name}`} draggable="false" />}
    {!noText && layers.slice().reverse().map(l => <b key={l.id} className={cx(l.bold && 'bold', selected === l.id && 'sel1')} tabIndex={onLayer ? 0 : undefined} {...onLayer?.(l)} style={{ left: l.x / 6.4 + 'cqw', top: l.y / 4.8 + 'cqh', fontSize: l.size + 'cqh', color: l.color, transform: { center: 'translateX(-50%)', right: 'translateX(-100%)' }[l.align] }}>{l.reading ? `${l.label} ${READINGS[l.reading]}`.trim() : l.text}</b>)}{children}</div>;
}
export const RigStrip = ({ lights, state = {}, play }) => <div className="rig" role="img" aria-label={ZONES.map(z => `${z.name || z.dev.name}: ${fxText(lights[z.id])}`).join(', ')}>{ZONES.map(z => <Lamp key={z.id} light={lights[z.id]} state={state[z.id]} cols={5} play={play} />)}</div>;

/* One line per device: what it is, and the light it really shows in each zone */
export function DeviceLine({ device: d, lights, state = {}, play }) {
  const I = KIND[d.kind];
  return <div className="dev"><I className="ic" /><span className="clip" title={d.name}>{d.short || d.name}</span>
    <div className={cx('zones', d.zones.length > 2 && 'many')}>{d.zones.map(z => <div key={z.id} title={`${z.name || d.name}: ${fxText(lights[z.id])}`}><Lamp light={lights[z.id]} state={state[z.id]} play={play} cols={d.zones.length > 1 ? 9 : 24} />
      <div className="cap muted tn"><span className="clip">{z.name}</span><span className={state[z.id] ? '' : 'v'} style={{ whiteSpace: 'nowrap' }}>{state[z.id] === 'gone' ? 'No answer' : state[z.id] === 'wait' ? 'Waiting' : fxText(lights[z.id])}</span></div></div>)}</div></div>;
}
export function DeviceTile({ device: d, lights, state, counts, onCount, children }) {
  const I = KIND[d.kind], gone = state === 'gone' || state === 'ask' || state === 'busy';
  return <Card pad className="vstack" style={{ gap: 14 }}>
    <div className="hstack" style={{ gap: 12, alignItems: 'flex-start' }}><I className="ic" style={{ width: 22, height: 22 }} /><div className="grow"><div className="lab">{d.name}</div><div className="small muted">{d.vendor}</div></div>{gone && <span className="tag">{state === 'ask' ? <><ShieldAlert className="ic" />Needs permission</> : state === 'busy' ? <><Plug className="ic" />Used by another program</> : <><Moon className="ic" />Asleep</>}</span>}</div>
    {!counts && <div className="zones">{d.zones.map(z => <div key={z.id}><Lamp light={lights[z.id]} state={gone && 'gone'} cols={16} /><div className="cap"><span className="muted">{z.name || 'Light'}</span><span className="tn">{gone ? '–' : fxText(lights[z.id])}</span></div></div>)}</div>}
    {counts && <div className="vstack">{Object.entries(counts).map(([k, n]) => { const z = d.zones.find(z => z.name === k); return <div className="hstack" key={k}><span style={{ width: 64 }}>{k}</span><span className="grow">{n > 0 && z ? <Lamp light={lights[z.id]} cols={12} /> : <span className="small muted">Nothing connected</span>}</span><Field num label={`LEDs on ${k}`} value={n} onChange={v => onCount?.(k, Math.max(0, parseInt(v) || 0))} /><span className="small muted">LEDs</span></div>; })}<p className="small muted">The board cannot count its LEDs. Enter how many are connected, or 0 for none.</p></div>}
    {children}</Card>;
}
export function Menu({ items, label, open: o0 }) {
  const [open, set] = useState(!!o0), ref = useRef();
  useEffect(() => { if (!open || o0) return; const f = e => !ref.current?.contains(e.target) && set(false); addEventListener('pointerdown', f); return () => removeEventListener('pointerdown', f); }, [open]);
  return <div className="selw" ref={ref} onKeyDown={e => e.key === 'Escape' && set(false)}><Button variant="ghost" icon={MoreHorizontal} aria-label={label} aria-expanded={open} onClick={() => set(!open)} />{open && <div className="pop right up" role="menu">{items.map(([I, l, f, dis]) => <button key={l} type="button" role="menuitem" className="opt" disabled={dis} style={dis ? { opacity: .45 } : undefined} onClick={() => { set(false); f?.(); }}><I className="ic" />{l}</button>)}</div>}</div>;
}
export function ThemeCard({ theme: t, active, busy, onApply, onEdit, onDelete, onRename, onReplace, force, summary, menuOpen }) {
  const [over, set] = useState(false), fx = [...new Set(Object.values(t.lights).map(l => l.effect))].join(', ');
  return <Card className={cx('tcard', active && 'active')} onPointerEnter={() => set(true)} onPointerLeave={() => set(false)} style={{ overflow: 'visible' }}>
    <div style={{ overflow: 'hidden', borderRadius: '13px 13px 0 0' }}><Lcd theme={t}>{t.animated && <span className="tag over" style={{ position: 'absolute', top: 10, right: 10 }}><Play className="ic" />Animated</span>}</Lcd><RigStrip lights={t.lights} play={over || force === 'hover'} /></div>
    <div className="bd"><div className="hstack"><h2 className="h2 clip grow">{t.name}</h2>{active && <span className="tag on"><Check className="ic" />Active</span>}</div>
      <p className="small muted">{fx}. {summary}</p>
      <div className="hstack">{active ? <Button className="grow" icon={Pencil} onClick={onEdit}>Edit</Button> : <><Button variant="primary" className="grow" busy={busy} onClick={onApply}>{busy ? 'Applying' : 'Apply'}</Button><Button icon={Pencil} onClick={onEdit}>Edit</Button></>}
        <Menu label={`More for ${t.name}`} open={menuOpen} items={[[Type, 'Rename', onRename], [RefreshCw, 'Replace colors with current lighting', onReplace], [Trash2, 'Delete…', onDelete]]} /></div></div></Card>;
}
const TYPE = { Picture: Img, Video: Clapperboard, Scene: Box, Web: Globe };
export function WallpaperCard({ wall: w, source = 'mine', used, force, on = {} }) {
  const I = TYPE[w.type] || Img;
  return <div className={cx('wcard', force && 'is-' + force)}><div style={{ position: 'relative' }}><div className="shot"><img src={pic(w.id)} alt="" loading="lazy" />{used && <span className="tag on" style={{ position: 'absolute', top: 10, left: 10 }}><Check className="ic" />{used}</span>}</div>
    <div className="acts">{source === 'steam' ? <Button size="sm" icon={ExternalLink} onClick={on.steam}>Open in Steam</Button> : <><Button size="sm" onClick={on.desktop}>Desktop</Button>{!w.we && <Button size="sm" onClick={on.lock}>Lock screen</Button>}<span className="grow" />{source === 'find' ? <Button size="sm" icon={Download} aria-label={`Save ${w.name}`} title="Save" onClick={on.save} /> : <Button size="sm" icon={w.we ? X : Trash2} aria-label={w.we ? `Take ${w.name} off this list` : `Delete ${w.name}`} title={w.we ? 'Take off this list' : 'Delete'} onClick={on.remove} />}{source === 'mine' && w.we && <Button size="sm" icon={ExternalLink} aria-label={`Unsubscribe from ${w.name} in Steam`} title="Unsubscribe in Steam" onClick={on.unsub} />}</>}</div></div>
    <div style={{ padding: '8px 2px 0' }}><div className="clip lab">{source === 'find' ? w.res : w.name}</div><div className="small muted hstack" style={{ gap: 6 }}><I className="ic" style={{ width: 14, height: 14 }} />{source === 'find' ? w.link : w.we ? `Wallpaper Engine, ${w.type.toLowerCase()}` : w.res ? `Picture, ${w.res}` : w.type}</div></div></div>;
}
/* A reading. value === null is unknown and shows a dash, with no meter. */
export function Metric({ icon: I, title, name, value, unit, caption, meter, rows = [], style }) {
  return <div className="metric" style={style}><div className="hstack"><I className="ic" /><span className="lab">{title}</span></div><div className="cap muted nm">{name}</div>
    {value !== undefined && <div className="tn" style={{ marginTop: 6 }}><span className="n">{value ?? '–'}</span>{value != null && <span className="muted"> {unit}</span>} <span className="small muted">{caption}</span></div>}
    {meter != null && <div className="meter"><i style={{ width: meter + '%' }} /></div>}
    <dl className="tn">{rows.map(([a, b]) => <React.Fragment key={a}><dt>{a}</dt><dd>{b ?? '–'}</dd></React.Fragment>)}</dl></div>;
}
export function Spark({ fan, w = 72, h = 26 }) {
  const p = fan.mode === 'fixed' ? [[0, fan.fixed], [100, fan.fixed]] : [[0, fan.pts[0][1]], ...fan.pts, [100, fan.pts[3][1]]];
  return <svg width="100%" height={h} viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="none" aria-hidden="true"><polyline points={p.map(([t, s]) => `${t / 100 * w},${h - 1 - s / 100 * (h - 2)}`).join(' ')} fill="none" stroke="var(--foreground)" strokeWidth="1.5" vectorEffect="non-scaling-stroke" /></svg>;
}
/* Rules: temperatures rise left to right with 1° between points, speed never falls, never below `min`;
   for the CPU fan and the pump the last point is fixed at 100% and cannot pass 95 °C. */
export function limit(pts, i, t, s, fan) {
  const n = pts.map(p => [...p]); t = Math.round(t); s = Math.round(s);
  const lo = i ? n[i-1][0] + 1 : 0, hi = i < 3 ? n[i+1][0] - 1 : fan.safe ? 95 : 100;
  n[i] = [Math.max(lo, Math.min(hi, t)), i === 3 && fan.safe ? 100 : Math.max(i ? n[i-1][1] : fan.min, fan.min, Math.min(i < 3 ? n[i+1][1] : 100, s))]; return n;
}
export function FanCurve({ fan, value, onChange, temp, disabled, height }) {
  const box = useRef(), [size, set] = useState([600, 300]), drag = useRef();
  useLayoutEffect(() => { const c = box.current; set([c.clientWidth, c.clientHeight]); const ro = new ResizeObserver(([e]) => set([e.contentRect.width, e.contentRect.height])); ro.observe(box.current); return () => ro.disconnect(); }, []);
  const [W, H] = size, L = 40, R = 16, T = 26, B = 26, x = t => L + t / 100 * (W - L - R), y = s => T + (1 - s / 100) * (H - T - B), pts = value.pts, fixed = value.mode === 'fixed';
  const line = fixed ? [[0, value.fixed], [100, value.fixed]] : [[0, pts[0][1]], ...pts, [100, pts[3][1]]], now = temp == null ? null : fixed ? value.fixed : speedAt(pts, temp);
  const move = e => { if (drag.current == null) return; const r = box.current.getBoundingClientRect(), k = W / r.width; onChange(limit(pts, drag.current, ((e.clientX - r.left) * k - L) / (W - L - R) * 100, (1 - ((e.clientY - r.top) * k - T) / (H - T - B)) * 100, fan)); };
  const key = (e, i) => { const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key]; if (d) { e.preventDefault(); const m = e.shiftKey ? 5 : 1; onChange(limit(pts, i, pts[i][0] + d[0] * m, pts[i][1] + d[1] * m, fan)); } };
  const flip = temp > 70;
  return <div className="chart" ref={box} style={{ height, opacity: disabled ? .45 : 1 }}><svg viewBox={`0 0 ${W} ${H}`} role="group" aria-label={`${fan.name}: speed by processor temperature`} onPointerMove={move} onPointerUp={() => drag.current = null}>
    {[0, 25, 50, 75, 100].map(s => <g key={s}><line x1={L} x2={W - R} y1={y(s)} y2={y(s)} stroke="var(--border)" /><text x={L - 8} y={y(s) + 4} textAnchor="end">{s}%</text></g>)}
    {[0, 20, 40, 60, 80, 100].map(t => <text key={t} x={x(t)} y={H - 6} textAnchor={t === 100 ? 'end' : 'middle'}>{t}°</text>)}
    <rect x={L} width={W - L - R} y={y(fan.min)} height={y(0) - y(fan.min)} fill="var(--well)" /><line x1={L} x2={W - R} y1={y(fan.min)} y2={y(fan.min)} stroke="var(--input)" strokeDasharray="3 4" /><text x={x(95) - 8} y={y(fan.min) + 17} textAnchor="end">Lowest speed {fan.min}%</text>
    {fan.safe && <><line x1={x(95)} x2={x(95)} y1={T - 8} y2={y(0)} stroke="var(--input)" strokeDasharray="3 4" /><text x={x(95) + 4} y={T - 13} textAnchor="end">Always 100% by 95°</text></>}
    <polyline points={line.map(([t, s]) => `${x(t)},${y(s)}`).join(' ')} fill="none" stroke="var(--primary-line)" strokeWidth="2.5" strokeLinejoin="round" />
    {temp != null && <g><line x1={x(temp)} x2={x(temp)} y1={T} y2={y(0)} stroke="var(--foreground)" strokeWidth="1" /><rect x={x(temp) - 5} y={y(now) - 5} width="10" height="10" transform={`rotate(45 ${x(temp)} ${y(now)})`} fill="var(--popover)" stroke="var(--foreground)" strokeWidth="2" /><text x={x(temp) + (flip ? -10 : 10)} y={T + 12} textAnchor={flip ? 'end' : 'start'} style={{ fill: 'var(--foreground)', fontWeight: 600 }}>Now {temp} °C, {now}%</text></g>}
    {!fixed && pts.map(([t, s], i) => <g key={i} className="pt" tabIndex={disabled ? -1 : 0} role="slider" aria-label={`Point ${i + 1}`} aria-valuenow={s} aria-valuetext={`${t} °C, ${s}%`} aria-disabled={disabled} onKeyDown={e => key(e, i)} onPointerDown={e => { if (disabled) return; drag.current = i; e.currentTarget.ownerSVGElement.setPointerCapture(e.pointerId); }}><circle className="f" cx={x(t)} cy={y(s)} r="16" fill="transparent" /><circle className="k" cx={x(t)} cy={y(s)} r="8" /></g>)}
  </svg></div>;
}
export function LayerList({ layers, selected, onSelect, onMove, onDelete, force }) {
  return <ol className="vstack" style={{ gap: 2 }} aria-label="Layers, front to back">{layers.map((l, i) => { const I = l.reading ? Gauge : Type, n = l.reading || l.text; return <li key={l.id} className={cx('lrow', selected === l.id && 'on', force === l.id && 'is-hover')}><button type="button" className="layer" aria-pressed={selected === l.id} onClick={() => onSelect?.(l.id)}><I className="ic" /><span className="clip">{n}</span></button>
    <Button icon={ChevronUp} aria-label={`Bring ${n} forward`} disabled={!i} onClick={() => onMove?.(i, -1)} /><Button icon={ChevronDown} aria-label={`Send ${n} backward`} disabled={i === layers.length - 1} onClick={() => onMove?.(i, 1)} /><Button icon={Trash2} aria-label={`Delete ${n}`} onClick={() => onDelete?.(l.id)} /></li>; })}
    <li className={cx('lrow', selected === 'bg' && 'on')}><button type="button" className="layer" aria-pressed={selected === 'bg'} onClick={() => onSelect?.('bg')}><Img className="ic" /><span>Background</span></button></li></ol>;
}
/* Plays on hover and keyboard focus, and for two seconds after it is chosen. Still at any other time. */
export function EffectTile({ effect, color, checked, onSelect, speed, force, disabled, tabIndex }) {
  const [over, set] = useState(false);
  return <button type="button" role="radio" aria-checked={!!checked} disabled={disabled} tabIndex={tabIndex} className={cx('fxt', force && 'is-' + force)} onClick={onSelect} onPointerEnter={() => set(true)} onPointerLeave={() => set(false)} onFocus={() => set(true)} onBlur={() => set(false)}><Lamps effect={effect} color={color} cols={15} rows={4} play={over || force === 'hover'} speed={speed} /><span><span className="clip" style={{ display: 'block', margin: 0 }}>{effect}</span>{checked && <Check className="ic" />}</span></button>;
}
export const drawnByApp = e => APP_DRAWN.includes(e);
