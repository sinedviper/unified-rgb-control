import React, { useEffect, useId, useRef, useState } from 'react';
import { Check, ChevronDown, LoaderCircle, OctagonX, TriangleAlert, CircleCheck, Info, X, Zap, Plus, ShieldCheck, Pipette, RotateCcw, Trash2 } from 'lucide-react';
export const cx = (...a) => a.filter(Boolean).join(' ');
/* `force` pins a state for the component sheets: 'hover' | 'press' | 'focus' */
const st = f => f && 'is-' + f;

export function Button({ variant, size, icon: I, busy, force, className, children, ...p }) {
  return <button type="button" aria-busy={busy || undefined} className={cx('btn', variant, size, !children && 'icon', st(force), className)} {...p}>
    {variant === 'danger' ? <span className="hz"><Trash2 className="ic" /></span> : busy ? <LoaderCircle className="ic spin" /> : I && <I className="ic" />}{children}</button>;
}
const roving = (e, sel) => { const k = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]; if (!k) return; const l = [...e.currentTarget.querySelectorAll(sel)], i = l.indexOf(document.activeElement); if (i < 0) return; e.preventDefault(); const n = l[(i + k + l.length) % l.length]; n.focus(); n.click(); };
export function ChoiceGroup({ label, value, onChange, options, disabled, force }) {
  return <div className="seg" role="radiogroup" aria-label={label} onKeyDown={e => roving(e, 'button')}>
    {options.map(o => { const v = o.value ?? o, on = v === value; return <button key={v} type="button" role="radio" aria-checked={on} tabIndex={on ? 0 : -1} disabled={disabled} className={st(force?.[v])} onClick={() => onChange?.(v)}>{on && <Check className="ic" />}{o.label ?? o}{o.extra}</button>; })}</div>;
}
export function Select({ label, value, onChange, options, width = 180, disabled, force, open: o0, right, lead }) {
  const [open, set] = useState(!!o0), ref = useRef(), cur = options.find(o => (o.value ?? o) === value) ?? options[0];
  useEffect(() => { if (!open || o0) return; const f = e => !ref.current?.contains(e.target) && set(false); addEventListener('pointerdown', f); return () => removeEventListener('pointerdown', f); }, [open]);
  const pick = v => { onChange?.(v); set(false); ref.current.querySelector('.sel').focus(); };
  return <div className="selw" ref={ref} style={{ width }} onKeyDown={e => { if (e.key === 'Escape') { set(false); e.stopPropagation(); } const k = { ArrowDown: 1, ArrowUp: -1 }[e.key]; if (k) { e.preventDefault(); if (!open) return set(true); const l = [...ref.current.querySelectorAll('.opt')]; l[(l.indexOf(document.activeElement) + k + l.length) % l.length]?.focus(); } }}>
    <button type="button" className={cx('sel', st(force))} aria-haspopup="listbox" aria-expanded={open} aria-label={label + ': ' + (cur.label ?? cur)} disabled={disabled} onClick={() => set(!open)}>{lead}<span className="grow clip">{cur.label ?? cur}</span>{cur.tag && <span className="muted cap">{cur.tag}</span>}<ChevronDown className="ic" /></button>
    {open && <div className={cx('pop', right && 'right')} role="listbox" aria-label={label}>{options.map(o => { const v = o.value ?? o; return <button key={v} type="button" className="opt" role="option" aria-selected={v === value} onClick={() => pick(v)}>{o.lead}<span>{o.label ?? o}</span>{o.tag && <span className="muted cap">{o.tag}</span>}{v === value && <Check className="ic ck" />}</button>; })}</div>}
  </div>;
}
export function Slider({ label, value, onChange, min = 0, max = 100, unit = '%', hide, force, disabled, note }) {
  const id = useId();
  return <div style={{ width: '100%' }}>{!hide && <div className="hstack"><label className="lab grow" htmlFor={id}>{label}</label><span className="tn">{value}{unit}</span></div>}
    <input id={id} aria-label={hide ? label : undefined} type="range" className={cx('slider', st(force))} min={min} max={max} value={value} disabled={disabled} style={{ '--v': (value - min) / (max - min) * 100 + '%' }} onChange={e => onChange?.(+e.target.value)} />{note && <p className="small muted">{note}</p>}</div>;
}
export function Field({ label, icon: I, num, bad, force, suffix, width, className, disabled, onChange, ...p }) {
  return <span className={cx('fld', num && 'num tn', bad && 'bad', st(force), disabled && 'is-disabled', className)} style={{ width }}>{I && <I className="ic muted" />}<input aria-label={label} aria-invalid={bad || undefined} disabled={disabled} inputMode={num ? 'numeric' : undefined} onChange={e => onChange?.(e.target.value)} {...p} readOnly={!onChange && p.value !== undefined} />{suffix && <span className="muted">{suffix}</span>}</span>;
}
export function Switch({ label, checked, onChange, force, disabled }) {
  return <button type="button" role="switch" aria-checked={!!checked} aria-label={label} disabled={disabled} className={cx('switch', st(force))} onClick={() => onChange?.(!checked)}><i><Check /></i></button>;
}
export const Card = ({ className, pad, ...p }) => <section className={cx('card', pad && 'pad', className)} {...p} />;
export const Row = ({ icon: I, title, note, children, force, link }) => <div className={cx('row', link && 'link', st(force))}>{I && <I className="ic" />}<div className="grow"><div>{title}</div>{note && <div className="small muted">{note}</div>}</div>{children}</div>;
export function Tabs({ label, value, onChange, items, force }) {
  return <div className="tabs" role="tablist" aria-label={label} onKeyDown={e => roving(e, 'button')}>{items.map(([v, l, I]) => <button key={v} type="button" role="tab" aria-selected={v === value} tabIndex={v === value ? 0 : -1} className={st(force?.[v])} onClick={() => onChange?.(v)}>{I && <I className="ic" />}{l}</button>)}</div>;
}
/* Status = icon shape + word + position. Hue only repeats it. */
const MSG = { ok: CircleCheck, warn: TriangleAlert, info: Info, allow: ShieldCheck };
export function Message({ kind = 'info', title, children, action, onClose, className }) {
  const I = MSG[kind];
  return <div className={cx('msg', kind, className)} role={kind === 'error' ? 'alert' : 'status'}>{kind === 'error' ? <span className="hz"><OctagonX className="ic" /></span> : kind === 'busy' ? <LoaderCircle className="ic spin" /> : <I className="ic" />}
    <div className="grow vstack" style={{ gap: 4 }}><div className="lab" style={{ lineHeight: '26px' }}>{title}</div>{children && <div className="muted">{children}</div>}{action && <div className="hstack" style={{ marginTop: 6, flexWrap: 'wrap' }}>{action}</div>}</div>{onClose && <Button variant="ghost" size="sm" icon={X} aria-label="Close message" onClick={onClose} />}</div>;
}
/* The commit line says when a change takes effect. Same words, same place, on every page that edits something. */
export function CommitLine({ mode, name, children, bar }) {
  const [I, a, b] = { lights: [Zap, 'Changes reach your devices at once', 'and wait here until you save them to the theme'], live: [Zap, 'Changes apply at once', `and are saved in ${name}`], file: [Check, 'Changes are saved', `in ${name}. Your PC changes when you apply it`], unsaved: [Zap, 'On your devices now', `but not saved in ${name} yet`], wait: [TriangleAlert, 'Not in use yet.', name] , saved: [CircleCheck, 'Saved', `in ${name}`] }[mode];
  return <div className={cx('commit', bar && 'bar')} role="status"><I className="ic" /><span className={cx('small', bar && 'grow')}><b>{a}</b> <span className="muted">{b}.</span></span>{children}</div>;
}
export function Dialog({ title, children, footer, onClose, width, inline }) {
  const ref = useRef(), id = useId();
  useEffect(() => { if (inline) return; const back = document.activeElement; ref.current.querySelector('[data-first]')?.focus({ preventScroll: true }); return () => back?.focus?.({ preventScroll: true }); }, []);
  const trap = e => { if (e.key === 'Escape') onClose?.(); if (e.key !== 'Tab') return; const f = [...ref.current.querySelectorAll('button:not(:disabled),input:not(:disabled)')], a = f[0], z = f.at(-1); if (e.shiftKey && document.activeElement === a) { e.preventDefault(); z.focus(); } else if (!e.shiftKey && document.activeElement === z) { e.preventDefault(); a.focus(); } };
  const d = <div className="dlg" ref={ref} role="dialog" aria-modal="true" aria-labelledby={id} style={{ width }} onKeyDown={trap}><h2 className="h2" id={id}>{title}</h2>{children}{footer && <footer>{footer}</footer>}</div>;
  return inline ? d : <div className="scrim">{d}</div>;
}
/* Window bar. The empty part drags the window (data-tauri-drag-region). Close hides the window to the tray. */
export function TitleBar({ icon, title = 'Unified RGB Control', maximized, inactive, onMinimize, onMaximize, onClose, force = {} }) {
  const B = ({ id, label, tip = label, on, children }) => <button type="button" className={cx(id, st(force[id]))} aria-label={label} title={tip} onClick={on}><svg viewBox="0 0 10 10" shapeRendering={id === 'close' ? undefined : 'crispEdges'} aria-hidden="true">{children}</svg></button>;
  return <header className={cx('tbar', inactive && 'inactive')}><div className="drag" data-tauri-drag-region onDoubleClick={onMaximize}>{icon && <img src={icon} alt="" draggable="false" />}<span className="clip">{title}</span></div>
    <B id="min" label="Minimize" on={onMinimize}><path d="M0 5.5h10" /></B>
    <B id="max" label={maximized ? 'Restore' : 'Maximize'} on={onMaximize}>{maximized ? <path d="M.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2" /> : <path d="M.5 .5h9v9h-9z" />}</B>
    <B id="close" label="Close to tray" on={onClose}><path d="M.5 .5l9 9M9.5 .5l-9 9" /></B></header>;
}
export const Progress = ({ value, label }) => <div className="prog" role="progressbar" aria-label={label} aria-valuenow={value} aria-valuemin={0} aria-valuemax={100}><i style={{ width: value + '%' }} /></div>;

const toHsv = hex => { const [r, g, b] = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255), M = Math.max(r, g, b), d = M - Math.min(r, g, b); const h = !d ? 0 : M === r ? ((g - b) / d + 6) % 6 : M === g ? (b - r) / d + 2 : (r - g) / d + 4; return [h * 60, M ? d / M : 0, M]; };
const toHex = (h, s, v) => '#' + [5, 3, 1].map(n => { const k = (n + h / 60) % 6; return Math.round(255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1)))).toString(16).padStart(2, '0'); }).join('');
export function ColorPicker({ value, onChange }) {
  const [hsv, set] = useState(() => toHsv(value)), [txt, setTxt] = useState(value), sq = useRef();
  useEffect(() => { if (toHex(...hsv) !== value) set(toHsv(value)); setTxt(value); }, [value]);
  const go = n => { set(n); onChange?.(toHex(...n)); }, clamp = v => Math.max(0, Math.min(1, v));
  const at = e => { if (!e.buttons) return; sq.current.setPointerCapture(e.pointerId); const r = sq.current.getBoundingClientRect(); go([hsv[0], clamp((e.clientX - r.left) / r.width), 1 - clamp((e.clientY - r.top) / r.height)]); };
  const key = e => { const d = { ArrowLeft: [-.02, 0], ArrowRight: [.02, 0], ArrowUp: [0, .02], ArrowDown: [0, -.02] }[e.key]; if (d) { e.preventDefault(); go([hsv[0], clamp(hsv[1] + d[0]), clamp(hsv[2] + d[1])]); } };
  const ok = /^#[0-9a-f]{6}$/i.test(txt);
  return <div className="vstack" style={{ width: 248, gap: 10 }}>
    <div ref={sq} className="sv" style={{ '--hue': `hsl(${hsv[0]} 100% 50%)` }} tabIndex={0} role="slider" aria-label="Saturation and brightness" aria-valuetext={value} aria-valuenow={Math.round(hsv[1] * 100)} onPointerDown={at} onPointerMove={at} onKeyDown={key}><i style={{ left: hsv[1] * 100 + '%', top: (1 - hsv[2]) * 100 + '%', background: value }} /></div>
    <input type="range" className="slider hue" aria-label="Hue" min="0" max="359" value={Math.round(hsv[0])} onChange={e => go([+e.target.value, hsv[1], hsv[2]])} />
    <div className="hstack"><Field label="Hex color" value={txt} bad={!ok} className="tn grow" onChange={v => { setTxt(v); if (/^#[0-9a-f]{6}$/i.test(v)) onChange?.(v.toLowerCase()); }} /></div>{!ok && <p className="small">Enter a color like #78d2ff.</p>}</div>;
}
export function ColorButton({ label = 'Color', value, onChange, open: o0, width }) {
  const [open, set] = useState(!!o0), ref = useRef();
  useEffect(() => { if (!open || o0) return; const f = e => !ref.current?.contains(e.target) && set(false); addEventListener('pointerdown', f); return () => removeEventListener('pointerdown', f); }, [open]);
  return <div className="selw" ref={ref} style={{ width }} onKeyDown={e => e.key === 'Escape' && set(false)}><button type="button" className="sel tn" aria-expanded={open} aria-label={`${label}: ${value}`} onClick={() => set(!open)}><span style={{ width: 20, height: 20, borderRadius: 5, background: value, boxShadow: 'inset 0 0 0 1px rgb(255 255 255/.3)' }} />{value}<Pipette className="ic muted" /></button>{open && <div className="pop" style={{ padding: 12 }}><ColorPicker value={value} onChange={onChange} /></div>}</div>;
}
export function Palette({ colors, value, onPick, onAdd, onRemove, onRestore, force }) {
  return <div className="pal">{colors.map(c => <span key={c} className={cx('swx', force === c && 'is-hover')}><button type="button" className="sw" style={{ background: c }} aria-label={c} aria-pressed={c === value} onClick={() => onPick?.(c)} /><button type="button" className="x" aria-label={`Remove ${c}`} onClick={() => onRemove?.(c)}><X className="ic" /></button></span>)}
    {colors.length < 40 && <button type="button" className="sw add" aria-label={`Add ${value} to the palette`} disabled={colors.includes(value)} onClick={() => onAdd?.(value)}><Plus className="ic" /></button>}
    <Button variant="ghost" size="sm" icon={RotateCcw} onClick={onRestore}>Restore original</Button></div>;
}
